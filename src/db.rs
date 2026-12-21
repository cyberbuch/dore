#![cfg(feature = "server")]

use crate::error::{AppError, Result};
use serde_json::Value;
use std::env;
use std::sync::{LazyLock, OnceLock};
use surrealdb::engine::remote::http::{Client as HttpClient, Http};
use surrealdb::opt::auth::Root;
use surrealdb::Surreal;
use tracing::{debug, error, info, instrument, warn};

static CONFIG: LazyLock<DbConfig> = LazyLock::new(|| {
    dotenvy::dotenv().ok();
    DbConfig {
        url: env::var("SURREAL_URL")
            .unwrap_or_else(|_| "http://127.0.0.1:8002/sql".to_string()),
        ns: env::var("SURREAL_NS").unwrap_or_else(|_| "doshop".to_string()),
        db: env::var("SURREAL_DB").unwrap_or_else(|_| "doshop".to_string()),
        user: env::var("SURREAL_USER").unwrap_or_else(|_| "root".to_string()),
        pass: env::var("SURREAL_PASS").unwrap_or_else(|_| "root".to_string()),
    }
});

struct DbConfig {
    url: String,
    ns: String,
    db: String,
    user: String,
    pass: String,
}

/// Официален Rust SDK (surrealdb 4.x), HTTP двигател.
static CLIENT: OnceLock<Surreal<HttpClient>> = OnceLock::new();

fn endpoint() -> String {
    // Нашият URL е http://host:port/sql — SDK-то очаква само host:port.
    let url = CONFIG.url.trim_end_matches('/');
    let no_scheme = url.split("://").last().unwrap_or(url);
    no_scheme
        .trim_end_matches('/')
        .strip_suffix("/sql")
        .unwrap_or(no_scheme.trim_end_matches('/'))
        .to_string()
}

/// Кога (epoch сек.) е последното успешно влизане в базата. SurrealDB 4
/// издава root JWT с 1-часов срок — затова токенът се подновява проактивно
/// (преди изтичане) и допълнително при 401, а не само веднъж при старта.
static AUTH_AT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Подновяваме преди изтичане (токенът е 60 мин). Интервалът може да се
/// променя през DB_AUTH_REFRESH_SECS (полезно за тестове на re-auth пътя).
fn auth_refresh_secs() -> u64 {
    static V: OnceLock<u64> = OnceLock::new();
    *V.get_or_init(|| {
        env::var("DB_AUTH_REFRESH_SECS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(50 * 60)
    })
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn auth_expiring() -> bool {
    let at = AUTH_AT.load(std::sync::atomic::Ordering::Relaxed);
    at == 0 || now_secs().saturating_sub(at) >= auth_refresh_secs()
}

/// Влиза като root и избира namespace/database.
async fn db_login(c: &Surreal<HttpClient>) -> std::result::Result<(), AttemptError> {
    // При re-auth сесията пази стария (изтекъл) Bearer токен и SDK-то го
    // праща заедно със signin — SurrealDB отговаря 401. invalidate() изчиства
    // сесийния токен, за да мине чист signin с root credentials.
    let _ = c.invalidate().await;
    c.signin(Root {
        username: CONFIG.user.clone(),
        password: CONFIG.pass.clone(),
    })
    .await
    .map_err(|e| sdk_error(Some("signin"), e))?;
    c.use_ns(&CONFIG.ns)
        .use_db(&CONFIG.db)
        .await
        .map_err(|e| sdk_error(Some("use ns/db"), e))?;
    AUTH_AT.store(now_secs(), std::sync::atomic::Ordering::Relaxed);
    Ok(())
}

/// Пре-влизане (сериализирано, за да няма лавина от паралелни logins).
/// `force = false` — само ако токенът е стар; `true` — при получен 401.
async fn reauth(c: &Surreal<HttpClient>, force: bool) -> std::result::Result<(), AttemptError> {
    static LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    let _guard = LOCK.lock().await;
    if force || auth_expiring() {
        db_login(c).await?;
    }
    Ok(())
}

/// 401 Unauthorized от SurrealDB — изтекъл/невалиден токен.
fn is_auth_error(e: &surrealdb::Error) -> bool {
    let msg = e.message().to_lowercase();
    msg.contains("401") || msg.contains("unauthorized")
}

async fn client() -> std::result::Result<&'static Surreal<HttpClient>, AttemptError> {
    if let Some(c) = CLIENT.get() {
        return Ok(c);
    }
    // Сериализираме първоначалното свързване — иначе две паралелни заявки
    // при старта биха създали два клиента и единият би се изгубил.
    static INIT: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    let _guard = INIT.lock().await;
    if let Some(c) = CLIENT.get() {
        return Ok(c);
    }
    let c = Surreal::new::<Http>(endpoint())
        .await
        .map_err(|e| sdk_error(Some("connect"), e))?;
    db_login(&c).await?;
    let _ = CLIENT.set(c);
    Ok(CLIENT.get().expect("client initialised"))
}

/// Грешка от един опит за заявка — заедно с преценка дали има смисъл да се
/// повтори (транспортни проблеми), или е грешка в самата заявка/схемата.
struct AttemptError {
    error: AppError,
    transient: bool,
}

fn sdk_error(context: Option<&str>, e: surrealdb::Error) -> AttemptError {
    let transient = is_transient_sdk(&e);
    let message = match context {
        Some(ctx) => format!("{}: {}", ctx, e),
        None => e.to_string(),
    };
    AttemptError {
        error: AppError::Database(message),
        transient,
    }
}

/// Транспентни грешки (мрежа/сървър) — само те се повтарят.
/// Класифицираме по типа на SDK грешката, а не по произволен подниз
/// (стар код маркираше всичко с „http“ в текста за транспентно).
fn is_transient_sdk(e: &surrealdb::Error) -> bool {
    if e.is_connection() {
        return true;
    }
    let msg = e.message().to_lowercase();
    msg.contains("timed out")
        || msg.contains("timeout")
        || msg.contains("broken pipe")
        || msg.contains("connection reset")
        || msg.contains("connection refused")
        || msg.contains("service unavailable")
        || msg.contains("temporarily unavailable")
}

async fn run_query(sql: &str, retry: bool) -> Result<Vec<Vec<Value>>> {
    debug!("Executing query");
    let max_retries = if retry { 3u32 } else { 0 };
    for attempt in 0..=max_retries {
        match try_query_multi(sql).await {
            Ok(r) => return Ok(r),
            Err(e) if attempt < max_retries && e.transient => {
                warn!(
                    attempt = attempt + 1,
                    max_retries = max_retries,
                    error = %e.error,
                    "Transient database error, retrying..."
                );
                tokio::time::sleep(std::time::Duration::from_millis(
                    100 * 2u64.pow(attempt),
                ))
                .await;
            }
            Err(e) => return Err(e.error),
        }
    }
    Err(AppError::Database("Max retries exceeded".to_string()))
}

/// Изпълнява SQL и връща по един резултатен набор на всеки statement.
/// Повтаря при транспортни грешки (до 3 опита).
#[instrument(skip(sql), fields(query_len = sql.len()))]
pub async fn query_multi(sql: &str) -> Result<Vec<Vec<Value>>> {
    run_query(sql, true).await
}

async fn try_query_multi(sql: &str) -> std::result::Result<Vec<Vec<Value>>, AttemptError> {
    let c = client().await?;
    // Проактивно подновяване на токена, преди да изтече (не фатално — ако
    // не успее, заявката отдолу ще върне истинската грешка).
    if auth_expiring() {
        if let Err(e) = reauth(c, false).await {
            warn!(error = %e.error, "db: proactive re-auth failed");
        }
    }
    let mut resp = match c.query(sql).await {
        Ok(r) => r,
        Err(e) if is_auth_error(&e) => {
            // Изтекъл токен (SurrealDB JWT е 1 час) — влизаме наново и
            // повтаряме заявката веднъж, вместо да чупим до рестарт.
            reauth(c, true).await?;
            c.query(sql).await.map_err(|e| sdk_error(None, e))?
        }
        Err(e) => return Err(sdk_error(None, e)),
    };
    let count = resp.num_statements();
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let v: surrealdb::types::Value = resp.take(i).map_err(|e| sdk_error(None, e))?;
        match v.into_json_value() {
            Value::Array(arr) => out.push(arr),
            other => out.push(vec![other]),
        }
    }
    debug!(statements = out.len(), "Query returned results");
    Ok(out)
}

fn first_result(mut all: Vec<Vec<Value>>) -> Vec<Value> {
    if all.is_empty() {
        Vec::new()
    } else {
        all.remove(0)
    }
}

/// Изпълнява SQL и връща резултата на първия statement.
pub async fn query(sql: &str) -> Result<Vec<Value>> {
    Ok(first_result(query_multi(sql).await?))
}

fn wrap_transaction(statements: Vec<String>) -> String {
    let mut sql = String::from("BEGIN TRANSACTION;\n");
    for s in statements {
        sql.push_str(&s);
        if !s.trim_end().ends_with(';') {
            sql.push(';');
        }
        sql.push('\n');
    }
    sql.push_str("COMMIT TRANSACTION;");
    sql
}

/// Изпълнява statements в транзакция и връща резултата на последния
/// statement преди COMMIT (за `[BEGIN, a, b, COMMIT]` → резултата на `b`).
pub async fn transaction(statements: Vec<String>) -> Result<Vec<Value>> {
    let mut all = transaction_multi(statements).await?;
    Ok(if all.len() > 2 {
        all.remove(all.len() - 2)
    } else {
        Vec::new()
    })
}

/// Run statements in a transaction; returns one result set per statement.
/// Index 0 is BEGIN, the last index is COMMIT — statement results start at 1.
/// Не се повтаря: ако отговорът се загуби след като сървърът вече е изпълнил
/// транзакцията, повторното ѝ изпращане би я приложило два пъти (двойно
/// намалена наличност, дублирани поръчки).
pub async fn transaction_multi(statements: Vec<String>) -> Result<Vec<Vec<Value>>> {
    run_query(&wrap_transaction(statements), false).await
}

pub async fn fetch_all<T: serde::de::DeserializeOwned>(sql: &str) -> Result<Vec<T>> {
    let results = query(sql).await?;
    let mut out = Vec::with_capacity(results.len());
    for v in results {
        match serde_json::from_value(v) {
            Ok(row) => out.push(row),
            Err(e) => {
                error!(error = %e, "fetch_all: ред не се десериализира");
                return Err(AppError::Database(format!("fetch_all decode: {}", e)));
            }
        }
    }
    Ok(out)
}

pub async fn fetch_one<T: serde::de::DeserializeOwned>(sql: &str) -> Result<Option<T>> {
    let Some(v) = query(sql).await?.into_iter().next() else {
        return Ok(None);
    };
    serde_json::from_value(v)
        .map(Some)
        .map_err(|e| {
            error!(error = %e, "fetch_one: ред не се десериализира");
            AppError::Database(format!("fetch_one decode: {}", e))
        })
}

pub async fn init() -> Result<()> {
    client().await.map_err(|e| e.error)?;
    info!(
        url = %CONFIG.url,
        ns = %CONFIG.ns,
        db = %CONFIG.db,
        "Database client initialized (surrealdb SDK)"
    );

    run_migrations().await?;
    seed_admin().await?;
    seed_catalog().await?;
    seed_coupons().await?;
    // Мулти-склад (2.6): основен склад + нива от текущите наличности.
    crate::server::stock::seed_stock_levels().await?;
    Ok(())
}

/// Демо купони — само при празна таблица.
async fn seed_coupons() -> Result<()> {
    let rows = query("SELECT count() FROM coupon GROUP ALL").await?;
    let count = rows
        .first()
        .and_then(|v| v.get("count"))
        .and_then(|c| c.as_i64())
        .unwrap_or(0);
    if count > 0 {
        return Ok(());
    }

    // (код, тип, стойност, минимална поръчка в стотинки, макс. употреби, изтичане)
    let coupons = [
        ("SAVE5", "fixed", 5.0, 0i64, 100i64, None),
        ("WELCOME10", "percentage", 10.0, 2000, 200, Some("time::now() + 30d")),
        ("OLD20", "percentage", 20.0, 0, 10, Some("time::now() - 1d")),
    ];

    for (code, kind, value, min_order, max_usage, expires) in coupons {
        let expires_sql = match expires {
            Some(expr) => expr.to_string(),
            None => "NONE".to_string(),
        };
        query(&format!(
            "CREATE coupon SET code = {}, discount_type = {}, discount_value = {}, \
             min_order_cents = {}, max_usage = {}, used_count = 0, expires_at = {}",
            crate::db_helpers::sq(code),
            crate::db_helpers::sq(kind),
            value,
            min_order,
            max_usage,
            expires_sql
        ))
        .await?;
    }

    info!("Seeded demo coupons: {}", coupons.len());
    Ok(())
}

async fn run_migrations() -> Result<()> {
    info!("Checking for migrations...");

    query(
        "DEFINE TABLE IF NOT EXISTS migration SCHEMAFULL;
         DEFINE FIELD IF NOT EXISTS name ON migration TYPE string;
         DEFINE FIELD IF NOT EXISTS applied_at ON migration TYPE datetime DEFAULT time::now();
         DEFINE INDEX IF NOT EXISTS idx_migration_name ON migration FIELDS name UNIQUE;",
    )
    .await?;

    let paths = std::fs::read_dir("migrations");
    if let Err(e) = paths {
        warn!(
            "Could not read migrations directory: {}. Skipping migrations.",
            e
        );
        return Ok(());
    }

    let mut entries: Vec<_> = paths.unwrap().filter_map(|e| e.ok()).collect();
    entries.sort_by_key(|e| e.file_name());

    for entry in entries {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) == Some("surql") {
            let filename = path
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or_default();

            let check_sql = format!(
                "SELECT * FROM migration WHERE name = {}",
                crate::db_helpers::sq(filename)
            );
            let existing = query(&check_sql).await?;

            if existing.is_empty() {
                info!(file = %filename, "Applying migration");
                let sql = std::fs::read_to_string(&path).map_err(|e| {
                    AppError::Database(format!("Failed to read migration file {}: {}", filename, e))
                })?;

                // Цялата миграция е в една транзакция — при грешка по средата
                // схемата се връща назад, вместо да остане наполовина приложена.
                let mut body = sql.trim_end().to_string();
                if !body.ends_with(';') {
                    body.push(';');
                }
                run_query(
                    &format!("BEGIN TRANSACTION;\n{}\nCOMMIT TRANSACTION;", body),
                    false,
                )
                .await?;

                let record_sql = format!(
                    "CREATE migration SET name = {}",
                    crate::db_helpers::sq(filename)
                );
                query(&record_sql).await?;

                info!(file = %filename, "Migration applied successfully");
            } else {
                debug!(file = %filename, "Migration already applied, skipping");
            }
        }
    }

    Ok(())
}

async fn seed_admin() -> Result<()> {
    let rows = query("SELECT count() FROM user GROUP ALL").await?;
    let count = rows
        .first()
        .and_then(|v| v.get("count"))
        .and_then(|c| c.as_i64())
        .unwrap_or(0);

    if count == 0 {
        dotenvy::dotenv().ok();
        let email = env::var("ADMIN_EMAIL")
            .ok()
            .filter(|e| !e.trim().is_empty())
            .unwrap_or_else(|| "admin@doshop.bg".to_string());
        // Явна парола от средата — без принудителна смяна. Иначе генерираме
        // произволна парола (логва се веднъж) и налагаме смяна при вход.
        let (password, must_change) = match env::var("ADMIN_PASSWORD") {
            Ok(p) if p.chars().count() >= 8 => (p, false),
            _ => (crate::server::session::new_token(), true),
        };
        let hash = bcrypt::hash(&password, 12)
            .map_err(|e| AppError::Auth(format!("Failed to hash seed password: {}", e)))?;
        query(&format!(
            "CREATE user SET email = {}, name = 'Администратор', password_hash = {}, role = 'admin', is_active = true, must_change_password = {}",
            crate::db_helpers::sq(&email),
            crate::db_helpers::sq(&hash),
            must_change
        ))
        .await?;
        if must_change {
            error!(
                "Seeded admin {} with a RANDOM password (shown once): {} — change it at first login!",
                email, password
            );
        } else {
            info!("Seeded admin from ADMIN_EMAIL/ADMIN_PASSWORD env vars");
        }
    }

    Ok(())
}

/// Демо каталог — само ако няма нито една категория. Служи за първоначална
/// визуализация на екраните, докато администраторът не въведе реални данни.
async fn seed_catalog() -> Result<()> {
    let rows = query("SELECT count() FROM category GROUP ALL").await?;
    let count = rows
        .first()
        .and_then(|v| v.get("count"))
        .and_then(|c| c.as_i64())
        .unwrap_or(0);
    if count > 0 {
        return Ok(());
    }

    let categories = [
        ("electronics", "Електроника", "electronic", "Гаджети и аксесоари."),
        ("home", "Дом и градина", "dom-i-gradina", "Всичко за дома и градината."),
        ("fashion", "Мода", "moda", "Дрехи и аксесоари."),
        ("sport", "Спорт", "sport", "Спорнина и фитнес."),
    ];
    for (key, name, slug, desc) in categories {
        query(&format!(
            "CREATE category:{} SET name = {}, slug = {}, description = {}",
            key,
            crate::db_helpers::sq(name),
            crate::db_helpers::sq(slug),
            crate::db_helpers::sq(desc)
        ))
        .await?;
    }

    // (код, име, описание, цена в стотинки, наличност, категория, оценка, брой рецензии)
    let products = [
        ("MS-M1", "Безжична мишка M1", "Тиха безжична мишка с 2.4 GHz адаптер и USB-C зареждане.", 2999, 14, "electronics", 4.5, 12),
        ("HS-H2", "Bluetooth слушалки H2", "Овър-ир слушалки с шумоподтискане и 30 часа батерия.", 7999, 8, "electronics", 4.8, 21),
        ("HB-65W", "USB-C хъб 65W", "Компактен хъб с кабел Type-C към Type-C, 65W.", 4550, 0, "electronics", 4.2, 7),
        ("VK-V10", "Вакуумна крушка V10", "Термоустойчива стъклена крушка 0.5 л с силиконова мантя.", 12900, 3, "home", 4.4, 5),
        ("CF-BAR", "Кафе машина Barista", "Еспресо машина с парна плетка и манометър.", 19990, 6, "home", 4.6, 18),
        ("GD-LED", "Градински LED прожектор", "Соларен прожектор с датчик за движение, IP65.", 1999, 42, "home", 4.1, 9),
        ("TS-URB", "Тениска Urban", "Памучна тениска с печат, размери S–XXL.", 1299, 25, "fashion", 4.3, 14),
        ("SN-RUN", "Обувки Runner", "Леки спортни обувки с амортизираща подметка.", 8900, 2, "fashion", 4.7, 33),
        ("TN-PRO", "Тенис ракетка Pro", "Алуминиева ракетка 300 г с чутичка изолация.", 6400, 9, "sport", 4.5, 6),
        ("YG-YOGA", "Фитнес лента Yoga", "Латексна лента за разтягане и тренировки, 1.5 м.", 2499, 31, "sport", 4.0, 11),
        ("KB-K7", "Клавиатура механична K7", "Механична клавиатура с Bluetooth и бяла подсветка.", 5999, 12, "electronics", 4.6, 8),
        ("SP-BOOM", "Портативна колонка Boom", "Водоустойчива Bluetooth колонка с 20 часа батерия.", 3999, 0, "electronics", 4.2, 4),
        ("CAM-HOME", "Камера HomeCam", "Wi-Fi камера за дома с нощен режим и уведомления.", 8990, 7, "home", 4.3, 10),
        ("COOK-SET", "Комплект тигани CookSet", "5 части от неръждаема стомана с антипригарно покритие.", 14900, 4, "home", 4.7, 13),
        ("JK-DNM", "Дънковка Classic", "Памучна дънковка, удобна посадка, размери S–XL.", 11900, 11, "fashion", 4.4, 16),
        ("YG-MAT", "Йога постелка MatPro", "Неплъзгаща се постелка 6 мм с чанта за пренасяне.", 1799, 28, "sport", 4.1, 5),
    ];

    for (code, name, desc, price_cents, stock, cat, rating, reviews) in products {
        query(&format!(
            "CREATE product SET code = {}, name = {}, description = {}, price_cents = {}, stock_quantity = {}, reserved_quantity = 0, active = true, images = [], avg_rating = {}, review_count = {}, created_at = time::now(), category_id = type::record('category:{}')",
            crate::db_helpers::sq(code),
            crate::db_helpers::sq(name),
            crate::db_helpers::sq(desc),
            price_cents,
            stock,
            rating,
            reviews,
            cat
        ))
        .await?;
    }

    info!("Seeded demo catalog: {} categories, {} products", categories.len(), products.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrap_transaction_adds_semicolons_and_bounds() {
        let sql = wrap_transaction(vec![
            "CREATE a SET x = 1".to_string(),
            "UPDATE a SET x = 2;".to_string(),
        ]);
        assert!(sql.starts_with("BEGIN TRANSACTION;\n"));
        assert!(sql.ends_with("COMMIT TRANSACTION;"));
        assert!(sql.contains("CREATE a SET x = 1;\n"));
        assert!(sql.contains("UPDATE a SET x = 2;\n"));
        assert!(!sql.contains(";;"));
    }

    #[test]
    fn auth_error_is_detected() {
        let e = surrealdb::Error::internal(
            "HTTP status client error (401 Unauthorized) for url (http://surreal:8000/rpc)"
                .to_string(),
        );
        assert!(is_auth_error(&e));
        assert!(!is_auth_error(&surrealdb::Error::thrown("boom".to_string())));
        assert!(!is_auth_error(&surrealdb::Error::internal("request timed out".to_string())));
    }

    #[test]
    fn transient_classification_uses_sdk_error_kind() {
        let conn = surrealdb::Error::connection("connection lost".to_string(), None);
        assert!(is_transient_sdk(&conn));
        let thrown = surrealdb::Error::thrown("boom".to_string());
        assert!(!is_transient_sdk(&thrown));
        // Текст с „http“ или „connection“ в аргумент не прави грешката транспентна.
        let validation = surrealdb::Error::validation(
            "invalid value for field connection http://example".to_string(),
            None,
        );
        assert!(!is_transient_sdk(&validation));
        let timeout = surrealdb::Error::internal("request timed out".to_string());
        assert!(is_transient_sdk(&timeout));
    }
}

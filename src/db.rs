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

async fn client() -> Result<&'static Surreal<HttpClient>> {
    if let Some(c) = CLIENT.get() {
        return Ok(c);
    }
    let c = Surreal::new::<Http>(endpoint())
        .await
        .map_err(|e| AppError::Database(format!("connect: {}", e)))?;
    c.signin(Root {
        username: CONFIG.user.clone(),
        password: CONFIG.pass.clone(),
    })
    .await
    .map_err(|e| AppError::Database(format!("signin: {}", e)))?;
    c.use_ns(&CONFIG.ns)
        .use_db(&CONFIG.db)
        .await
        .map_err(|e| AppError::Database(format!("use ns/db: {}", e)))?;
    let _ = CLIENT.set(c);
    Ok(CLIENT.get().expect("client initialised"))
}

/// Изпълнява SQL и връща по един резултатен набор на всеки statement.
/// Повтаря при транспентни грешки (до 3 опита), както стария HTTP клиент.
#[instrument(skip(sql), fields(query_len = sql.len()))]
pub async fn query_multi(sql: &str) -> Result<Vec<Vec<Value>>> {
    debug!("Executing query");
    let max_retries = 3u32;
    for attempt in 0..=max_retries {
        match try_query_multi(sql).await {
            Ok(r) => return Ok(r),
            Err(e) if attempt < max_retries && is_transient(&e) => {
                warn!(
                    attempt = attempt + 1,
                    max_retries = max_retries,
                    error = %e,
                    "Transient database error, retrying..."
                );
                tokio::time::sleep(std::time::Duration::from_millis(
                    100 * 2u64.pow(attempt),
                ))
                .await;
            }
            Err(e) => return Err(e),
        }
    }
    Err(AppError::Database("Max retries exceeded".to_string()))
}

async fn try_query_multi(sql: &str) -> Result<Vec<Vec<Value>>> {
    let c = client().await?;
    let mut resp = c.query(sql).await.map_err(map_err)?;
    let count = resp.num_statements();
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let v: surrealdb::types::Value = resp.take(i).map_err(map_err)?;
        match v.into_json_value() {
            Value::Array(arr) => out.push(arr),
            other => out.push(vec![other]),
        }
    }
    debug!(statements = out.len(), "Query returned results");
    Ok(out)
}

/// Изпълнява SQL и връща резултата на първия statement.
pub async fn query(sql: &str) -> Result<Vec<Value>> {
    let mut all = query_multi(sql).await?;
    Ok(if all.is_empty() {
        Vec::new()
    } else {
        all.remove(0)
    })
}

fn map_err(e: surrealdb::Error) -> AppError {
    AppError::Database(e.to_string())
}

/// Транспентни грешки — мрежови/сървърни; повтаряме.
fn is_transient(e: &AppError) -> bool {
    let s = e.to_string().to_lowercase();
    s.contains("timed out")
        || s.contains("connection")
        || s.contains("transport")
        || s.contains("http")
        || s.contains("broken pipe")
        || s.contains("service unavailable")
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

pub async fn transaction(statements: Vec<String>) -> Result<Vec<Value>> {
    query(&wrap_transaction(statements)).await
}

/// Run statements in a transaction; returns one result set per statement.
/// Index 0 is BEGIN, the last index is COMMIT — statement results start at 1.
pub async fn transaction_multi(statements: Vec<String>) -> Result<Vec<Vec<Value>>> {
    query_multi(&wrap_transaction(statements)).await
}

pub async fn fetch_all<T: serde::de::DeserializeOwned>(sql: &str) -> Result<Vec<T>> {
    let results = query(sql).await?;
    Ok(results
        .into_iter()
        .filter_map(|v| serde_json::from_value(v).ok())
        .collect())
}

pub async fn fetch_one<T: serde::de::DeserializeOwned>(sql: &str) -> Result<Option<T>> {
    let results = query(sql).await?;
    Ok(results
        .into_iter()
        .next()
        .and_then(|v| serde_json::from_value(v).ok()))
}

pub async fn init() -> Result<()> {
    let _ = client().await?;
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

            let check_sql = format!("SELECT * FROM migration WHERE name = '{}'", filename);
            let existing = query(&check_sql).await?;

            if existing.is_empty() {
                info!(file = %filename, "Applying migration");
                let sql = std::fs::read_to_string(&path).map_err(|e| {
                    AppError::Database(format!("Failed to read migration file {}: {}", filename, e))
                })?;

                query(&sql).await?;

                let record_sql = format!("CREATE migration SET name = '{}'", filename);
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
            "CREATE user SET email = {}, name = 'Администратор', password_hash = '{}', role = 'admin', is_active = true, must_change_password = {}",
            crate::db_helpers::sq(&email),
            hash.replace('\\', "\\\\").replace('\'', "\\'"),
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

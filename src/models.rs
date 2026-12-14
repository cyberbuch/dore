#![allow(dead_code)]
use serde::{Deserialize, Serialize};

pub const ROLE_ADMIN: &str = "admin";
pub const ROLE_USER: &str = "user";
/// Гост при guest checkout — запис без парола; при регистрация с имейла
/// се „Ъпгрейдва“ до пълноценен акаунт.
pub const ROLE_GUEST: &str = "guest";
/// Роли в админката (ROADMAP 2.5): editor — каталог и ревюта,
/// stock — поръчки и доставки.
pub const ROLE_EDITOR: &str = "editor";
pub const ROLE_STOCK: &str = "stock";

/// Разрешения за админ разделите по роли. Admin има всички.
pub fn has_perm(role: &str, perm: &str) -> bool {
    match role {
        ROLE_ADMIN => true,
        ROLE_EDITOR => matches!(perm, "dashboard" | "catalog" | "content"),
        ROLE_STOCK => matches!(perm, "dashboard" | "orders" | "customers"),
        _ => false,
    }
}

/// Потребител на магазина. `id` е SurrealDB record id (`user:xxxxx`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct User {
    pub id: Option<String>,
    pub email: String,
    pub name: Option<String>,
    pub role: String,
    pub is_active: bool,
    /// true при seed-нат админ с произволна/дефолтна парола — UI-то налага
    /// смяна преди да продължи.
    pub must_change_password: bool,
    /// Рожден ден (YYYY-MM-DD) — за поздравително писмо (ROADMAP 2.3).
    pub birthday: Option<String>,
    /// TOTP за 2FA (ROADMAP Фаза 3): секрет (base32) и флаг.
    pub totp_secret: Option<String>,
    pub totp_enabled: bool,
    #[serde(skip_serializing)]
    pub password_hash: Option<String>,
}

/// Резултат от успешен вход/регистрация: потребител + токен на сесията.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LoginResult {
    pub user: User,
    pub token: String,
    /// true = акаунтът изисква еднократен код — логинът се повтаря с него.
    pub requires_totp: bool,
}

/// Сумата в стотинки (minor units) — цяло число, без float дрейф.
pub fn to_cents(amount: f64) -> i64 {
    (amount * 100.0).round() as i64
}

pub fn from_cents(cents: i64) -> f64 {
    cents as f64 / 100.0
}

pub fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// Извлича ключа от record id във формат `table:key`.
pub fn record_key(id: &str) -> &str {
    id.split_once(':').map(|(_, k)| k).unwrap_or(id)
}

/// Допустими преходи на статус на поръчка (както в оригинала: само
/// изрично позволените ходове; idempotent ходът е винаги ок).
pub fn can_transition(from: &str, to: &str) -> bool {
    if from == to {
        return true;
    }
    matches!(
        (from, to),
        (ORDER_STATUS_NEW, ORDER_STATUS_IN_PROGRESS)
            | (ORDER_STATUS_NEW, ORDER_STATUS_CANCELLED)
            | (ORDER_STATUS_PENDING_PAYMENT, ORDER_STATUS_PAID)
            | (ORDER_STATUS_PENDING_PAYMENT, ORDER_STATUS_PAYMENT_FAILED)
            | (ORDER_STATUS_PENDING_PAYMENT, ORDER_STATUS_CANCELLED)
            | (ORDER_STATUS_PAID, ORDER_STATUS_IN_PROGRESS)
            | (ORDER_STATUS_PAID, ORDER_STATUS_CANCELLED)
            | (ORDER_STATUS_IN_PROGRESS, ORDER_STATUS_DONE)
            | (ORDER_STATUS_IN_PROGRESS, ORDER_STATUS_CANCELLED)
            | (ORDER_STATUS_PAYMENT_FAILED, ORDER_STATUS_CANCELLED)
            | (ORDER_STATUS_PAYMENT_FAILED, ORDER_STATUS_PENDING_PAYMENT)
    )
}

// ---------- Каталог ----------

pub const LOW_STOCK_THRESHOLD: i64 = 5;
/// България е в еврозоната от 2026 г. — валутата е евро.
pub const CURRENCY_SUFFIX: &str = "€";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Product {
    pub id: String,
    pub code: String,
    pub name: String,
    pub description: String,
    /// Цена в основни единици (за показване).
    pub price: f64,
    /// Цена в стотинки (за запис и аритметика). Сериализира се, за да
    /// оцелява хидратацията на SSR данните (иначе след hydrate е 0).
    pub price_cents: i64,
    pub active: bool,
    pub stock_quantity: i64,
    pub reserved_quantity: i64,
    pub images: Vec<String>,
    pub category_id: Option<String>,
    /// Варианти — попълва се при четене (get_product), не се пази в product.
    #[serde(default)]
    pub variants: Vec<ProductVariant>,
    pub avg_rating: f64,
    pub review_count: i64,
    /// ДДС ставка в проценти (по подразбиране 20).
    pub vat_rate: f64,
    /// Преводи (AI): име и описание на английски; празни = пада на BG.
    pub name_en: Option<String>,
    pub description_en: Option<String>,
    /// SEO полета по език (AI).
    pub seo_title_bg: Option<String>,
    pub seo_title_en: Option<String>,
    pub seo_desc_bg: Option<String>,
    pub seo_desc_en: Option<String>,
    pub seo_keywords_bg: Option<String>,
    pub seo_keywords_en: Option<String>,
    /// Извлечени от етикет/спецификация (AI) — JSON текст.
    pub label_data: Option<String>,
    /// Продавач (marketplace), ако продуктът е на външен продавач.
    pub seller_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<Category>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Pagination {
    pub page: i64,
    pub limit: i64,
    pub total: i64,
    pub total_pages: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct ProductList {
    pub items: Vec<Product>,
    pub pagination: Pagination,
}

/// Един фасетен избор: ключ (id на категория / име на вариант), етикет и брой.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct FacetCount {
    pub key: String,
    pub label: String,
    pub count: i64,
}

/// Фасети на каталога — броеве по категория/вариант и граници на цената.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct CatalogFacets {
    pub categories: Vec<FacetCount>,
    pub variants: Vec<FacetCount>,
    pub price_min_cents: i64,
    pub price_max_cents: i64,
}

/// Подсказка при търсене (autosuggest).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct SearchSuggestion {
    pub name: String,
    pub code: String,
}

/// Склад (ROADMAP 2.6 — мулти-склад, опростен).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Warehouse {
    pub id: String,
    pub name: String,
    pub is_default: bool,
    pub active: bool,
}

/// Наличност на продукт/вариант в склад.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct StockLevel {
    pub id: String,
    pub warehouse_id: String,
    pub warehouse_name: String,
    pub product_id: String,
    pub product_name: String,
    pub variant_id: Option<String>,
    pub variant_name: Option<String>,
    pub quantity: i64,
}

/// Трансфер на стока между складове.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct StockTransfer {
    pub id: String,
    pub from_name: String,
    pub to_name: String,
    pub product_name: String,
    pub variant_name: Option<String>,
    pub quantity: i64,
    pub created_at: Option<String>,
}

fn opt(v: &serde_json::Value, key: &str) -> Option<String> {
    v.get(key)
        .and_then(|x| x.as_str())
        .map(|s| s.to_string())
        .filter(|s| !s.trim().is_empty())
}

/// Форматира JSON от AI извличане (етикет/спецификация) като текстов блок.
pub fn label_as_text(value: &serde_json::Value, lang: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    if let Some(obj) = value.as_object() {
        for (key, item) in obj {
            let label = if lang == "bg" {
                match key.as_str() {
                    "product_name" => "Продукт",
                    "ingredients" => "Съставки",
                    "allergens" => "Алергени",
                    "net_weight" => "Нето",
                    "nutritional_values" => "Хранителна стойност",
                    "active_ingredients" => "Активни вещества",
                    "serving_size" => "Доза",
                    "daily_dose" => "Дневна доза",
                    "species" => "Вид",
                    "additives" => "Добавки",
                    "analytical_constituents" => "Аналитичен състав",
                    "feeding_guidelines" => "Хранителни указания",
                    "model" => "Модел",
                    "brand" => "Марка",
                    "power" => "Мощност",
                    "voltage" => "Напрежение",
                    "weight" => "Тегло",
                    "dimensions" => "Размери",
                    "material" => "Материал",
                    "color" => "Цвят",
                    "functions" => "Функции",
                    "warranty" => "Гаранция",
                    "manufacturer" => "Производител",
                    "country" => "Държава",
                    "batch" => "Партида",
                    "best_before" => "Срок на годност",
                    "storage_conditions" => "Условия за съхранение",
                    "usage_instructions" => "Употреба",
                    "warnings" => "Предупреждения",
                    "safety_notes" => "Техника на безопасност",
                    _ => key.as_str(),
                }
            } else {
                key.as_str()
            };
            match item {
                serde_json::Value::Object(inner) => {
                    let inner_text = inner
                        .iter()
                        .map(|(k, v)| format!("{}: {}", k, scalar(v)))
                        .collect::<Vec<_>>()
                        .join(", ");
                    lines.push(format!("{label}: {inner_text}"));
                }
                serde_json::Value::Array(items) => {
                    let list = items.iter().map(scalar).collect::<Vec<_>>().join(", ");
                    lines.push(format!("{label}: {list}"));
                }
                other => lines.push(format!("{label}: {}", scalar(other))),
            }
        }
    }
    lines.join("\n")
}

fn scalar(value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Null => String::new(),
        other => other.to_string(),
    }
}

pub fn available_stock(stock_quantity: i64, reserved_quantity: i64) -> i64 {
    (stock_quantity - reserved_quantity).max(0)
}

/// Форматира сума в евро според езика: BG — десетична запетая.
pub fn format_money(amount: f64, locale: crate::i18n::Locale) -> String {
    let raw = format!("{:.2}", amount);
    let formatted = match locale {
        crate::i18n::Locale::Bg => raw.replace('.', ","),
        crate::i18n::Locale::En => raw,
    };
    format!("{} {}", formatted, CURRENCY_SUFFIX)
}

impl Product {
    /// Съставя Product от суров запис на SurrealDB (+ опитално категория).
    pub fn from_value(v: &serde_json::Value, category: Option<Category>) -> Option<Product> {
        let id = v.get("id")?.as_str()?.to_string();
        let price_cents = match v.get("price_cents").and_then(|p| p.as_i64()) {
            Some(c) => c,
            None => v
                .get("price")
                .and_then(|p| p.as_f64())
                .map(to_cents)
                .unwrap_or(0),
        };

        let images = match v.get("images") {
            Some(serde_json::Value::Array(arr)) => arr
                .iter()
                .filter_map(|i| i.as_str().map(|s| s.to_string()))
                .collect(),
            Some(serde_json::Value::String(raw)) => {
                serde_json::from_str(raw).unwrap_or_default()
            }
            _ => Vec::new(),
        };

        Some(Product {
            id,
            code: s(v, "code"),
            name: s(v, "name"),
            description: s(v, "description"),
            price: from_cents(price_cents),
            price_cents,
            active: v.get("active").and_then(|x| x.as_bool()).unwrap_or(true),
            stock_quantity: v.get("stock_quantity").and_then(|x| x.as_i64()).unwrap_or(0),
            reserved_quantity: v
                .get("reserved_quantity")
                .and_then(|x| x.as_i64())
                .unwrap_or(0),
            images,
            category_id: v
                .get("category_id")
                .and_then(|x| x.as_str())
                .map(|x| x.to_string()),
            seller_id: opt(v, "seller_id"),
            avg_rating: v.get("avg_rating").and_then(|x| x.as_f64()).unwrap_or(0.0),
            review_count: v.get("review_count").and_then(|x| x.as_i64()).unwrap_or(0),
            vat_rate: v.get("vat_rate").and_then(|x| x.as_f64()).unwrap_or(20.0),
            name_en: opt(v, "name_en"),
            description_en: opt(v, "description_en"),
            seo_title_bg: opt(v, "seo_title_bg"),
            seo_title_en: opt(v, "seo_title_en"),
            seo_desc_bg: opt(v, "seo_desc_bg"),
            seo_desc_en: opt(v, "seo_desc_en"),
            seo_keywords_bg: opt(v, "seo_keywords_bg"),
            seo_keywords_en: opt(v, "seo_keywords_en"),
            label_data: opt(v, "label_data"),
            variants: Vec::new(),
            category,
        })
    }

    pub fn image(&self) -> Option<&str> {
        self.images.first().map(|s| s.as_str())
    }

    /// Локализирано име/описание според текущия език.
    pub fn name_for(&self, locale: crate::i18n::Locale) -> &str {
        if matches!(locale, crate::i18n::Locale::En) {
            if let Some(en) = self.name_en.as_deref().filter(|s| !s.trim().is_empty()) {
                return en;
            }
        }
        &self.name
    }

    pub fn description_for(&self, locale: crate::i18n::Locale) -> &str {
        if matches!(locale, crate::i18n::Locale::En) {
            if let Some(en) = self
                .description_en
                .as_deref()
                .filter(|s| !s.trim().is_empty())
            {
                return en;
            }
        }
        &self.description
    }

    pub fn seo_title(&self, locale: crate::i18n::Locale) -> Option<&str> {
        let v = match locale {
            crate::i18n::Locale::Bg => self.seo_title_bg.as_deref(),
            crate::i18n::Locale::En => self.seo_title_en.as_deref(),
        };
        v.filter(|s| !s.trim().is_empty()).or(Some(self.name_for(locale)))
    }

    pub fn seo_description(&self, locale: crate::i18n::Locale) -> Option<&str> {
        let v = match locale {
            crate::i18n::Locale::Bg => self.seo_desc_bg.as_deref(),
            crate::i18n::Locale::En => self.seo_desc_en.as_deref(),
        };
        v.filter(|s| !s.trim().is_empty())
    }

    pub fn seo_keywords(&self, locale: crate::i18n::Locale) -> Option<&str> {
        let v = match locale {
            crate::i18n::Locale::Bg => self.seo_keywords_bg.as_deref(),
            crate::i18n::Locale::En => self.seo_keywords_en.as_deref(),
        };
        v.filter(|s| !s.trim().is_empty())
    }
}

fn s(v: &serde_json::Value, key: &str) -> String {
    v.get(key)
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string()
}

// ---------- Количка, купони, поръчки ----------

pub const FREE_SHIPPING_OVER_CENTS: i64 = 5000;
pub const SHIPPING_CENTS: i64 = 599;
pub const RESERVATION_TTL_SECS: i64 = 15 * 60;
pub const MAX_ORDER_LINES: usize = 5;

pub const ORDER_STATUS_NEW: &str = "new";
pub const ORDER_STATUS_PENDING_PAYMENT: &str = "pending_payment";
pub const ORDER_STATUS_PAID: &str = "paid";
pub const ORDER_STATUS_IN_PROGRESS: &str = "in-progress";
pub const ORDER_STATUS_DONE: &str = "done";
pub const ORDER_STATUS_CANCELLED: &str = "cancelled";
pub const ORDER_STATUS_PAYMENT_FAILED: &str = "payment_failed";

/// Елемент от клиентската количка. Снимката на продукта е само за показване —
/// сървърът при поръчка преизчислява цени и наличности.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct CartItem {
    pub product_id: String,
    /// Slug (code) за линка — празен за стари записи.
    pub product_code: String,
    pub quantity: i64,
    pub name: String,
    pub price: f64,
    pub images: Vec<String>,
    pub stock_quantity: i64,
    /// Вариант (размер/цвят), ако продуктът има варианти.
    pub variant_id: Option<String>,
    pub variant_name: Option<String>,
}

/// Вариант на продукт — запис в таблица `variant` (с отделна наличност).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct ProductVariant {
    pub id: String,
    pub product_id: String,
    /// Име на варианта — „42“, „XL“, „Червен“.
    pub name: String,
    pub sku: Option<String>,
    /// Цена в стотинки; None = наследява цената на продукта.
    pub price_cents: Option<i64>,
    pub stock_quantity: i64,
    pub reserved_quantity: i64,
}

/// Вход за вариант от админ формата.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct VariantInput {
    pub id: Option<String>,
    pub name: String,
    pub sku: Option<String>,
    /// Цена в стотинки; None = наследява цената на продукта.
    pub price_cents: Option<i64>,
    pub stock_quantity: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct AddressSnapshot {
    pub name: String,
    pub phone: String,
    /// Имейл за връзка и guest checkout (задължителен при гост).
    pub email: Option<String>,
    pub street: String,
    pub city: String,
    pub country: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct OrderLineReq {
    pub product_id: String,
    pub quantity: i64,
    /// Вариант, ако продуктът има варианти.
    pub variant_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct OrderLine {
    pub product_id: String,
    pub quantity: i64,
    /// Единична цена в стотинки към момента на поръчката.
    pub unit_price_cents: i64,
    /// Вариант, ако е поръчан такъв.
    pub variant_id: Option<String>,
    /// Продавач (marketplace), ако продуктът е негов — копира се при поръчка.
    pub seller_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<Product>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Order {
    pub id: String,
    pub code: String,
    pub user_id: String,
    pub status: String,
    pub total_cents: i64,
    pub discount_cents: i64,
    pub shipping_cents: i64,
    pub final_cents: i64,
    pub coupon_code: Option<String>,
    /// Валута на продажбата (ROADMAP 2.8) — записът е в EUR, това е display.
    pub currency_code: Option<String>,
    /// Курс към EUR на деня на поръчката (1.0 за EUR).
    pub fx_rate: Option<f64>,
    pub address: Option<AddressSnapshot>,
    /// Данни за фактура (само за юридически лица).
    pub buyer: Option<BuyerInfo>,
    pub lines: Vec<OrderLine>,
    pub created_at: Option<String>,
    /// Момент на плащане — източник за датата на данъчното събитие.
    pub paid_at: Option<String>,
    /// Пореден номер на документа по чл. 52о за доставката (число).
    pub doc_no: Option<String>,
    /// Куриер (плъгин) и номер на товарителницата, ако е създадена.
    pub shipping_carrier: Option<String>,
    pub shipping_num: Option<String>,
    pub shipping_parcel_id: Option<String>,
    pub shipping_pdf: Option<String>,
    /// Резултат от VIES проверката на данъчния номер (OSS плъгин).
    pub vies_valid: Option<bool>,
    pub vies_name: Option<String>,
    /// Момент на приемане на Общите условия при поръчката.
    pub terms_accepted_at: Option<String>,
    /// Сесия, издадена при guest checkout (само за guest запис) — клиентът
    /// я записва и може да плаща/вижда поръчката си без регистрация.
    pub guest_token: Option<String>,
}

// ---------- Плащания ----------

pub const CURRENCY_EUR: &str = "eur";
pub const PAYMENT_STATUS_PENDING: &str = "pending";
pub const PAYMENT_STATUS_SUCCEEDED: &str = "succeeded";
pub const PAYMENT_STATUS_FAILED: &str = "failed";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Payment {
    pub id: String,
    pub order_id: String,
    /// stripe, ...
    pub provider: String,
    /// Идентификатор на сесията/платежното намерение при доставчика.
    pub provider_intent_id: String,
    pub amount_cents: i64,
    pub currency: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Address {
    pub id: String,
    pub user_id: String,
    pub name: String,
    pub phone: String,
    pub street: String,
    pub city: String,
    pub country: String,
    pub is_default: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Review {
    pub id: String,
    pub user_id: String,
    pub product_id: String,
    pub rating: i64,
    pub comment: String,
    /// Имената се добавят в клиента (имейл/име), за да не разкриваме целия имейл.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    /// Модерация: новите ревюта са approved = false до одобрение от админ.
    /// Стари записи (без полето) се третират като одобрени.
    pub approved: bool,
    /// Verified purchase: потребителят има платена поръчка с продукта.
    pub verified: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct ReviewList {
    pub items: Vec<Review>,
    pub pagination: Pagination,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct WishlistItem {
    pub id: String,
    pub user_id: String,
    pub product_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<Product>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct OrdersList {
    pub items: Vec<Order>,
    pub pagination: Pagination,
}

// ---------- Фактури (Б2Б) ----------

pub const BUYER_INDIVIDUAL: &str = "individual";
pub const BUYER_LEGAL: &str = "legal";

/// Държави за продавача при OSS (BG + ЕС). Използва се в checkout.
pub const EU_COUNTRIES: &[(&str, &str)] = &[
    ("BG", "България"),
    ("AT", "Австрия"),
    ("BE", "Белгия"),
    ("CY", "Кипър"),
    ("CZ", "Чехия"),
    ("DK", "Дания"),
    ("EE", "Естония"),
    ("FI", "Финландия"),
    ("FR", "Франция"),
    ("DE", "Германия"),
    ("GR", "Гърция"),
    ("HU", "Унгария"),
    ("IE", "Ирландия"),
    ("IT", "Италия"),
    ("LV", "Латвия"),
    ("LT", "Литва"),
    ("LU", "Люксембург"),
    ("MT", "Малта"),
    ("NL", "Нидерландия"),
    ("PL", "Полша"),
    ("PT", "Португалия"),
    ("RO", "Румъния"),
    ("SK", "Словакия"),
    ("SI", "Словения"),
    ("ES", "Испания"),
    ("SE", "Швеция"),
    ("HR", "Хърватия"),
];

/// Данни на купувача за фактура (добавят се в checkout само за ЮЛ).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct BuyerInfo {
    /// individual | legal
    pub buyer_type: String,
    pub company_name: Option<String>,
    pub eik: Option<String>,
    /// Само ако лицето е регистрирано по ДДС.
    pub vat_number: Option<String>,
    /// Държава на регистрация (ISO2) — за OSS/VIES. Празно = BG.
    pub country: Option<String>,
}

impl BuyerInfo {
    pub fn is_legal(&self) -> bool {
        self.buyer_type == BUYER_LEGAL
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct InvoiceLine {
    pub name: String,
    pub quantity: i64,
    /// Единична нетна цена в стотинки (след разбивка на ДДС).
    pub unit_net_cents: i64,
    pub vat_rate: f64,
    pub net_cents: i64,
    pub vat_cents: i64,
    pub gross_cents: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Invoice {
    pub id: String,
    pub order_id: String,
    /// Пореден номер на документа (например 2026000001).
    pub number: String,
    /// Дата на издаване.
    pub date: String,
    /// Дата на данъчното събитие (VAT дата) — задължителен реквизит.
    pub vat_date: String,
    // Продавач (снимка от настройките)
    pub seller_name: String,
    pub seller_eik: String,
    pub seller_vat: String,
    pub seller_address: String,
    // Купувач (снимка от поръчката)
    pub buyer_type: String,
    pub buyer_name: String,
    pub buyer_company: String,
    pub buyer_eik: String,
    pub buyer_vat: String,
    pub buyer_address: String,
    /// Държава на купувача (ISO2) — за OSS/нулево ДДС.
    pub buyer_country: String,
    /// Долна бележка на фактурата (напр. обратно начисляне на ДДС).
    pub note: String,
    /// Валута на фактурата, продажeн курс и ЕЦБ курс за счетоводно отчитане.
    pub currency_code: Option<String>,
    pub fx_rate: Option<f64>,
    pub fx_rate_ecb: Option<f64>,
    pub fx_date: Option<String>,
    pub lines: Vec<InvoiceLine>,
    pub total_net_cents: i64,
    pub total_vat_cents: i64,
    pub total_gross_cents: i64,
}

/// Разбива брутна сума в стотинки на нетно + ДДС за ставка в проценти.
pub fn vat_split(gross_cents: i64, rate: f64) -> (i64, i64) {
    let net = ((gross_cents as f64) / (1.0 + rate / 100.0)).round() as i64;
    (net, gross_cents - net)
}

// ---------- Известия ----------

pub const EVENT_ORDER_CREATED: &str = "order_created";
pub const EVENT_ORDER_PAID: &str = "order_paid";
pub const EVENT_ORDER_CANCELLED: &str = "order_cancelled";
pub const EVENT_ORDER_SHIPPED: &str = "order_shipped";
pub const EVENT_CART_REMINDER: &str = "cart_reminder";
pub const EVENT_NEWSLETTER: &str = "newsletter";
pub const EVENT_BIRTHDAY: &str = "birthday";
pub const CHANNEL_EMAIL: &str = "email";
pub const CHANNEL_LOG: &str = "log";
pub const CHANNEL_SMS: &str = "sms";

/// Всички известни събития (за формата с предпочитания).
pub const ALL_EVENTS: &[(&str, &str)] = &[
    (EVENT_ORDER_CREATED, "notifications.event_created"),
    (EVENT_ORDER_PAID, "notifications.event_paid"),
    (EVENT_ORDER_CANCELLED, "notifications.event_cancelled"),
    (EVENT_ORDER_SHIPPED, "notifications.event_shipped"),
    (EVENT_CART_REMINDER, "notifications.event_cart_reminder"),
    (EVENT_NEWSLETTER, "notifications.event_newsletter"),
    (EVENT_BIRTHDAY, "notifications.event_birthday"),
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Preference {
    pub id: String,
    pub user_id: String,
    pub event_type: String,
    pub channel: String,
    pub enabled: bool,
}

/// Ред от опашката с известия (outbox).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct NotificationEvent {
    pub id: String,
    pub event_type: String,
    pub user_id: String,
    pub user_email: String,
    pub channel: String,
    /// pending | sent | dead
    pub status: String,
    pub attempts: i64,
    pub next_attempt: String,
    /// Снимка на данните за събитието (JSON).
    pub payload: String,
    pub created_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Coupon {
    pub id: String,
    pub code: String,
    pub discount_type: String,
    /// За percentage — проценти; за fixed — сума в основни единици.
    pub discount_value: f64,
    pub min_order_cents: i64,
    pub max_usage: i64,
    pub used_count: i64,
    pub expires_at: Option<String>,
    /// "standard" | "bogo" (купи X вземи Y) — ROADMAP 2.7.
    pub promo_kind: String,
    /// Автоприложим без код — вкл. „отстъпка над праг“.
    pub auto_apply: bool,
    pub buy_product_id: Option<String>,
    pub buy_qty: i64,
    pub get_product_id: Option<String>,
    pub get_qty: i64,
}

/// Купон от SurrealDB ред — споделен между админ API и checkout.
pub fn coupon_from_value(v: &serde_json::Value) -> Option<Coupon> {
    Some(Coupon {
        id: v.get("id")?.as_str()?.to_string(),
        code: v.get("code").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        discount_type: v
            .get("discount_type")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string(),
        discount_value: v.get("discount_value").and_then(|x| x.as_f64()).unwrap_or(0.0),
        min_order_cents: v.get("min_order_cents").and_then(|x| x.as_i64()).unwrap_or(0),
        max_usage: v.get("max_usage").and_then(|x| x.as_i64()).unwrap_or(0),
        used_count: v.get("used_count").and_then(|x| x.as_i64()).unwrap_or(0),
        expires_at: v
            .get("expires_at")
            .and_then(|x| x.as_str())
            .map(|s| s.to_string()),
        promo_kind: v
            .get("promo_kind")
            .and_then(|x| x.as_str())
            .unwrap_or("standard")
            .to_string(),
        auto_apply: v.get("auto_apply").and_then(|x| x.as_bool()).unwrap_or(false),
        buy_product_id: v
            .get("buy_product_id")
            .and_then(|x| x.as_str())
            .map(|s| s.to_string()),
        buy_qty: v.get("buy_qty").and_then(|x| x.as_i64()).unwrap_or(1),
        get_product_id: v
            .get("get_product_id")
            .and_then(|x| x.as_str())
            .map(|s| s.to_string()),
        get_qty: v.get("get_qty").and_then(|x| x.as_i64()).unwrap_or(1),
    })
}

pub fn shipping_cents(subtotal_cents: i64) -> i64 {
    if subtotal_cents >= FREE_SHIPPING_OVER_CENTS {
        0
    } else {
        SHIPPING_CENTS
    }
}

/// Изчислява отстъпката в стотинки според типа купон.
pub fn coupon_discount_cents(coupon: &Coupon, total_cents: i64) -> i64 {
    let discount = match coupon.discount_type.as_str() {
        "percentage" => ((total_cents as f64) * coupon.discount_value / 100.0).round() as i64,
        "fixed" => to_cents(coupon.discount_value),
        _ => 0,
    };
    discount.min(total_cents).max(0)
}

/// Отстъпка „купи X вземи Y“: за всеки `buy_qty` бройки от buy продукта —
/// `get_qty` бройки от get продукта безплатно. Get продуктът трябва да е в
/// поръчката; безплатните бройки се ограничават до неговото количество.
pub fn bogo_discount_cents(coupon: &Coupon, lines: &[(String, i64, i64)]) -> i64 {
    let (buy_pid, get_pid) = match (&coupon.buy_product_id, &coupon.get_product_id) {
        (Some(b), Some(g)) => (b.clone(), g.clone()),
        _ => return 0,
    };
    let buy_qty = coupon.buy_qty.max(1);
    let get_qty = coupon.get_qty.max(1);
    let buy_line = lines.iter().find(|(pid, _, _)| *pid == buy_pid);
    let get_line = lines.iter().find(|(pid, _, _)| *pid == get_pid);
    let bought = match buy_line {
        Some((_, q, _)) if *q >= buy_qty => *q,
        _ => return 0,
    };
    let (in_cart, unit_price) = match get_line {
        Some((_, q, p)) => (*q, *p),
        None => return 0,
    };
    let free = ((bought / buy_qty) * get_qty).min(in_cart);
    (free * unit_price).max(0)
}

pub(crate) fn unix_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub(crate) fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

pub fn random_alnum(len: usize) -> String {
    const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
    let mut buf = vec![0u8; len];
    if let Ok(mut f) = std::fs::File::open("/dev/urandom") {
        use std::io::Read;
        let _ = f.read_exact(&mut buf);
    } else {
        let seed = unix_now() as u64 ^ ((std::process::id() as u64) << 32);
        for b in buf.iter_mut() {
            let x = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            *b = (x >> 33) as u8;
        }
    }
    buf.iter()
        .map(|b| CHARSET[(*b as usize) % CHARSET.len()] as char)
        .collect()
}

/// Текущ UTC момент в ISO формат (за сравнение с `expires_at`).
pub fn now_iso_utc() -> String {
    let secs = unix_now();
    let days = secs.div_euclid(86400);
    let rem = secs.rem_euclid(86400);
    let (y, m, d) = civil_from_days(days);
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        y,
        m,
        d,
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

/// Код на поръчка във формат SOYYMMDDXXXXX (като в оригинала).
pub fn generate_order_code() -> String {
    let days = unix_now().div_euclid(86400);
    let (y, m, d) = civil_from_days(days);
    format!(
        "SO{}{:02}{:02}{}",
        y.rem_euclid(100),
        m,
        d,
        random_alnum(5)
    )
}

impl Order {
    /// Връща статус като текст за етикет (PX ключ в речника).
    pub fn status_key(&self) -> &'static str {
        match self.status.as_str() {
            ORDER_STATUS_NEW => "orders.status.new",
            ORDER_STATUS_PENDING_PAYMENT => "orders.status.pending_payment",
            ORDER_STATUS_PAID => "orders.status.paid",
            ORDER_STATUS_IN_PROGRESS => "orders.status.in_progress",
            ORDER_STATUS_DONE => "orders.status.done",
            ORDER_STATUS_CANCELLED => "orders.status.cancelled",
            ORDER_STATUS_PAYMENT_FAILED => "orders.status.payment_failed",
            _ => "orders.status.pending_payment",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_money_roundtrip() {
        assert_eq!(to_cents(19.99), 1999);
        assert_eq!(to_cents(0.1 + 0.2), 30);
        assert_eq!(from_cents(1999), 19.99);
    }

    #[test]
    fn test_format_price() {
        assert_eq!(
            format_money(79.99, crate::i18n::Locale::Bg),
            "79,99 €"
        );
        assert_eq!(
            format_money(from_cents(4550), crate::i18n::Locale::En),
            "45.50 €"
        );
    }

    #[test]
    fn test_can_transition_map() {
        use crate::models::{
            can_transition, ORDER_STATUS_CANCELLED, ORDER_STATUS_DONE, ORDER_STATUS_IN_PROGRESS,
            ORDER_STATUS_NEW, ORDER_STATUS_PAID, ORDER_STATUS_PAYMENT_FAILED,
            ORDER_STATUS_PENDING_PAYMENT,
        };
        // Позволени преходи
        assert!(can_transition(ORDER_STATUS_NEW, ORDER_STATUS_IN_PROGRESS));
        assert!(can_transition(ORDER_STATUS_PENDING_PAYMENT, ORDER_STATUS_PAID));
        assert!(can_transition(ORDER_STATUS_PAID, ORDER_STATUS_CANCELLED));
        assert!(can_transition(ORDER_STATUS_IN_PROGRESS, ORDER_STATUS_DONE));
        assert!(can_transition(ORDER_STATUS_PAYMENT_FAILED, ORDER_STATUS_PENDING_PAYMENT));
        // Идемпотентен ход
        assert!(can_transition(ORDER_STATUS_PAID, ORDER_STATUS_PAID));
        // Забранени преходи (терминални статуси без изход)
        assert!(!can_transition(ORDER_STATUS_DONE, ORDER_STATUS_PAID));
        assert!(!can_transition(ORDER_STATUS_CANCELLED, ORDER_STATUS_NEW));
        assert!(!can_transition(ORDER_STATUS_NEW, ORDER_STATUS_DONE));
        assert!(!can_transition(ORDER_STATUS_PAID, ORDER_STATUS_DONE));
    }

    #[test]
    fn test_record_key() {
        assert_eq!(record_key("user:abc"), "abc");
        assert_eq!(record_key("abc"), "abc");
    }

    #[test]
    fn test_shipping_rules() {
        assert_eq!(shipping_cents(4999), 599);
        assert_eq!(shipping_cents(5000), 0);
        assert_eq!(shipping_cents(12900), 0);
    }

    #[test]
    fn test_coupon_discounts() {
        let fixed = Coupon {
            discount_type: "fixed".into(),
            discount_value: 5.0,
            ..Default::default()
        };
        assert_eq!(coupon_discount_cents(&fixed, 2999), 500);
        assert_eq!(coupon_discount_cents(&fixed, 300), 300); // не надвишава сумата

        let pct = Coupon {
            discount_type: "percentage".into(),
            discount_value: 10.0,
            ..Default::default()
        };
        assert_eq!(coupon_discount_cents(&pct, 12900), 1290);
    }

    #[test]
    fn test_order_code_format() {
        let code = generate_order_code();
        assert!(code.starts_with("SO"));
        assert_eq!(code.len(), 13, "SO + 6 цифри + 5 символа");
        assert!(code[2..8].chars().all(|c| c.is_ascii_digit()));
    }
}

// ---------- RMA (връщане / рефбънд) ----------

pub const RMA_REQUESTED: &str = "requested";
pub const RMA_APPROVED: &str = "approved";
pub const RMA_REJECTED: &str = "rejected";
pub const RMA_RECEIVED: &str = "received";
pub const RMA_REFUNDED: &str = "refunded";

/// Един продукт от RMA заявка.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct RmaItem {
    pub product_id: String,
    pub variant_id: Option<String>,
    pub quantity: i64,
    pub unit_price_cents: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Rma {
    pub id: String,
    pub order_id: String,
    pub order_code: String,
    pub user_id: String,
    pub user_email: String,
    pub status: String,
    pub reason: String,
    pub items: Vec<RmaItem>,
    pub refund_cents: i64,
    /// true ако рефбъндът е ръчен (не през Stripe API).
    pub manual_refund: bool,
    pub stripe_refund_id: Option<String>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct RmaList {
    pub items: Vec<Rma>,
    pub pagination: Pagination,
}

// ---------- Marketplace (продавачи) — ROADMAP Фаза 3 ----------

/// Комиссия по подразбиране на платформата (процент от оборота на продавача).
pub const DEFAULT_SELLER_COMMISSION: f64 = 10.0;
pub const PAYOUT_PENDING: &str = "pending";
pub const PAYOUT_PAID: &str = "paid";

/// Продавач в marketplace режима.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Seller {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub email: String,
    /// Свързан потребителски акаунт за портала на продавача (`/seller`).
    pub user_id: Option<String>,
    /// Комиссия на платформата в проценти (0..100).
    pub commission_percent: f64,
    pub active: bool,
    pub created_at: Option<String>,
}

impl Seller {
    pub fn from_value(v: &serde_json::Value) -> Option<Self> {
        let s = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
        let opt = |k: &str| v.get(k).and_then(|x| x.as_str()).map(|x| x.to_string());
        let id = s("id");
        if id.is_empty() {
            return None;
        }
        let commission = v
            .get("commission_percent")
            .and_then(|x| x.as_f64())
            .unwrap_or(DEFAULT_SELLER_COMMISSION)
            .clamp(0.0, 100.0);
        Some(Seller {
            id,
            name: s("name"),
            slug: s("slug"),
            email: s("email"),
            user_id: opt("user_id"),
            commission_percent: commission,
            active: v.get("active").and_then(|x| x.as_bool()).unwrap_or(true),
            created_at: opt("created_at"),
        })
    }
}

#[cfg(test)]
mod seller_tests {
    use super::*;

    #[test]
    fn seller_from_value_clamps_commission_and_defaults() {
        let v = serde_json::json!({
            "id": "seller:1", "name": "A", "slug": "a", "email": "a@b.bg",
            "commission_percent": 150.0, "active": true
        });
        let s = Seller::from_value(&v).expect("seller");
        assert_eq!(s.commission_percent, 100.0);
        assert_eq!(s.id, "seller:1");

        let v2 = serde_json::json!({
            "id": "seller:2", "name": "B", "slug": "b", "email": "b@b.bg"
        });
        let s2 = Seller::from_value(&v2).expect("seller");
        assert_eq!(s2.commission_percent, DEFAULT_SELLER_COMMISSION);
        assert!(s2.active, "липсващото active е true по подразбиране");

        let v3 = serde_json::json!({ "name": "без id" });
        assert!(Seller::from_value(&v3).is_none());
    }
}

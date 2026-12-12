#![allow(dead_code)]
use serde::{Deserialize, Serialize};

pub const ROLE_ADMIN: &str = "admin";
pub const ROLE_USER: &str = "user";

/// Потребител на магазина. `id` е SurrealDB record id (`user:xxxxx`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct User {
    pub id: Option<String>,
    pub email: String,
    pub name: Option<String>,
    pub role: String,
    pub is_active: bool,
    #[serde(skip_serializing)]
    pub password_hash: Option<String>,
}

/// Резултат от успешен вход/регистрация: потребител + токен на сесията.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LoginResult {
    pub user: User,
    pub token: String,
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

// ---------- Каталог ----------

pub const LOW_STOCK_THRESHOLD: i64 = 5;
pub const CURRENCY_SUFFIX: &str = "лв.";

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
    /// Цена в стотинки (за запис и аритметика) — не се изпраща към клиента.
    #[serde(skip)]
    pub price_cents: i64,
    pub active: bool,
    pub stock_quantity: i64,
    pub reserved_quantity: i64,
    pub images: Vec<String>,
    pub category_id: Option<String>,
    pub avg_rating: f64,
    pub review_count: i64,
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

pub fn available_stock(stock_quantity: i64, reserved_quantity: i64) -> i64 {
    (stock_quantity - reserved_quantity).max(0)
}

/// Форматира сума в основни единици (цените по мрежата са f64;
/// целите стотинки се ползват само в аритметиката на сървъра).
pub fn format_price(amount: f64) -> String {
    format!("{:.2} {}", amount, CURRENCY_SUFFIX)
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
            avg_rating: v.get("avg_rating").and_then(|x| x.as_f64()).unwrap_or(0.0),
            review_count: v.get("review_count").and_then(|x| x.as_i64()).unwrap_or(0),
            category,
        })
    }

    pub fn image(&self) -> Option<&str> {
        self.images.first().map(|s| s.as_str())
    }
}

fn s(v: &serde_json::Value, key: &str) -> String {
    v.get(key)
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string()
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
        assert_eq!(format_price(79.99), "79.99 лв.");
        assert_eq!(format_price(from_cents(4550)), "45.50 лв.");
    }

    #[test]
    fn test_record_key() {
        assert_eq!(record_key("user:abc"), "abc");
        assert_eq!(record_key("abc"), "abc");
    }
}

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
    fn test_record_key() {
        assert_eq!(record_key("user:abc"), "abc");
        assert_eq!(record_key("abc"), "abc");
    }
}

#![cfg(feature = "server")]

//! Payoneer Checkout като платежен плъгин — „Pay by link“.
//!
//! Поток: OAuth 2.0 client credentials (токен ~3600 s) → заявка за
//! платежна връзка (LIST) → URL, на който клиентът плаща. Адресите са
//! според публичната Payoneer Checkout документация; при разлика с
//! договора на търговеца се променят с две константи тук.

use crate::models::Order;
use crate::pages::admin_api::PayoneerSettings;
use serde_json::{json, Value};

const PROD_BASE: &str = "https://api.payoneer.com";
const TEST_BASE: &str = "https://api.sandbox.payoneer.com";

fn base_url(s: &PayoneerSettings) -> &'static str {
    if s.test_mode {
        TEST_BASE
    } else {
        PROD_BASE
    }
}

async fn access_token(base: &str, client_id: &str, client_secret: &str) -> Result<String, String> {
    let url = format!("{}/v4/oauth2/token", base);
    let form = [
        ("grant_type", "client_credentials"),
        ("client_id", client_id),
        ("client_secret", client_secret),
    ];
    let response = reqwest::Client::new()
        .post(&url)
        .form(&form)
        .send()
        .await
        .map_err(|e| {
            tracing::warn!("payoneer: auth заявката не стигна: {}", e);
            "err.payoneer_request"
        })?;
    if !response.status().is_success() {
        tracing::warn!("payoneer: auth неуспешен: {}", response.status());
        return Err("err.payoneer_auth".into());
    }
    let body: Value = response.json().await.map_err(|_| "err.payoneer_request".to_string())?;
    body.get("access_token")
        .and_then(|v| v.as_str())
        .map(|v| v.to_string())
        .ok_or_else(|| "err.payoneer_auth".to_string())
}

/// Създава платежна връзка и връща URL за пренасочване.
pub async fn create_session(s: &PayoneerSettings, order: &Order) -> Result<String, String> {
    let base = base_url(s);
    let token = access_token(base, s.client_id.trim(), s.client_secret.trim()).await?;

    let payload = json!({
        "order_id": order.code,
        "amount": crate::models::from_cents(order.final_cents.max(0)),
        "currency": crate::models::CURRENCY_EUR.to_uppercase(),
        "description": format!("Поръчка {}", order.code)
    });
    let url = format!("{}/checkout/v2/pay-by-link", base);
    let response = reqwest::Client::new()
        .post(&url)
        .bearer_auth(&token)
        .json(&payload)
        .send()
        .await
        .map_err(|e| {
            tracing::warn!("payoneer: заявката не стигна до {}: {}", url, e);
            "err.payoneer_request"
        })?;
    let status = response.status();
    let body: Value = response.json().await.map_err(|_| "err.payoneer_request".to_string())?;
    if !status.is_success() {
        tracing::warn!("payoneer: {} {} → {:?}", status, url, body);
        return Err("err.payoneer_error".into());
    }
    body.get("payment_link")
        .and_then(|v| v.as_str())
        .or_else(|| body.get("url").and_then(|v| v.as_str()))
        .map(|v| v.to_string())
        .ok_or_else(|| "err.payoneer_error".to_string())
}

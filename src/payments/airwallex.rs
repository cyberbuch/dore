#![cfg(feature = "server")]

//! Airwallex като платежен плъгин — Payment Links.
//!
//! Автентикация: заглавки `x-api-key` и `x-client-id`. Създава се
//! платежна връзка (POST /api/v1/payment_links) и връща нейния URL.
//! Пясъчница: https://api.sandbox.airwallex.com, продукция:
//! https://api.airwallex.com.

use crate::models::Order;
use crate::pages::admin_api::{AirwallexSettings, PaymentSession};
use serde_json::{json, Value};

const PROD_BASE: &str = "https://api.airwallex.com";
const TEST_BASE: &str = "https://api.sandbox.airwallex.com";

fn base_url(s: &AirwallexSettings) -> &'static str {
    if s.test_mode {
        TEST_BASE
    } else {
        PROD_BASE
    }
}

/// Създава платежна връзка и връща URL за пренасочване.
pub async fn create_session(s: &AirwallexSettings, order: &Order) -> Result<PaymentSession, String> {
    let base = base_url(s);
    let payload = json!({
        "amount": crate::models::from_cents(order.final_cents.max(0)),
        "currency": crate::models::CURRENCY_EUR.to_uppercase(),
        "reference_id": order.code,
        "description": format!("Поръчка {}", order.code)
    });
    let url = format!("{}/api/v1/payment_links", base);
    let response = reqwest::Client::new()
        .post(&url)
        .header("x-api-key", s.api_key.trim())
        .header("x-client-id", s.client_id.trim())
        .json(&payload)
        .send()
        .await
        .map_err(|e| {
            tracing::warn!("airwallex: заявката не стигна до {}: {}", url, e);
            "err.airwallex_request"
        })?;
    let status = response.status();
    let body: Value = response.json().await.map_err(|_| "err.airwallex_request".to_string())?;
    if !status.is_success() {
        tracing::warn!("airwallex: {} {} → {:?}", status, url, body);
        return Err("err.airwallex_error".into());
    }
    let url = body
        .get("url")
        .and_then(|v| v.as_str())
        .or_else(|| body.get("payment_link_url").and_then(|v| v.as_str()))
        .ok_or_else(|| "err.airwallex_error".to_string())?
        .to_string();
    Ok(PaymentSession {
        url: Some(url),
        form_action: None,
        form_fields: Vec::new(),
    })
}

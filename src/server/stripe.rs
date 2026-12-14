#![cfg(feature = "server")]

use crate::db::{query, transaction_multi};
use crate::db_helpers::sq;
use crate::error::{AppError, Result};
use crate::models::{
    Order, ORDER_STATUS_PAID, ORDER_STATUS_PAYMENT_FAILED, ORDER_STATUS_PENDING_PAYMENT,
    PAYMENT_STATUS_FAILED, PAYMENT_STATUS_SUCCEEDED,
};
use hmac::{Hmac, Mac};
use serde_json::Value;
use sha2::Sha256;
use std::env;
use std::sync::LazyLock;
use std::time::{SystemTime, UNIX_EPOCH};

type HmacSha256 = Hmac<Sha256>;

const SIGNATURE_TOLERANCE_SECS: u64 = 300;

pub struct StripeConfig {
    pub secret_key: String,
    pub webhook_secret: String,
    /// За тестове със stripe-mock — подменя Stripe API адреса.
    pub api_base: String,
    /// Публичен базов адрес на магазина (за success/cancel URL).
    pub public_base: String,
}

static CONFIG: LazyLock<StripeConfig> = LazyLock::new(|| {
    dotenvy::dotenv().ok();
    StripeConfig {
        secret_key: env::var("STRIPE_SECRET_KEY").unwrap_or_default(),
        webhook_secret: env::var("STRIPE_WEBHOOK_SECRET").unwrap_or_default(),
        api_base: env::var("STRIPE_API_BASE")
            .unwrap_or_else(|_| "https://api.stripe.com".to_string()),
        public_base: env::var("PUBLIC_BASE_URL")
            .unwrap_or_else(|_| "http://127.0.0.1:8091".to_string()),
    }
});

fn http_client() -> reqwest::Client {
    static HTTP: LazyLock<reqwest::Client> = LazyLock::new(|| {
        reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .expect("stripe http client")
    });
    HTTP.clone()
}

pub fn sign_payload(secret: &str, payload: &str) -> String {
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).expect("hmac key");
    mac.update(payload.as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

/// Сверява `Stripe-Signature` заглавката: `t=<timestamp>,v1=<sig>,…`.
pub fn verify_signature(secret: &str, header: &str, body: &str) -> bool {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let mut timestamp: Option<u64> = None;
    let mut signatures: Vec<String> = Vec::new();
    for part in header.split(',') {
        let part = part.trim();
        if let Some(v) = part.strip_prefix("t=") {
            timestamp = v.parse().ok();
        } else if let Some(v) = part.strip_prefix("v1=") {
            signatures.push(v.to_string());
        }
    }

    let ts = match timestamp {
        Some(t) => t,
        None => return false,
    };
    if now.abs_diff(ts) > SIGNATURE_TOLERANCE_SECS {
        return false;
    }

    let expected = sign_payload(secret, &format!("{}.{}", ts, body));
    let expected_bytes = hex::decode(&expected).unwrap_or_default();
    // Constant-time сравнение на байтовете (не на низовете с ==).
    signatures.iter().any(|s| {
        hex::decode(s)
            .map(|sig| ct_eq(&sig, &expected_bytes))
            .unwrap_or(false)
    })
}

/// Constant-time сравнение на два байтови низа.
fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

#[derive(Debug, Clone)]
pub struct CreatedSession {
    pub session_id: String,
    pub url: String,
}

/// Създава Stripe Checkout сесия за поръчка и връща URL за пренасочване.
pub async fn create_checkout_session(order: &Order) -> std::result::Result<CreatedSession, AppError> {
    if CONFIG.secret_key.is_empty() {
        return Err(AppError::Stripe("err.stripe_not_configured".to_string()));
    }

    let mut fields: Vec<(String, String)> = vec![
        ("mode".to_string(), "payment".to_string()),
        (
            "success_url".to_string(),
            format!("{}/orders/{}", CONFIG.public_base, order.id),
        ),
        (
            "cancel_url".to_string(),
            format!("{}/checkout/payment/{}", CONFIG.public_base, order.id),
        ),
        (
            "client_reference_id".to_string(),
            crate::models::record_key(&order.id).to_string(),
        ),
        ("metadata[order_id]".to_string(), order.id.clone()),
        (
            "payment_method_types[0]".to_string(),
            "card".to_string(),
        ),
    ];

    for (idx, line) in order.lines.iter().enumerate() {
        let name = line
            .product
            .as_ref()
            .map(|p| p.name.clone())
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| "Продукт".to_string());
        let prefix = format!("line_items[{}]", idx);
        fields.push((format!("{}[quantity]", prefix), line.quantity.to_string()));
        fields.push((format!("{}[price_data][currency]", prefix), crate::models::CURRENCY_EUR.to_string()));
        fields.push((
            format!("{}[price_data][unit_amount]", prefix),
            line.unit_price_cents.to_string(),
        ));
        fields.push((format!("{}[price_data][product_data][name]", prefix), name));
    }

    let resp = http_client()
        .post(format!("{}/v1/checkout/sessions", CONFIG.api_base))
        .basic_auth(&CONFIG.secret_key, Option::<&str>::None)
        .form(&fields)
        .send()
        .await?;

    let status = resp.status();
    let body: Value = resp.json().await?;
    if !status.is_success() {
        let msg = body
            .get("error")
            .and_then(|e| e.get("message"))
            .and_then(|m| m.as_str())
            .unwrap_or("Stripe error");
        return Err(AppError::Stripe(msg.to_string()));
    }

    let session_id = body
        .get("id")
        .and_then(|v| v.as_str())
        .ok_or_else(|| AppError::Json("Липсва id на сесията".to_string()))?
        .to_string();
    let url = body
        .get("url")
        .and_then(|v| v.as_str())
        .ok_or_else(|| AppError::Json("Липсва url на сесията".to_string()))?
        .to_string();

    // Регистрираме чакащо плащане (по едно на поръчка).
    let existing = query(&format!(
        "SELECT id FROM payment WHERE order_id = type::record({}) LIMIT 1",
        sq(&order.id)
    ))
    .await?;
    if existing.is_empty() {
        query(&format!(
            "CREATE payment SET order_id = type::record({}), provider = 'stripe', \
             provider_intent_id = {}, amount_cents = {}, currency = '{}', status = '{}'",
            sq(&order.id),
            sq(&session_id),
            order.final_cents,
            crate::models::CURRENCY_EUR,
            crate::models::PAYMENT_STATUS_PENDING
        ))
        .await?;
    } else {
        query(&format!(
            "UPDATE payment SET provider_intent_id = {}, amount_cents = {}, status = '{}' \
             WHERE order_id = type::record({})",
            sq(&session_id),
            order.final_cents,
            crate::models::PAYMENT_STATUS_PENDING,
            sq(&order.id)
        ))
        .await?;
    }

    Ok(CreatedSession {
        session_id,
        url,
    })
}

async fn active_reservations(
    order_id: &str,
) -> Result<Vec<(String, String, Option<String>, i64, Option<String>)>> {
    let rows = query(&format!(
        "SELECT id, product_id, variant_id, quantity, level FROM stock_reservation \
         WHERE order_id = type::record({}) AND status = 'active'",
        sq(order_id)
    ))
    .await?;
    Ok(rows
        .iter()
        .filter_map(|v| {
            Some((
                v.get("id")?.as_str()?.to_string(),
                v.get("product_id")?.as_str()?.to_string(),
                v.get("variant_id").and_then(|x| x.as_str()).map(|s| s.to_string()),
                v.get("quantity").and_then(|q| q.as_i64()).unwrap_or(0),
                v.get("level").and_then(|x| x.as_str()).map(|s| s.to_string()),
            ))
        })
        .collect())
}

/// Отбелязва поръчка като платена: комитира резервациите (списва
/// наличността) в една транзакция.
async fn mark_paid(order_id: &str, intent_id: &str, amount_cents: i64) -> Result<()> {
    let order_rows = query(&format!(
        "SELECT status FROM ONLY type::record({})",
        sq(order_id)
    ))
    .await?;
    let status = order_rows
        .first()
        .and_then(|v| v.get("status"))
        .and_then(|s| s.as_str())
        .unwrap_or("");
    if status != ORDER_STATUS_PENDING_PAYMENT && !status.is_empty() {
        return Ok(()); // вече обработена
    }

    let reservations = active_reservations(order_id).await?;
    let mut statements: Vec<String> = vec![
        format!(
            "UPDATE orders SET status = '{}', paid_at = time::now() WHERE id = type::record({}) AND status = '{}'",
            ORDER_STATUS_PAID,
            sq(order_id),
            ORDER_STATUS_PENDING_PAYMENT
        ),
        format!(
            "UPDATE payment SET status = '{}', provider_intent_id = {}, amount_cents = {} \
             WHERE order_id = type::record({})",
            PAYMENT_STATUS_SUCCEEDED,
            sq(intent_id),
            amount_cents,
            sq(order_id)
        ),
    ];
    for (res_id, pid, vid, qty, level) in reservations.iter() {
        match vid {
            Some(vid) => statements.push(format!(
                "UPDATE variant SET stock_quantity = stock_quantity - {}, reserved_quantity = reserved_quantity - {} \
                 WHERE id = type::record({}) AND reserved_quantity >= {} AND stock_quantity >= {}",
                qty, qty, sq(vid), qty, qty
            )),
            None => statements.push(format!(
                "UPDATE product SET stock_quantity = stock_quantity - {}, reserved_quantity = reserved_quantity - {} \
                 WHERE id = type::record({}) AND reserved_quantity >= {} AND stock_quantity >= {}",
                qty, qty, sq(pid), qty, qty
            )),
        }
        // MSI: стоката напуска нивото на разпределилия склад.
        if let Some(level) = level {
            statements.push(format!(
                "UPDATE type::record({}) SET quantity = quantity - {}",
                sq(level),
                qty
            ));
        }
        statements.push(format!(
            "UPDATE stock_reservation SET status = 'committed' WHERE id = type::record({})",
            sq(res_id)
        ));
    }

    transaction_multi(statements).await?;

    // Документален номер по чл. 52о за всяка доставка; фактурата (ако има)
    // го ползва като свой номер.
    if let Err(e) = crate::pages::invoice_api::ensure_doc_no(order_id).await {
        tracing::warn!("doc_no assignment failed for {}: {}", order_id, e);
    }

    // Юридическо лице с платена поръчка дължи фактура — издаваме я
    // автоматично при плащането.
    match crate::pages::invoice_api::issue_invoice_for_order(order_id).await {
        Ok(Some(inv)) => tracing::info!("invoice {} issued for order {}", inv.number, order_id),
        Ok(None) => {}
        Err(e) => tracing::warn!("auto invoice failed for {}: {}", order_id, e),
    }

    if let Ok(Some(o)) = crate::pages::order_api::load_order(order_id).await {
        crate::server::notifier::push_order_event(
            &o.user_id,
            crate::models::EVENT_ORDER_PAID,
            serde_json::json!({
                "code": o.code.clone(),
                "total": format!("{:.2} €", crate::models::from_cents(o.final_cents)),
            }),
        )
        .await;
    }
    crate::server::webhooks::emit("order.paid", order_id).await;
    Ok(())
}

async fn mark_failed(order_id: &str, intent_id: &str) -> Result<()> {
    let reservations = active_reservations(order_id).await?;
    let mut statements: Vec<String> = vec![
        format!(
            "UPDATE orders SET status = '{}' WHERE id = type::record({}) AND status = '{}'",
            ORDER_STATUS_PAYMENT_FAILED,
            sq(order_id),
            ORDER_STATUS_PENDING_PAYMENT
        ),
        format!(
            "UPDATE payment SET status = '{}', provider_intent_id = {} WHERE order_id = type::record({})",
            PAYMENT_STATUS_FAILED,
            sq(intent_id),
            sq(order_id)
        ),
    ];
    for (res_id, pid, vid, qty, _level) in reservations.iter() {
        match vid {
            Some(vid) => statements.push(format!(
                "UPDATE variant SET reserved_quantity = reserved_quantity - {} \
                 WHERE id = type::record({}) AND reserved_quantity >= {}",
                qty, sq(vid), qty
            )),
            None => statements.push(format!(
                "UPDATE product SET reserved_quantity = reserved_quantity - {} \
                 WHERE id = type::record({}) AND reserved_quantity >= {}",
                qty, sq(pid), qty
            )),
        }
        statements.push(format!(
            "UPDATE stock_reservation SET status = 'released' WHERE id = type::record({})",
            sq(res_id)
        ));
    }

    transaction_multi(statements).await?;
    Ok(())
}

pub struct WebhookOutcome {
    pub event_id: String,
    pub handled: bool,
    pub message: String,
}

/// Обработва Stripe събитие (след сверка на подписа). Идемпотентно —
/// събитието се записва в `provider_event` и при повтор се игнорира.
pub async fn handle_event(event: &Value) -> Result<WebhookOutcome> {
    let event_id = event
        .get("id")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let event_type = event
        .get("type")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if event_id.is_empty() {
        return Err(AppError::Json("Събитието няма id".to_string()));
    }

    let existing = query(&format!(
        "SELECT id FROM provider_event WHERE provider = 'stripe' AND event_id = {} LIMIT 1",
        sq(&event_id)
    ))
    .await?;
    if !existing.is_empty() {
        return Ok(WebhookOutcome {
            event_id,
            handled: false,
            message: "вече обработено".to_string(),
        });
    }

    let data = event.get("data").and_then(|d| d.get("object")).cloned();
    let obj = match data {
        Some(o) => o,
        None => Value::Null,
    };

    let order_id = obj
        .get("metadata")
        .and_then(|m| m.get("order_id"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let mut handled = true;
    let mut message = event_type.clone();

    match event_type.as_str() {
        "checkout.session.completed" => {
            let intent = obj
                .get("payment_intent")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if let Some(oid) = order_id {
                let amount = obj
                    .get("amount_total")
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0);
                // Сверка на сумата от събитието с очакваната по поръчката —
                // defense-in-depth (подписът вече е проверен).
                if let Ok(Some(o)) = crate::pages::order_api::load_order(&oid).await {
                    if amount > 0 && amount != o.final_cents {
                        tracing::warn!(
                            "stripe: amount mismatch за поръчка {} (събитие {}, поръчка {}) — не се маркира платена",
                            oid, amount, o.final_cents
                        );
                        return Ok(WebhookOutcome {
                            event_id,
                            handled: false,
                            message: "amount mismatch".to_string(),
                        });
                    }
                }
                mark_paid(&oid, &intent, amount).await?;
                message = "платено".to_string();
            }
        }
        "checkout.session.async_payment_failed" => {
            let intent = obj
                .get("payment_intent")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if let Some(oid) = order_id {
                mark_failed(&oid, &intent).await?;
                message = "провалено".to_string();
            }
        }
        _ => {
            handled = false;
            message = "несвързано събитие".to_string();
        }
    }

    if handled {
        query(&format!(
            "CREATE provider_event SET provider = 'stripe', event_id = {}",
            sq(&event_id)
        ))
        .await?;
    }

    Ok(WebhookOutcome {
        event_id,
        handled,
        message,
    })
}

/// Axum обработчик на `/webhook/stripe` — сваля raw body и сверява подписа.
pub async fn webhook(
    headers: axum::http::HeaderMap,
    body: axum::body::Bytes,
) -> impl axum::response::IntoResponse {
    use axum::http::StatusCode;
    use axum::response::IntoResponse;

    let signature = headers
        .get("stripe-signature")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let raw = String::from_utf8_lossy(&body).to_string();

    if CONFIG.webhook_secret.is_empty() {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            "STRIPE_WEBHOOK_SECRET липсва",
        )
            .into_response();
    }
    if !verify_signature(&CONFIG.webhook_secret, signature, &raw) {
        return (StatusCode::UNAUTHORIZED, "bad signature").into_response();
    }

    match serde_json::from_str::<Value>(&raw) {
        Ok(event) => match handle_event(&event).await {
            Ok(out) => (StatusCode::OK, format!("{}: {}", out.event_id, out.message)).into_response(),
            Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
        },
        Err(e) => (StatusCode::BAD_REQUEST, e.to_string()).into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sign_and_verify_roundtrip() {
        let secret = "whsec_test";
        let body = r#"{"id":"evt_1","type":"checkout.session.completed"}"#;
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let sig = sign_payload(secret, &format!("{}.{}", ts, body));
        let header = format!("t={},v1={}", ts, sig);
        assert!(verify_signature(secret, &header, body));
    }

    #[test]
    fn test_wrong_signature_rejected() {
        let body = "{}";
        assert!(!verify_signature("whsec_a", "t=1,v1=deadbeef", body));
    }

    #[test]
    fn test_expired_timestamp_rejected() {
        let secret = "whsec_test";
        let body = "{}";
        let old = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs()
            - 3600;
        let sig = sign_payload(secret, &format!("{}.{}", old, body));
        assert!(!verify_signature(secret, &format!("t={},v1={}", old, sig), body));
    }
}

/// Създава refund в Stripe за PaymentIntent. Връща id на refund (re_...).
pub async fn refund_payment(intent_id: &str, amount_cents: i64) -> Result<String> {
    if CONFIG.secret_key.is_empty() {
        return Err(AppError::Stripe("err.stripe_not_configured".to_string()));
    }
    if !intent_id.starts_with("pi_") {
        return Err(AppError::Stripe("err.refund_failed".to_string()));
    }
    let mut fields: Vec<(String, String)> = vec![
        ("payment_intent".to_string(), intent_id.to_string()),
        ("amount".to_string(), amount_cents.to_string()),
    ];
    let resp = http_client()
        .post(format!("{}/v1/refunds", CONFIG.api_base))
        .basic_auth(&CONFIG.secret_key, Option::<&str>::None)
        .form(&fields)
        .send()
        .await?;
    let status = resp.status();
    let body: Value = resp.json().await?;
    if !status.is_success() {
        let msg = body
            .get("error")
            .and_then(|e| e.get("message"))
            .and_then(|m| m.as_str())
            .unwrap_or("Stripe refund error");
        return Err(AppError::Stripe(msg.to_string()));
    }
    body.get("id")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| AppError::Stripe("Липсва id на refund".to_string()))
}

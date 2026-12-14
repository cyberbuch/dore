#![cfg(feature = "server")]

//! Paysera Checkout като платежен плъгин (карти и банкови връзки).
//!
//! Заявка: параметрите се URL-кодират, base64-ват (URL-safe) и се
//! подписват с `md5(data + project_password)`; клиентът се пренасочва с
//! авто-форма към `https://www.paysera.com/pay/`.
//! Callback: `ss1 = md5(data + password)`; `status = 1` означава
//! платена поръчка.

use crate::models::{Order, ORDER_STATUS_PAID, ORDER_STATUS_PENDING_PAYMENT};
use crate::pages::admin_api::{load_paysera_settings, PayseraSettings, PaymentSession};
use axum::extract::{Form, Query};
use base64::Engine;
use std::collections::HashMap;

const PAY_URL: &str = "https://www.paysera.com/pay/";

fn md5_hex(input: &str) -> String {
    format!("{:x}", md5::compute(input.as_bytes()))
}

/// PHP-стилно URL кодиране (интервал → `+`).
fn php_urlencode(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{:02X}", byte)),
        }
    }
    out
}

fn urlencode_query(params: &[(String, String)]) -> String {
    params
        .iter()
        .map(|(k, v)| format!("{}={}", php_urlencode(k), php_urlencode(v)))
        .collect::<Vec<_>>()
        .join("&")
}

fn decode_data(data: &str) -> Result<String, String> {
    let standard: String = data
        .chars()
        .map(|c| match c {
            '-' => '+',
            '_' => '/',
            other => other,
        })
        .collect();
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(standard.as_bytes())
        .map_err(|_| "err.paysera_callback".to_string())?;
    Ok(String::from_utf8_lossy(&bytes).to_string())
}

/// Правилен percent-decode: байтовете се сглобяват и после се четат като
/// UTF-8 (старата версия превръщаше всеки байт в отделен char и чупеше
/// кирилицата и другите многобайтови символи).
fn urldecode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'+' {
            out.push(b' ');
            i += 1;
        } else if bytes[i] == b'%' && i + 2 < bytes.len() {
            match u8::from_str_radix(std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or(""), 16) {
                Ok(b) => {
                    out.push(b);
                    i += 3;
                }
                Err(_) => {
                    out.push(bytes[i]);
                    i += 1;
                }
            }
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn parse_query(text: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for pair in text.split('&') {
        let (key, value) = match pair.split_once('=') {
            Some((k, v)) => (k, v),
            None => continue,
        };
        map.insert(urldecode(key), urldecode(value));
    }
    map
}

/// Създава авто-форма за плащане към Paysera.
pub async fn create_session(
    s: &PayseraSettings,
    order: &Order,
) -> Result<PaymentSession, String> {
    if s.project_id.trim().is_empty() || s.project_password.trim().is_empty() {
        return Err("err.plugin_not_configured".into());
    }
    let base = public_base(s);
    let mut params: Vec<(String, String)> = vec![
        ("projectid".into(), s.project_id.trim().to_string()),
        ("orderid".into(), order.code.clone()),
        ("amount".into(), order.final_cents.max(0).to_string()),
        ("currency".into(), crate::models::CURRENCY_EUR.to_uppercase()),
        ("accepturl".into(), format!("{}/orders/{}", base, order.id)),
        (
            "cancelurl".into(),
            format!("{}/checkout/payment/{}", base, order.id),
        ),
        ("callbackurl".into(), format!("{}/webhook/paysera", base)),
        ("version".into(), "1.8".into()),
        ("paytext".into(), format!("Поръчка {}", order.code)),
        ("lang".into(), "BUL".into()),
        ("test".into(), if s.test_mode { "1" } else { "0" }.into()),
    ];
    if let Some(address) = &order.address {
        params.push(("p_firstname".into(), address.name.clone()));
    }
    if let Some(email) = buyer_email(order).await {
        params.push(("p_email".into(), email));
    }

    let data = base64::engine::general_purpose::STANDARD.encode(urlencode_query(&params));
    let data = data.replace('+', "_").replace('/', "-");
    let sign = md5_hex(&format!("{}{}", data, s.project_password.trim()));

    Ok(PaymentSession {
        url: None,
        form_action: Some(PAY_URL.to_string()),
        form_fields: vec![("data".into(), data), ("sign".into(), sign)],
    })
}

/// Имейлът на купувача — от user записа на поръчката (за p_email при Paysera).
async fn buyer_email(order: &Order) -> Option<String> {
    use crate::db::query;
    use crate::db_helpers::sq;
    let uid = order.user_id.trim();
    if uid.is_empty() {
        return None;
    }
    let full = if uid.contains(':') {
        uid.to_string()
    } else {
        format!("user:{}", uid)
    };
    let rows = query(&format!("SELECT email FROM ONLY type::record({})", sq(&full)))
        .await
        .ok()?;
    rows.first()?.get("email")?.as_str().map(|s| s.to_string())
}

fn public_base(s: &PayseraSettings) -> String {
    let stored = s.public_base_url.trim();
    if !stored.is_empty() {
        return stored.trim_end_matches('/').to_string();
    }
    dotenvy::dotenv().ok();
    std::env::var("PUBLIC_BASE_URL")
        .unwrap_or_else(|_| "http://127.0.0.1:8091".to_string())
}

/// Обработва Paysera callback (GET или POST). Връща (HTTP статус, тяло).
pub async fn callback(params: HashMap<String, String>) -> (u16, String) {
    let settings = match load_paysera_settings().await {
        Ok(s) => s,
        Err(e) => {
            tracing::warn!("paysera: настройките не се зареди: {}", e);
            return (500, String::new());
        }
    };
    let data = params.get("data").cloned().unwrap_or_default();
    let ss1 = params.get("ss1").cloned().unwrap_or_default();
    tracing::info!("paysera callback: data={} ss1={}", data.len(), ss1.len());
    if data.is_empty() || ss1.is_empty() {
        tracing::warn!("paysera: callback без data/ss1 (вероятно е включено криптиране)");
        return (400, String::new());
    }
    let expected = md5_hex(&format!("{}{}", data, settings.project_password.trim()));
    if expected != ss1 {
        tracing::warn!("paysera: невалиден подпис на callback");
        return (400, String::new());
    }
    let decoded = match decode_data(&data) {
        Ok(d) => d,
        Err(e) => { tracing::warn!("paysera: декодиране неуспешно: {}", e); return (400, String::new()); }
    };
    let fields = parse_query(&decoded);
    let order_id = fields.get("orderid").cloned().unwrap_or_default();
    let status = fields.get("status").cloned().unwrap_or_default();
    tracing::info!("paysera callback: orderid={} status={}", order_id, status);
    if status == "1" {
        if let Err(e) = mark_paid(&order_id, &fields).await {
            tracing::warn!("paysera: не можа да отбележи поръчката {}: {}", order_id, e);
            return (500, String::new());
        }
    }
    (200, "OK".to_string())
}

/// Отбелязва поръчката като платена: комитира резервациите, списва
/// наличността, издава фактура и уведомява.
async fn mark_paid(order_ref: &str, fields: &HashMap<String, String>) -> Result<(), String> {
    use crate::db::{query, transaction_multi};
    use crate::db_helpers::sq;
    use crate::models::PAYMENT_STATUS_SUCCEEDED;

    // Paysera изпраща кода на поръчката (orderid), а не вътрешния id.
    let found = query(&format!(
        "SELECT id FROM orders WHERE code = {} LIMIT 1",
        sq(order_ref)
    ))
    .await
    .map_err(|e| e.to_string())?;
    let order_id = found
        .first()
        .and_then(|v| v.get("id"))
        .and_then(|x| x.as_str())
        .unwrap_or(order_ref)
        .to_string();

    let order_rows = query(&format!(
        "SELECT status, final_cents FROM ONLY type::record({})",
        sq(&order_id)
    ))
    .await
    .map_err(|e| e.to_string())?;
    let row = order_rows.first();
    let status = row
        .and_then(|v| v.get("status"))
        .and_then(|s| s.as_str())
        .unwrap_or("");
    let final_cents = row
        .and_then(|v| v.get("final_cents"))
        .and_then(|x| x.as_i64())
        .unwrap_or(0);
    if status != ORDER_STATUS_PENDING_PAYMENT && !status.is_empty() {
        return Ok(()); // вече обработена
    }

    // Сумата и валутата трябва да съвпадат с поръчката (според спецификацията).
    let amount_ok = fields
        .get("amount")
        .map(|v| v == &final_cents.to_string())
        .unwrap_or(true);
    let currency_ok = fields
        .get("currency")
        .map(|v| v == &crate::models::CURRENCY_EUR.to_uppercase())
        .unwrap_or(true);
    if !amount_ok || !currency_ok {
        tracing::warn!(
            "paysera: callback за {} не съвпада (amount/currency) — не се изпълнява",
            order_id
        );
        return Ok(());
    }

    let reservations = query(&format!(
        "SELECT id, product_id, variant_id, quantity, level FROM stock_reservation \
         WHERE order_id = type::record({}) AND status = 'active'",
        sq(&order_id)
    ))
    .await
    .map_err(|e| e.to_string())?;

    let mut statements: Vec<String> = vec![
        format!(
            "UPDATE orders SET status = '{}', paid_at = time::now() \
             WHERE id = type::record({}) AND status = '{}'",
            ORDER_STATUS_PAID,
            sq(&order_id),
            ORDER_STATUS_PENDING_PAYMENT
        ),
        format!(
            "UPDATE payment SET status = '{}' WHERE order_id = type::record({})",
            PAYMENT_STATUS_SUCCEEDED,
            sq(&order_id)
        ),
    ];
    for r in reservations.iter() {
        let pid = r.get("product_id").and_then(|v| v.as_str()).unwrap_or("");
        let vid = r.get("variant_id").and_then(|v| v.as_str());
        let qty = r.get("quantity").and_then(|v| v.as_i64()).unwrap_or(0);
        match vid {
            Some(vid) => statements.push(format!(
                "UPDATE variant SET stock_quantity = stock_quantity - {}, \
                 reserved_quantity = reserved_quantity - {} WHERE id = type::record({}) \
                 AND reserved_quantity >= {} AND stock_quantity >= {}",
                qty, qty, sq(vid), qty, qty
            )),
            None => statements.push(format!(
                "UPDATE product SET stock_quantity = stock_quantity - {}, \
                 reserved_quantity = reserved_quantity - {} WHERE id = type::record({}) \
                 AND reserved_quantity >= {} AND stock_quantity >= {}",
                qty, qty, sq(pid), qty, qty
            )),
        }
        // MSI: стоката напуска нивото на разпределилия склад.
        if let Some(level) = r.get("level").and_then(|v| v.as_str()) {
            statements.push(format!(
                "UPDATE type::record({}) SET quantity = quantity - {}",
                sq(level),
                qty
            ));
        }
        statements.push(format!(
            "UPDATE stock_reservation SET status = 'committed' WHERE id = type::record({})",
            sq(r.get("id").and_then(|v| v.as_str()).unwrap_or(""))
        ));
    }
    transaction_multi(statements).await.map_err(|e| e.to_string())?;

    let _ = crate::pages::invoice_api::ensure_doc_no(&order_id).await;
    if let Ok(Some(_)) = crate::pages::invoice_api::issue_invoice_for_order(&order_id).await {
        tracing::info!("paysera: фактура издадена за {}", order_id);
    }
    let order = crate::pages::order_api::load_order(&order_id)
        .await
        .ok()
        .flatten();
    if let Some(o) = order {
        crate::server::notifier::push_order_event(
            &o.user_id,
            crate::models::EVENT_ORDER_PAID,
            serde_json::json!({
                "code": o.code,
                "total": crate::models::format_money(
                    crate::models::from_cents(o.final_cents),
                    crate::i18n::Locale::Bg
                )
            }),
        )
        .await;
    }
    crate::server::webhooks::emit("order.paid", &order_id).await;
    Ok(())
}

/// axum handler за GET `/webhook/paysera`.
pub async fn webhook_get(
    Query(params): Query<HashMap<String, String>>,
) -> axum::response::Response {
    webhook_handler(params).await
}

/// axum handler за POST `/webhook/paysera`.
pub async fn webhook_post(
    Form(params): Form<HashMap<String, String>>,
) -> axum::response::Response {
    webhook_handler(params).await
}

/// axum handler за `/webhook/paysera` (Paysera може да изпраща GET или POST).
pub async fn webhook_handler(params: HashMap<String, String>) -> axum::response::Response {
    let (status, body) = callback(params).await;
    let mut response = axum::response::Response::builder().status(status);
    if body == "OK" {
        response = response.header("Content-Type", "text/plain");
    }
    response
        .body(axum::body::Body::from(body))
        .unwrap_or_else(|_| axum::response::Response::new(axum::body::Body::empty()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_encoding_and_sign() {
        let params = vec![
            ("projectid".to_string(), "123".to_string()),
            ("orderid".to_string(), "SO 1".to_string()),
        ];
        let query = urlencode_query(&params);
        assert_eq!(query, "projectid=123&orderid=SO+1");
        let data = base64::engine::general_purpose::STANDARD.encode(&query);
        let sign = md5_hex(&format!("{}{}", data, "secret"));
        assert_eq!(sign.len(), 32);
    }

    #[test]
    fn decodes_callback_data() {
        let query = "orderid=SO1&status=1&amount=2500&currency=EUR";
        let data = base64::engine::general_purpose::STANDARD.encode(query);
        let decoded = decode_data(&data).expect("декодиране");
        let fields = parse_query(&decoded);
        assert_eq!(fields.get("orderid").map(String::as_str), Some("SO1"));
        assert_eq!(fields.get("status").map(String::as_str), Some("1"));
        assert_eq!(fields.get("amount").map(String::as_str), Some("2500"));
    }

    #[test]
    fn decodes_utf8_percent_encoded() {
        // "Поръчка" като percent-encoded UTF-8 — старият декодер връщаше
        // развалени знаци, новият връща правилния низ.
        let raw = "paytext=%D0%9F%D0%BE%D1%80%D1%8A%D1%87%D0%BA%D0%B0";
        let fields = parse_query(raw);
        assert_eq!(fields.get("paytext").map(String::as_str), Some("Поръчка"));
    }

    #[test]
    fn url_safe_data_roundtrip() {
        let raw = "a+b/c=d";
        let data = base64::engine::general_purpose::STANDARD.encode(raw).replace('+', "_").replace('/', "-");
        assert_eq!(decode_data(&data).as_deref(), Ok(raw));
    }
}

//! Плъгин BoxNow — Partner API (шкафове).
//!
//! OAuth 2.0 client credentials: POST /auth-sessions дава access_token
//! (Bearer). Товарителница: POST /delivery-requests; отказ:
//! POST /parcels/{id}:cancel; етикет: GET /parcels/{id}/label.pdf.
//! Статусът се публикува по webhook, не по polling. Настройките се
//! четат от базата (BoxNowSettings).

use crate::models::Order;
use crate::pages::admin_api::{BoxNowSettings, BoxNowShipment};
use serde_json::{json, Value};

const STAGE_BASE: &str = "https://api-stage.boxnow.bg/api/v1";
const PROD_BASE: &str = "https://api-production.boxnow.bg/api/v1";

fn base_url(s: &BoxNowSettings) -> &'static str {
    if s.test_mode {
        STAGE_BASE
    } else {
        PROD_BASE
    }
}

/// Телефонът трябва да е в международен формат (+359…).
fn international_phone(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.starts_with('+') {
        return trimmed.to_string();
    }
    let digits: String = trimmed.chars().filter(|c| c.is_ascii_digit()).collect();
    if let Some(rest) = digits.strip_prefix("00") {
        return format!("+{}", rest);
    }
    if digits.len() == 10 && digits.starts_with('0') {
        return format!("+359{}", &digits[1..]);
    }
    if digits.len() == 12 && digits.starts_with("359") {
        return format!("+{}", digits);
    }
    format!("+{}", digits)
}

async fn post_json(url: &str, token: &str, payload: &Value) -> Result<Value, String> {
    let response = reqwest::Client::new()
        .post(url)
        .bearer_auth(token)
        .json(payload)
        .send()
        .await
        .map_err(|e| {
            tracing::warn!("boxnow: заявката не стигна до {}: {}", url, e);
            "err.boxnow_request"
        })?;
    let status = response.status();
    let body: Value = response.json().await.map_err(|_| "err.boxnow_request".to_string())?;
    if status == reqwest::StatusCode::UNAUTHORIZED
        || body.get("code").and_then(|c| c.as_str()).is_some()
    {
        let message = body
            .get("message")
            .and_then(|m| m.as_str())
            .unwrap_or("");
        tracing::warn!("boxnow: {} {} → {:?}", status, url, message);
        return Err(if status == reqwest::StatusCode::UNAUTHORIZED {
            "err.boxnow_auth".into()
        } else {
            "err.boxnow_error".into()
        });
    }
    Ok(body)
}

/// Тегли auth отговор (access_token + expires_in).
async fn auth_response(s: &BoxNowSettings) -> Result<Value, String> {
    let url = format!("{}/auth-sessions", base_url(s));
    let payload = json!({
        "grant_type": "client_credentials",
        "client_id": s.client_id.trim(),
        "client_secret": s.client_secret.trim()
    });
    let response = reqwest::Client::new()
        .post(&url)
        .json(&payload)
        .send()
        .await
        .map_err(|e| {
            tracing::warn!("boxnow: auth заявката не стигна: {}", e);
            "err.boxnow_request"
        })?;
    let status = response.status();
    let body: Value = response.json().await.map_err(|_| "err.boxnow_request".to_string())?;
    if status != reqwest::StatusCode::OK {
        tracing::warn!("boxnow: auth неуспешен: {}", status);
        return Err("err.boxnow_auth".into());
    }
    Ok(body)
}

/// Тегли access token (клиент креденшъли).
pub async fn access_token(s: &BoxNowSettings) -> Result<String, String> {
    let body = auth_response(s).await?;
    body.get("access_token")
        .and_then(|v| v.as_str())
        .map(|v| v.to_string())
        .ok_or_else(|| "err.boxnow_auth".to_string())
}

/// Тества креденшъла — тегли токен и връща броя секунди до изтичане.
pub async fn test_connection(s: &BoxNowSettings) -> Result<String, String> {
    let body = auth_response(s).await?;
    let expires = body
        .get("expires_in")
        .map(|v| v.to_string())
        .unwrap_or_else(|| "?".to_string());
    Ok(format!("expires_in={}", expires))
}

/// Създава заявка за доставка до шкаф.
pub async fn create_shipment(s: &BoxNowSettings, order: &Order) -> Result<BoxNowShipment, String> {
    let recipient = order
        .address
        .as_ref()
        .ok_or_else(|| "err.plugin_no_address".to_string())?;
    let token = access_token(s).await?;

    let recipient_email = crate::server::guard::load_user(&order.user_id)
        .await
        .map(|u| u.email)
        .unwrap_or_default();
    let weight: f64 = if s.default_weight.trim().is_empty() {
        1.0
    } else {
        s.default_weight
            .trim()
            .parse()
            .map_err(|_| "err.boxnow_weight".to_string())?
    };
    let value = format!(
        "{:.2}",
        crate::models::from_cents(order.final_cents.max(0))
    );

    let payload = json!({
        "orderNumber": order.code,
        "invoiceValue": value,
        "paymentMode": "prepaid",
        "amountToBeCollected": "0.00",
        "allowReturn": true,
        "origin": {
            "contactName": s.sender_name,
            "contactNumber": international_phone(&s.sender_phone),
            "contactEmail": s.sender_email,
            "locationId": s.origin_location_id
        },
        "destination": {
            "contactName": recipient.name,
            "contactNumber": international_phone(&recipient.phone),
            "contactEmail": recipient_email,
            "locationId": s.destination_location_id
        },
        "items": [{
            "id": order.code,
            "name": format!("Поръчка {}", order.code),
            "value": value,
            "weight": weight
        }]
    });

    let url = format!("{}/delivery-requests", base_url(s));
    let body = post_json(&url, &token, &payload).await?;
    let reference = body
        .get("referenceNumber")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "err.boxnow_error".to_string())?
        .to_string();
    let parcel_id = body
        .pointer("/parcels/0/id")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    Ok(BoxNowShipment {
        reference_number: reference,
        parcel_id,
    })
}

/// Отказва доставка по номер на пратка.
pub async fn cancel(s: &BoxNowSettings, parcel_id: &str) -> Result<(), String> {
    let token = access_token(s).await?;
    let url = format!("{}/parcels/{}:cancel", base_url(s), parcel_id);
    post_json(&url, &token, &json!({})).await.map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_phone_numbers() {
        assert_eq!(international_phone("0888123456"), "+359888123456");
        assert_eq!(international_phone("+359888123456"), "+359888123456");
        assert_eq!(international_phone("00359888123456"), "+359888123456");
        assert_eq!(international_phone("359888123456"), "+359888123456");
    }
}

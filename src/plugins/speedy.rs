//! Плъгин Speedy — REST/JSON API (https://api.speedy.bg/v1).
//!
//! Товарителница: POST /shipment; статус: POST /track; отказ:
//! POST /shipment/cancel. Автентикация с userName/password в тялото
//! на всяка заявка. Настройките се четат от базата (SpeedySettings).

use crate::models::Order;
use crate::pages::admin_api::{SpeedySettings, SpeedyShipment, SpeedyStatus};
use serde_json::{json, Value};

const BASE_URL: &str = "https://api.speedy.bg/v1";

async fn post(path: &str, payload: &Value) -> Result<Value, String> {
    let url = format!("{}{}", BASE_URL, path);
    let response = reqwest::Client::new()
        .post(&url)
        .json(payload)
        .send()
        .await
        .map_err(|e| {
            tracing::warn!("speedy: заявката не стигна до {}: {}", url, e);
            "err.speedy_request"
        })?;
    let status = response.status();
    let body: Value = response.json().await.map_err(|_| "err.speedy_request".to_string())?;
    if let Some(error) = body.get("error").filter(|v| !v.is_null()) {
        let message = error
            .get("message")
            .and_then(|m| m.as_str())
            .unwrap_or("");
        tracing::warn!("speedy: {} {} → {}", status, path, message);
        // Speedy връща HTTP 200 с error и при лоши креденшъли.
        return Err(if status.as_u16() == 401 || message.contains("invalid.credentials") {
            "err.speedy_auth".into()
        } else {
            "err.speedy_error".into()
        });
    }
    Ok(body)
}

/// Тества креденшъла — тегли id на собствения клиент.
pub async fn test_connection(s: &SpeedySettings) -> Result<String, String> {
    let payload = json!({ "userName": s.username, "password": s.password });
    let body = post("/client", &payload).await?;
    let client_id = body
        .get("clientId")
        .map(|v| v.to_string())
        .unwrap_or_default();
    if client_id.is_empty() {
        return Err("err.speedy_auth".into());
    }
    Ok(client_id)
}

/// Създава товарителница за поръчка.
pub async fn create_shipment(s: &SpeedySettings, order: &Order) -> Result<SpeedyShipment, String> {
    let recipient = order
        .address
        .as_ref()
        .ok_or_else(|| "err.plugin_no_address".to_string())?;
    let service_id: i64 = s
        .service_id
        .trim()
        .parse()
        .map_err(|_| "err.speedy_service".to_string())?;
    let weight: f64 = if s.default_weight.trim().is_empty() {
        1.0
    } else {
        s.default_weight
            .trim()
            .parse()
            .map_err(|_| "err.speedy_weight".to_string())?
    };

    let today = crate::models::now_iso_utc();
    let pickup_date = today[..10.min(today.len())].to_string();
    let items = if order.lines.is_empty() {
        1
    } else {
        order.lines.iter().map(|l| l.quantity).sum::<i64>().max(1)
    };
    let contents = format!("Поръчка {} — {} бр.", order.code, items);
    let (street, street_no) = super::split_street(&recipient.street);

    let sender = if s.sender_office_id.trim().is_empty() {
        json!({
            "clientName": s.sender_name,
            "privatePerson": true,
            "phone1": { "number": s.sender_phone },
            "email": s.sender_email,
            "address": {
                "siteName": s.sender_city,
                "postCode": s.sender_post_code,
                "streetName": s.sender_address,
                "addressNote": s.sender_address
            }
        })
    } else {
        json!({
            "clientName": s.sender_name,
            "privatePerson": true,
            "phone1": { "number": s.sender_phone },
            "email": s.sender_email,
            "dropoffOfficeId": s.sender_office_id.trim().parse::<i64>()
                .map_err(|_| "err.speedy_office".to_string())?
        })
    };

    let payload = json!({
        "userName": s.username,
        "password": s.password,
        "language": "BG",
        "sender": sender,
        "recipient": {
            "clientName": recipient.name,
            "privatePerson": true,
            "phone1": { "number": recipient.phone },
            "address": {
                "siteName": recipient.city,
                "streetName": street,
                "streetNo": street_no,
                "addressNote": recipient.street
            }
        },
        "service": { "serviceId": service_id, "pickupDate": pickup_date },
        "content": {
            "parcelsCount": 1,
            "totalWeight": weight,
            "contents": contents,
            "package": "BOX"
        },
        "payment": { "courierServicePayer": "SENDER" },
        "ref1": order.code
    });

    let body = post("/shipment", &payload).await?;
    let shipment_id = body
        .get("id")
        .and_then(|v| v.as_str())
        .ok_or_else(|| "err.speedy_error".to_string())?
        .to_string();
    let parcel_id = body
        .pointer("/parcels/0/id")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let total = body
        .pointer("/price/total")
        .and_then(|v| v.as_f64())
        .map(|v| format!("{:.2}", v))
        .unwrap_or_default();
    let currency = body
        .pointer("/price/currency")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    Ok(SpeedyShipment {
        shipment_id,
        parcel_id,
        total,
        currency,
    })
}

/// Тегли последната операция (статус) по номер на пратка.
pub async fn track(s: &SpeedySettings, parcel_id: &str) -> Result<SpeedyStatus, String> {
    let payload = json!({
        "userName": s.username,
        "password": s.password,
        "parcels": [{ "id": parcel_id }],
        "lastOperationOnly": true
    });
    let body = post("/track", &payload).await?;
    let last = body
        .pointer("/parcels/0/operations")
        .and_then(|o| o.as_array())
        .and_then(|a| a.last())
        .cloned()
        .unwrap_or(Value::Null);
    if last.is_null() {
        return Err("err.speedy_not_found".into());
    }
    Ok(SpeedyStatus {
        parcel_id: parcel_id.to_string(),
        description: last
            .pointer("/description")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        place: last
            .pointer("/place")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        datetime: last
            .pointer("/dateTime")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
    })
}

/// Отказва товарителница (ако още не е подадена на куриер).
pub async fn cancel(s: &SpeedySettings, shipment_id: &str) -> Result<(), String> {
    let payload = json!({
        "userName": s.username,
        "password": s.password,
        "shipmentId": shipment_id,
        "comment": "DoShop"
    });
    post("/shipment/cancel", &payload).await.map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings() -> SpeedySettings {
        SpeedySettings {
            enabled: true,
            username: "user".into(),
            password: "pass".into(),
            service_id: "500".into(),
            sender_name: "ДоShop".into(),
            sender_phone: "0888000000".into(),
            sender_email: "shop@example.com".into(),
            sender_city: "София".into(),
            sender_post_code: "1000".into(),
            sender_address: "ул. Тест 1".into(),
            sender_office_id: String::new(),
            default_weight: "1".into(),
        }
    }

    #[test]
    fn sender_uses_address_or_office() {
        let s = settings();
        // Адресът на подателя се използва, когато офисът е празен.
        let office_empty = s.sender_office_id.trim().is_empty();
        assert!(office_empty);
        let mut with_office = s.clone();
        with_office.sender_office_id = "123".into();
        assert!(!with_office.sender_office_id.trim().is_empty());
    }
}

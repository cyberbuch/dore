#![cfg(feature = "server")]

//! Изходящи webhooks (ROADMAP 2.2): събития към ERP/склад системи.
//! Всяко събитие се записва в опашка (`webhook_delivery`), а фонов worker
//! прави POST с HMAC-SHA256 подпис (`X-DoShop-Signature: sha256=<hex>`)
//! и ограничени повторения с експоненциален backoff.

use hmac::{Hmac, Mac};
use sha2::Sha256;

use crate::db::query;
use crate::db_helpers::sq;

const MAX_ATTEMPTS: i64 = 5;

/// HMAC-SHA256 подпис на тялото с тайния ключ на абонамента.
pub fn sign(secret: &str, body: &str) -> String {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes())
        .expect("HMAC приема ключ с всякаква дължина");
    mac.update(body.as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

/// Изпраща събитие към всички активни абонаменти за него — записва редове в
/// опашката. Грешките само се логват: събитието не бива да провали поръчка.
pub async fn emit(event: &str, order_id: &str) {
    match enqueue(event, order_id).await {
        Ok(n) if n > 0 => tracing::info!("webhook {}: queued {} delivery(ies)", event, n),
        Ok(_) => {}
        Err(e) => tracing::warn!("webhook {} enqueue failed: {}", event, e),
    }
}

async fn enqueue(event: &str, order_id: &str) -> Result<usize, crate::error::AppError> {
    let subs = query("SELECT id, events FROM webhook_sub WHERE active = true").await?;
    let order = crate::pages::order_api::load_order(order_id)
        .await
        .ok()
        .flatten();
    let payload = serde_json::json!({
        "event": event,
        "order_id": order_id,
        "order": order,
    })
    .to_string();

    let mut queued = 0usize;
    for sub in subs.iter() {
        let sid = sub.get("id").and_then(|v| v.as_str()).unwrap_or("");
        let wants = sub
            .get("events")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|e| e.as_str())
                    .any(|e| e == event || e == "*")
            })
            .unwrap_or(false);
        if sid.is_empty() || !wants {
            continue;
        }
        query(&format!(
            "CREATE webhook_delivery SET sub_id = type::record({}), event = {}, \
             payload = {}, status = 'pending', attempts = 0, \
             next_attempt_at = time::now(), created_at = time::now()",
            sq(sid),
            sq(event),
            sq(&payload)
        ))
        .await?;
        queued += 1;
    }
    Ok(queued)
}

/// Обработва чакащите доставки — виква се от фонов worker на всеки ~30 s.
pub async fn process_pending_deliveries(batch: i64) -> Result<usize, crate::error::AppError> {
    let rows = query(&format!(
        "SELECT id, sub_id, event, payload, attempts, next_attempt_at FROM webhook_delivery \
         WHERE status = 'pending' AND next_attempt_at <= time::now() \
         ORDER BY next_attempt_at ASC LIMIT {}",
        batch.clamp(1, 50)
    ))
    .await?;
    if rows.is_empty() {
        return Ok(0);
    }

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()?;

    let mut done = 0usize;
    for row in rows.iter() {
        let id = row.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let sub_id = row
            .get("sub_id")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let event = row.get("event").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let payload = row
            .get("payload")
            .and_then(|v| v.as_str())
            .unwrap_or("{}")
            .to_string();
        let attempts = row.get("attempts").and_then(|v| v.as_i64()).unwrap_or(0);
        if id.is_empty() || sub_id.is_empty() {
            continue;
        }

        let sub_rows = query(&format!(
            "SELECT url, secret FROM ONLY type::record({})",
            sq(&sub_id)
        ))
        .await?;
        let (url, secret) = match sub_rows.first() {
            Some(s) => (
                s.get("url").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                s.get("secret").and_then(|v| v.as_str()).unwrap_or("").to_string(),
            ),
            None => {
                mark(&id, "failed", attempts + 1, "абонаментът липсва").await?;
                continue;
            }
        };
        if url.is_empty() {
            mark(&id, "failed", attempts + 1, "URL-ът е празен").await?;
            continue;
        }

        let signature = sign(&secret, &payload);
        let result = client
            .post(&url)
            .header("Content-Type", "application/json")
            .header("X-DoShop-Event", &event)
            .header("X-DoShop-Delivery", &id)
            .header("X-DoShop-Signature", format!("sha256={}", signature))
            .body(payload)
            .send()
            .await;

        match result {
            Ok(resp) if resp.status().is_success() => {
                mark(&id, "delivered", attempts + 1, "").await?;
                done += 1;
            }
            Ok(resp) => {
                let err = format!("HTTP {}", resp.status().as_u16());
                retry_or_fail(&id, attempts, &err).await?;
            }
            Err(e) => {
                retry_or_fail(&id, attempts, &e.to_string()).await?;
            }
        }
    }
    Ok(done)
}

async fn retry_or_fail(id: &str, attempts: i64, error: &str) -> Result<(), crate::error::AppError> {
    let next = attempts + 1;
    if next >= MAX_ATTEMPTS {
        mark(id, "failed", next, error).await
    } else {
        // 60s, 120s, 240s, 480s между опитите.
        let delay = 60 * 2i64.pow(next as u32);
        query(&format!(
            "UPDATE webhook_delivery SET status = 'pending', attempts = {}, \
             next_attempt_at = time::now() + {}s, last_error = {} WHERE id = type::record({})",
            next,
            delay,
            sq(error),
            sq(id)
        ))
        .await?;
        Ok(())
    }
}

async fn mark(
    id: &str,
    status: &str,
    attempts: i64,
    error: &str,
) -> Result<(), crate::error::AppError> {
    let err_sql = if error.is_empty() {
        "last_error = NONE".to_string()
    } else {
        format!("last_error = {}", sq(error))
    };
    query(&format!(
        "UPDATE webhook_delivery SET status = {}, attempts = {}, {} WHERE id = type::record({})",
        sq(status),
        attempts,
        err_sql,
        sq(id)
    ))
    .await?;
    Ok(())
}

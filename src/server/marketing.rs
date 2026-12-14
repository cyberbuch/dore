#![cfg(feature = "server")]

//! Email маркетинг (ROADMAP 2.3): напомняне за изоставена количка, newsletter
//! и рожден ден. Всичко минава през опашката `notification_event` — тоест
//! през предпочитанията на потребителя и SMTP настройките от админ панела.

use crate::db::query;
use crate::db_helpers::sq;
use crate::error::Result;
use crate::models::{EVENT_BIRTHDAY, EVENT_CART_REMINDER, EVENT_NEWSLETTER};
use serde_json::json;

fn base_url() -> String {
    dotenvy::dotenv().ok();
    std::env::var("PUBLIC_BASE_URL")
        .unwrap_or_else(|_| "http://127.0.0.1:8091".to_string())
        .trim_end_matches('/')
        .to_string()
}

/// Текущо време от базата като ISO низ — без допълнителни зависимости и
/// без разминаване между приложението и базата.
async fn now_iso() -> Result<String> {
    let rows = query("RETURN type::string(time::now())").await?;
    Ok(rows
        .first()
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string())
}

/// Напомня за колички с артикули, недокоснати от поне час.
/// Най-много едно напомняне на потребител на всеки 24 часа; само активни
/// потребители (гостите са на localStorage и нямат количка в базата).
pub async fn check_abandoned_carts() -> Result<usize> {
    let cutoff = query("RETURN type::string(time::now() - 1h)").await?;
    let cutoff = cutoff
        .first()
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if cutoff.is_empty() {
        return Ok(0);
    }

    let rows = query("SELECT user, updated_at FROM cart_item WHERE saved = false").await?;
    // Агрегация в Rust: последна активност и брой артикули по потребител.
    let mut by_user: std::collections::HashMap<String, (String, i64)> =
        std::collections::HashMap::new();
    for row in rows.iter() {
        let uid = row.get("user").and_then(|v| v.as_str()).unwrap_or("");
        let at = row.get("updated_at").and_then(|v| v.as_str()).unwrap_or("");
        if uid.is_empty() {
            continue;
        }
        let entry = by_user.entry(uid.to_string()).or_default();
        if at > entry.0.as_str() {
            entry.0 = at.to_string();
        }
        entry.1 += 1;
    }

    let mut sent = 0usize;
    for (uid, (last_at, items)) in by_user {
        if last_at >= cutoff {
            continue; // количката е активна
        }
        let dup = query(&format!(
            "SELECT count() FROM notification_event WHERE event_type = {} \
             AND user_id = type::record({}) AND created_at > time::now() - 24h GROUP ALL",
            sq(EVENT_CART_REMINDER),
            sq(&uid)
        ))
        .await?;
        let dup_count = dup
            .first()
            .and_then(|v| v.get("count"))
            .and_then(|c| c.as_i64())
            .unwrap_or(0);
        if dup_count > 0 {
            continue;
        }
        let user = match crate::server::guard::load_user(&uid).await {
            Ok(u) if u.is_active => u,
            _ => continue,
        };
        crate::server::notifier::push_event(
            &uid,
            &user.email,
            EVENT_CART_REMINDER,
            json!({ "items": items, "url": format!("{}/cart", base_url()) }),
        )
        .await?;
        sent += 1;
    }
    Ok(sent)
}

/// Поздрав за рожден ден — веднъж годишно (дедупликация чрез опашката).
pub async fn check_birthdays() -> Result<usize> {
    let now = now_iso().await?;
    if now.len() < 10 {
        return Ok(0);
    }
    let today_md = &now[5..10];

    let rows =
        query("SELECT id, email, name, birthday FROM user WHERE is_active = true AND birthday != NONE")
            .await?;
    let mut sent = 0usize;
    for row in rows.iter() {
        let uid = row.get("id").and_then(|v| v.as_str()).unwrap_or("");
        let email = row.get("email").and_then(|v| v.as_str()).unwrap_or("");
        let name = row.get("name").and_then(|v| v.as_str()).unwrap_or("");
        let birthday = row.get("birthday").and_then(|v| v.as_str()).unwrap_or("");
        if uid.is_empty() || email.is_empty() || birthday.len() < 10 {
            continue;
        }
        if &birthday[5..10] != today_md {
            continue;
        }
        let dup = query(&format!(
            "SELECT count() FROM notification_event WHERE event_type = {} \
             AND user_id = type::record({}) AND created_at > time::now() - 360d GROUP ALL",
            sq(EVENT_BIRTHDAY),
            sq(&uid)
        ))
        .await?;
        let dup_count = dup
            .first()
            .and_then(|v| v.get("count"))
            .and_then(|c| c.as_i64())
            .unwrap_or(0);
        if dup_count > 0 {
            continue;
        }
        crate::server::notifier::push_event(
            uid,
            email,
            EVENT_BIRTHDAY,
            json!({ "name": name }),
        )
        .await?;
        sent += 1;
    }
    Ok(sent)
}

/// Разпространява newsletter до всички активни потребители — push_event
/// пропуска каналите, изключени в „Известия“; връща броя обработени потребители.
pub async fn newsletter_enqueue(subject: &str, body: &str) -> Result<i64> {
    let rows = query("SELECT id, email FROM user WHERE is_active = true").await?;
    let payload = json!({ "subject": subject, "body": body });
    let mut sent = 0i64;
    for row in rows.iter() {
        let uid = row.get("id").and_then(|v| v.as_str()).unwrap_or("");
        let email = row.get("email").and_then(|v| v.as_str()).unwrap_or("");
        if uid.is_empty() || email.is_empty() {
            continue;
        }
        crate::server::notifier::push_event(uid, email, EVENT_NEWSLETTER, payload.clone()).await?;
        sent += 1;
    }
    Ok(sent)
}

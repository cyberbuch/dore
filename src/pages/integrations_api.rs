use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

// Админ функции за публичния REST API и изходящите webhooks (ROADMAP 2.2).

/// Разрешени webhook събития (споразумение с интеграциите).
pub const WEBHOOK_EVENTS: [&str; 4] = [
    "order.created",
    "order.paid",
    "order.shipped",
    "order.cancelled",
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct ApiKeyRow {
    pub id: String,
    pub name: String,
    pub key_prefix: String,
    pub active: bool,
    pub created_at: Option<String>,
    pub last_used_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct WebhookRow {
    pub id: String,
    pub url: String,
    pub secret: String,
    pub events: Vec<String>,
    pub active: bool,
    pub created_at: Option<String>,
}

#[server]
pub async fn api_keys_list(token: String) -> Result<Vec<ApiKeyRow>, ServerFnError> {
    use crate::db::query;

    crate::server::guard::require_admin(&token).await?;
    let rows = query(
        "SELECT id, name, key_prefix, active, created_at, last_used_at FROM api_key \
         ORDER BY created_at DESC",
    )
    .await
    .map_err(ServerFnError::new)?;
    Ok(rows
        .iter()
        .map(|v| ApiKeyRow {
            id: v.get("id").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            name: v.get("name").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            key_prefix: v
                .get("key_prefix")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string(),
            active: v.get("active").and_then(|x| x.as_bool()).unwrap_or(true),
            created_at: v
                .get("created_at")
                .and_then(|x| x.as_str())
                .map(|s| s.to_string()),
            last_used_at: v
                .get("last_used_at")
                .and_then(|x| x.as_str())
                .map(|s| s.to_string()),
        })
        .collect())
}

/// Създава API ключ и връща ПЪЛНИЯ ключ — показва се само веднъж.
#[server]
pub async fn api_key_create(token: String, name: String) -> Result<String, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    crate::server::guard::require_admin(&token).await?;
    let name = name.trim().to_string();
    if name.is_empty() {
        return Err(ServerFnError::new("err.validation"));
    }
    let key = format!("dsk_{}", crate::models::random_alnum(40).to_lowercase());
    let hash = crate::server::rest::hash_key(&key);
    let prefix: String = key.chars().take(12).collect();
    query(&format!(
        "CREATE api_key SET name = {}, key_hash = {}, key_prefix = {}, \
         active = true, created_at = time::now()",
        sq(&name),
        sq(&hash),
        sq(&prefix)
    ))
    .await
    .map_err(ServerFnError::new)?;
    crate::server::guard::log_admin_action(&token, "apikey.create", &prefix, &name).await;
    Ok(key)
}

#[server]
pub async fn api_key_revoke(token: String, id: String) -> Result<(), ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    crate::server::guard::require_admin(&token).await?;
    query(&format!(
        "UPDATE api_key SET active = false WHERE id = type::record({})",
        sq(&id)
    ))
    .await
    .map_err(ServerFnError::new)?;
    crate::server::guard::log_admin_action(&token, "apikey.revoke", &id, "").await;
    Ok(())
}

#[server]
pub async fn webhooks_list(token: String) -> Result<Vec<WebhookRow>, ServerFnError> {
    use crate::db::query;

    crate::server::guard::require_admin(&token).await?;
    let rows = query("SELECT id, url, secret, events, active, created_at FROM webhook_sub ORDER BY created_at DESC")
        .await
        .map_err(ServerFnError::new)?;
    Ok(rows
        .iter()
        .map(|v| WebhookRow {
            id: v.get("id").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            url: v.get("url").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            secret: v
                .get("secret")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string(),
            events: v
                .get("events")
                .and_then(|x| x.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|e| e.as_str().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_default(),
            active: v.get("active").and_then(|x| x.as_bool()).unwrap_or(true),
            created_at: v
                .get("created_at")
                .and_then(|x| x.as_str())
                .map(|s| s.to_string()),
        })
        .collect())
}

/// Създава или обновява webhook абонамент. `id = None` → нов.
#[server]
pub async fn webhook_save(
    token: String,
    id: Option<String>,
    url: String,
    secret: String,
    events: Vec<String>,
) -> Result<(), ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    crate::server::guard::require_admin(&token).await?;
    let url = url.trim().to_string();
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Err(ServerFnError::new("err.validation"));
    }
    let events: Vec<String> = events
        .into_iter()
        .map(|e| e.trim().to_string())
        .filter(|e| WEBHOOK_EVENTS.contains(&e.as_str()) || e == "*")
        .collect();
    if events.is_empty() {
        return Err(ServerFnError::new("err.validation"));
    }
    // Нативен SurrealQL масив — после се чете с as_array().
    let events_sql = format!(
        "[{}]",
        events
            .iter()
            .map(|e| sq(e))
            .collect::<Vec<_>>()
            .join(", ")
    );

    match id.as_deref().filter(|i| !i.trim().is_empty()) {
        Some(existing) => query(&format!(
            "UPDATE webhook_sub SET url = {}, secret = {}, events = {} WHERE id = type::record({})",
            sq(&url),
            sq(secret.trim()),
            events_sql,
            sq(existing)
        ))
        .await
        .map_err(ServerFnError::new)?,
        None => query(&format!(
            "CREATE webhook_sub SET url = {}, secret = {}, events = {}, \
             active = true, created_at = time::now()",
            sq(&url),
            sq(secret.trim()),
            events_sql
        ))
        .await
        .map_err(ServerFnError::new)?,
    };
    crate::server::guard::log_admin_action(
        &token,
        "webhook.save",
        id.as_deref().unwrap_or("new"),
        &url,
    )
    .await;
    Ok(())
}

#[server]
pub async fn webhook_delete(token: String, id: String) -> Result<(), ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    crate::server::guard::require_admin(&token).await?;
    query(&format!(
        "DELETE webhook_sub WHERE id = type::record({})",
        sq(&id)
    ))
    .await
    .map_err(ServerFnError::new)?;
    crate::server::guard::log_admin_action(&token, "webhook.delete", &id, "").await;
    Ok(())
}

/// Тестово събитие „ping“ към абонамента — минава през същата опашка.
#[server]
pub async fn webhook_test(token: String, id: String) -> Result<(), ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    crate::server::guard::require_admin(&token).await?;
    query(&format!(
        "CREATE webhook_delivery SET sub_id = type::record({}), event = 'ping', \
         payload = '{{\"event\":\"ping\",\"test\":true}}', status = 'pending', \
         attempts = 0, next_attempt_at = time::now(), created_at = time::now()",
        sq(&id)
    ))
    .await
    .map_err(ServerFnError::new)?;
    Ok(())
}

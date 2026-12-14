use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

// Web push абонаменти (ROADMAP Фаза 3) — връщане на клиенти.

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PushSubscriptionInput {
    pub endpoint: String,
    pub p256dh: String,
    pub auth: String,
}

/// Публичен VAPID ключ — да се подаде на `pushManager.subscribe` като
/// `applicationServerKey`. Не е секрет.
#[server]
pub async fn push_public_key() -> Result<String, ServerFnError> {
    Ok(crate::server::push::vapid_public_key().await)
}

#[server]
pub async fn push_subscribe(
    token: String,
    sub: PushSubscriptionInput,
) -> Result<(), ServerFnError> {
    let user = crate::server::guard::require_user(&token).await?;
    let uid = user.id.ok_or_else(|| ServerFnError::new("err.user_not_found"))?;
    if sub.endpoint.is_empty() || sub.p256dh.is_empty() || sub.auth.is_empty() {
        return Err(ServerFnError::new("push.invalid_subscription"));
    }
    crate::server::push::subscribe(&uid, &sub.endpoint, &sub.p256dh, &sub.auth)
        .await
        .map_err(ServerFnError::new)
}

#[server]
pub async fn push_unsubscribe(token: String, endpoint: String) -> Result<(), ServerFnError> {
    let user = crate::server::guard::require_user(&token).await?;
    let uid = user.id.ok_or_else(|| ServerFnError::new("err.user_not_found"))?;
    crate::server::push::unsubscribe(&uid, &endpoint)
        .await
        .map_err(ServerFnError::new)
}

/// Изпраща тестово известие до абонаментите на текущия потребител.
#[server]
pub async fn push_send_test(
    token: String,
    title: String,
    body: String,
    url: String,
) -> Result<(usize, usize), ServerFnError> {
    let user = crate::server::guard::require_user(&token).await?;
    let uid = user.id.ok_or_else(|| ServerFnError::new("err.user_not_found"))?;
    Ok(crate::server::push::send_to_user(&uid, &title, &body, &url).await)
}

/// Известие до всички абонаменти — само за администратори.
#[server]
pub async fn push_broadcast(
    token: String,
    title: String,
    body: String,
    url: String,
) -> Result<(usize, usize), ServerFnError> {
    crate::server::guard::require_admin(&token).await?;
    Ok(crate::server::push::broadcast(&title, &body, &url).await)
}

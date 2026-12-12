#![cfg(feature = "server")]

use crate::db::query;
use crate::db_helpers::sq;
use crate::models::{ROLE_ADMIN, User};
use dioxus::prelude::*;

/// Зарежда потребителя по идентификатор.
pub async fn load_user(user_id: &str) -> Result<User, ServerFnError> {
    let rows = query(&format!(
        "SELECT * FROM ONLY type::thing({})",
        sq(user_id)
    ))
    .await
    .map_err(ServerFnError::new)?;
    rows.first()
        .cloned()
        .and_then(|v| serde_json::from_value(v).ok())
        .ok_or_else(|| ServerFnError::new("err.user_not_found"))
}

/// Изисква валидна сеция и активен потребител.
pub async fn require_user(token: &str) -> Result<User, ServerFnError> {
    let user_id = crate::server::session::require_session(token).await?;
    let user = load_user(&user_id).await?;
    if !user.is_active {
        return Err(ServerFnError::new("err.account_disabled"));
    }
    Ok(user)
}

/// Изисква администраторска роля.
pub async fn require_admin(token: &str) -> Result<User, ServerFnError> {
    let user = require_user(token).await?;
    if user.role != ROLE_ADMIN {
        return Err(ServerFnError::new("err.forbidden"));
    }
    Ok(user)
}

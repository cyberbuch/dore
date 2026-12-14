#![cfg(feature = "server")]

use crate::db::query;
use crate::db_helpers::sq;
use crate::models::{ROLE_ADMIN, User};
use dioxus::prelude::*;

/// Зарежда потребителя по идентификатор.
pub async fn load_user(user_id: &str) -> Result<User, ServerFnError> {
    let rows = query(&format!(
        "SELECT * FROM ONLY type::record({})",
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

/// Изисква достъп до админ раздел (admin/editor/stock — виж models::has_perm).
pub async fn require_perm(token: &str, perm: &str) -> Result<User, ServerFnError> {
    let user = require_user(token).await?;
    if !crate::models::has_perm(&user.role, perm) {
        return Err(ServerFnError::new("err.forbidden"));
    }
    Ok(user)
}

/// Записва действието на администратор в audit log-а (таблица admin_action).
/// Неуспехът е само предупреждение — логът не бива да чупи действието.
pub async fn log_admin_action(token: &str, action: &str, target: &str, details: &str) {
    let (user_id, user_email) = match require_user(token).await {
        Ok(u) => (
            u.id.clone().unwrap_or_default(),
            u.email.clone(),
        ),
        Err(e) => {
            tracing::warn!("audit: cannot load actor: {}", e);
            return;
        }
    };
    let stmt = format!(
        "CREATE admin_action SET user_id = type::record({}), user_email = {}, action = {}, \
         target = {}, details = {}, created_at = time::now()",
        crate::db_helpers::sq(&user_id),
        crate::db_helpers::sq(&user_email),
        crate::db_helpers::sq(action),
        crate::db_helpers::sq(target),
        crate::db_helpers::sq(details),
    );
    if let Err(e) = crate::db::query(&stmt).await {
        tracing::warn!("audit: insert failed: {}", e);
    }
}

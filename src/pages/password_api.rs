use dioxus::prelude::*;

// Възстановяване на парола по имейл: заявка (линк с токен) и смяна.

#[cfg(feature = "server")]
pub async fn password_reset_enabled() -> bool {
    use crate::db::query;

    let rows = query("SELECT `value` FROM setting WHERE `key` = 'password_reset_enabled'")
        .await
        .unwrap_or_default();
    rows.first()
        .and_then(|v| v.get("value"))
        .and_then(|x| x.as_str())
        .map(|s| s.trim() != "false")
        .unwrap_or(true)
}

#[cfg(feature = "server")]
fn public_base_url() -> String {
    std::env::var("PUBLIC_BASE_URL")
        .unwrap_or_else(|_| "http://127.0.0.1:8091".to_string())
        .trim_end_matches('/')
        .to_string()
}

/// Заявка за възстановяване: праща имейл с еднократен линк (валиден 1 час).
/// Винаги връща Ok, ако имейлът не съществува — не разкриваме регистрации.
#[server]
pub async fn request_password_reset(email: String) -> Result<(), ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    if !password_reset_enabled().await {
        return Err(ServerFnError::new("err.password_reset_disabled"));
    }
    let email = email.trim().to_lowercase();
    if email.is_empty() || !email.contains('@') {
        return Err(ServerFnError::new("err.email_invalid"));
    }

    let rows = query(&format!(
        "SELECT id, email FROM user WHERE string::lowercase(email) = {} \
         AND is_active = true AND password_hash IS NOT NONE LIMIT 1",
        sq(&email)
    ))
    .await
    .map_err(ServerFnError::new)?;
    let Some(user) = rows.first() else {
        return Ok(());
    };
    let uid = user
        .get("id")
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string();
    if uid.is_empty() {
        return Ok(());
    }

    // Защита от спам: ако има заявка от последните 2 минути, не пращаме нова.
    let recent = query(&format!(
        "SELECT id FROM password_reset WHERE user_id = type::record({}) \
         AND used = false AND created_at > time::now() - 2m LIMIT 1",
        sq(&uid)
    ))
    .await
    .map_err(ServerFnError::new)?;
    if !recent.is_empty() {
        return Ok(());
    }

    let token = crate::server::session::new_token();
    let created = query(&format!(
        "CREATE password_reset SET token = {}, user_id = type::record({}), \
         created_at = time::now(), expires_at = time::now() + 1h, used = false",
        sq(&token),
        sq(&uid)
    ))
    .await
    .map_err(ServerFnError::new)?;
    let reset_id = created
        .first()
        .and_then(|v| v.get("id"))
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string();

    let link = format!("{}/reset-password?token={}", public_base_url(), token);
    let subject = "DoShop: възстановяване на парола";
    let body = format!(
        "Здравейте,\n\nПолучихме заявка за възстановяване на паролата ви в DoShop.\n\
         Отворете връзката, за да зададете нова парола (валидна е 1 час):\n\n{}\n\n\
         Ако не сте заявили това, просто игнорирайте писмото — паролата ви остава същата.\n",
        link
    );
    if let Err(e) = crate::server::notifier::send_direct(&email, subject, &body).await {
        // Писмото не тръгна — махаме токена, за да може да се опита отново веднага.
        if !reset_id.is_empty() {
            let _ = query(&format!(
                "DELETE type::record({})",
                sq(&reset_id)
            ))
            .await;
        }
        return Err(ServerFnError::new(e));
    }
    Ok(())
}

/// Смяна на паролата по токен от имейла. След успеха всички сесии се
/// прекратяват (трябва нов вход) и останалите отворени токени се инвалидират.
#[server]
pub async fn reset_password(token: String, new_password: String) -> Result<(), ServerFnError> {
    use crate::db::{query, transaction_multi};
    use crate::db_helpers::sq;

    let token = token.trim();
    if token.is_empty() {
        return Err(ServerFnError::new("err.reset_token_invalid"));
    }
    if new_password.chars().count() < 6 {
        return Err(ServerFnError::new("err.password_short"));
    }

    let rows = query(&format!(
        "SELECT id, user_id FROM password_reset WHERE token = {} AND used = false \
         AND expires_at > time::now() LIMIT 1",
        sq(token)
    ))
    .await
    .map_err(ServerFnError::new)?;
    let Some(row) = rows.first() else {
        return Err(ServerFnError::new("err.reset_token_invalid"));
    };
    let rid = row.get("id").and_then(|x| x.as_str()).unwrap_or("").to_string();
    let uid = row.get("user_id").and_then(|x| x.as_str()).unwrap_or("").to_string();
    if rid.is_empty() || uid.is_empty() {
        return Err(ServerFnError::new("err.reset_token_invalid"));
    }

    let urows = query(&format!(
        "SELECT is_active FROM ONLY type::record({})",
        sq(&uid)
    ))
    .await
    .map_err(ServerFnError::new)?;
    let active = urows
        .first()
        .and_then(|v| v.get("is_active"))
        .and_then(|x| x.as_bool())
        .unwrap_or(false);
    if !active {
        return Err(ServerFnError::new("err.account_disabled"));
    }

    let hash = bcrypt::hash(&new_password, 12).map_err(|_| ServerFnError::new("err.generic"))?;
    transaction_multi(vec![
        format!(
            "UPDATE user SET password_hash = {}, must_change_password = false WHERE id = type::record({})",
            sq(&hash),
            sq(&uid)
        ),
        format!(
            "UPDATE session SET revoked = true WHERE user_id = type::record({}) AND revoked = false",
            sq(&uid)
        ),
        format!(
            "UPDATE password_reset SET used = true, used_at = time::now() WHERE id = type::record({})",
            sq(&rid)
        ),
        format!(
            "UPDATE password_reset SET used = true WHERE user_id = type::record({}) AND id != type::record({}) AND used = false",
            sq(&uid),
            sq(&rid)
        ),
    ])
    .await
    .map_err(ServerFnError::new)?;
    Ok(())
}

/// Дали „Забравена парола“ е включена (за админ картата в Настройки).
#[server]
pub async fn get_password_reset_enabled(token: String) -> Result<bool, ServerFnError> {
    crate::server::guard::require_admin(&token).await?;
    Ok(password_reset_enabled().await)
}

#[server]
pub async fn set_password_reset_enabled(
    token: String,
    enabled: bool,
) -> Result<(), ServerFnError> {
    use crate::db::query;

    crate::server::guard::require_admin(&token).await?;
    let sql = crate::pages::invoice_api::upsert_setting(
        "password_reset_enabled",
        if enabled { "true" } else { "false" },
    );
    query(&sql).await.map_err(ServerFnError::new)?;
    crate::server::guard::log_admin_action(
        &token,
        "settings.password_reset",
        if enabled { "true" } else { "false" },
        "",
    )
    .await;
    Ok(())
}

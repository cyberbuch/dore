use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

// 2FA (TOTP) за акаунтите в админката (ROADMAP Фаза 3).

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct TotpSetup {
    pub secret: String,
    pub uri: String,
    /// QR към provisioning URI-то (SVG) — за сканиране от телефон.
    pub qr: Option<String>,
}

#[server]
pub async fn totp_status(token: String) -> Result<bool, ServerFnError> {
    let user = crate::server::guard::require_admin(&token).await?;
    Ok(user.totp_enabled)
}

/// Стъпка 1: нов секрет (още не е включен — чака потвърждение с код).
#[server]
pub async fn totp_start(token: String) -> Result<TotpSetup, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let user = crate::server::guard::require_admin(&token).await?;
    let uid = user.id.ok_or_else(|| ServerFnError::new("err.user_not_found"))?;
    let secret = crate::server::totp::generate_secret();
    query(&format!(
        "UPDATE user SET totp_secret = {}, totp_enabled = false WHERE id = type::record({})",
        sq(&secret),
        sq(&uid)
    ))
    .await
    .map_err(ServerFnError::new)?;
    let uri = crate::server::totp::provisioning_uri(&user.email, &secret);
    let qr = qrcode::QrCode::new(uri.as_bytes())
        .ok()
        .map(|code| {
            code.render::<qrcode::render::svg::Color>()
                .min_dimensions(220, 220)
                .build()
        });
    Ok(TotpSetup {
        secret: secret.clone(),
        uri,
        qr,
    })
}

/// Стъпка 2: потвърждение с код от приложението.
#[server]
pub async fn totp_confirm(token: String, code: String) -> Result<bool, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let user = crate::server::guard::require_admin(&token).await?;
    let uid = user.id.ok_or_else(|| ServerFnError::new("err.user_not_found"))?;
    let secret = user
        .totp_secret
        .as_deref()
        .ok_or_else(|| ServerFnError::new("err.2fa_no_setup"))?;
    if !crate::server::totp::verify(secret, &code) {
        return Ok(false);
    }
    query(&format!(
        "UPDATE user SET totp_enabled = true WHERE id = type::record({})",
        sq(&uid)
    ))
    .await
    .map_err(ServerFnError::new)?;
    crate::server::guard::log_admin_action(&token, "2fa.enable", "", "").await;
    Ok(true)
}

/// Изключване — изисква парола и код.
#[server]
pub async fn totp_disable(
    token: String,
    password: String,
    code: String,
) -> Result<bool, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let user = crate::server::guard::require_admin(&token).await?;
    let uid = user.id.ok_or_else(|| ServerFnError::new("err.user_not_found"))?;
    let hash = user
        .password_hash
        .as_deref()
        .ok_or_else(|| ServerFnError::new("err.invalid_credentials"))?;
    if !bcrypt::verify(&password, hash).map_err(|_| ServerFnError::new("err.invalid_credentials"))? {
        return Err(ServerFnError::new("err.invalid_credentials"));
    }
    let secret = user
        .totp_secret
        .as_deref()
        .ok_or_else(|| ServerFnError::new("err.2fa_no_setup"))?;
    if !crate::server::totp::verify(secret, &code) {
        return Ok(false);
    }
    query(&format!(
        "UPDATE user SET totp_enabled = false, totp_secret = NONE WHERE id = type::record({})",
        sq(&uid)
    ))
    .await
    .map_err(ServerFnError::new)?;
    crate::server::guard::log_admin_action(&token, "2fa.disable", "", "").await;
    Ok(true)
}

#![cfg(feature = "server")]

use crate::db::query;
use crate::db_helpers::sq;
use dioxus::prelude::*;

pub const SESSION_TTL_DAYS: i64 = 30;

pub(crate) fn new_token() -> String {
    let mut buf = [0u8; 32];
    use std::io::Read;
    if std::fs::File::open("/dev/urandom")
        .and_then(|mut f| f.read_exact(&mut buf))
        .is_err()
    {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let pid = std::process::id();
        let mut x = nanos ^ ((pid as u128) << 64) ^ 0x9e3779b97f4a7c15;
        for b in buf.iter_mut() {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            *b = (x & 0xff) as u8;
        }
    }
    let mut s = String::with_capacity(64);
    for b in buf {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

/// Създава нова сесия за потребителя и връща токена ѝ.
pub async fn issue(user_id: &str) -> Result<String, ServerFnError> {
    let token = new_token();
    query(&format!(
        "CREATE session SET token = {}, user_id = type::record({}), expires_at = time::now() + {}d, revoked = false",
        sq(&token),
        sq(user_id),
        SESSION_TTL_DAYS
    ))
    .await
    .map_err(ServerFnError::new)?;
    Ok(token)
}

/// Отменя токен на сесия (изход).
pub async fn revoke(token: &str) -> Result<(), ServerFnError> {
    if token.is_empty() {
        return Ok(());
    }
    query(&format!(
        "UPDATE session SET revoked = true WHERE token = {}",
        sq(token)
    ))
    .await
    .map_err(ServerFnError::new)?;
    Ok(())
}

/// Свързва токена с идентификатора на потребителя.
/// Връща грешка при липсващ/невалиден/изтекъл/отменен токен или деактивиран акаунт.
pub async fn require_session(token: &str) -> Result<String, ServerFnError> {
    if token.is_empty() {
        return Err(ServerFnError::new("err.not_authenticated"));
    }
    let rows = query(&format!(
        "SELECT user_id FROM session WHERE token = {} AND revoked = false AND expires_at > time::now() LIMIT 1",
        sq(token)
    ))
    .await
    .map_err(ServerFnError::new)?;

    let user_id = rows
        .first()
        .and_then(|v| v.get("user_id"))
        .and_then(|u| {
            u.as_str()
                .map(|s| s.to_string())
                .or_else(|| u.get("id").and_then(|i| i.as_str()).map(|s| s.to_string()))
        })
        .ok_or_else(|| ServerFnError::new("err.session_invalid"))?;

    let urows = query(&format!(
        "SELECT is_active FROM ONLY type::record({})",
        sq(&user_id)
    ))
    .await
    .map_err(ServerFnError::new)?;
    let active = urows
        .first()
        .and_then(|v| v.get("is_active"))
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    if !active {
        return Err(ServerFnError::new("err.account_disabled"));
    }

    let _ = query(&format!(
        "UPDATE session SET expires_at = time::now() + {}d WHERE token = {}",
        SESSION_TTL_DAYS,
        sq(token)
    ))
    .await;

    Ok(user_id)
}

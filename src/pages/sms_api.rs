use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

// SMS плъгин (ROADMAP 2.4): известия при статус на доставка през
// универсален SMS шлюз (HTTP POST JSON). Настройките са в админ панела.

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct SmsSettings {
    pub enabled: bool,
    /// URL на SMS шлюза — приема POST JSON {from, to, text}.
    pub url: String,
    /// API ключ (Bearer), ако шлюзът изисква такъв.
    pub api_key: String,
    /// Подател (sender ID).
    pub sender: String,
}

/// Настройките идват от базата (Админ → Настройки), не от env.
#[cfg(feature = "server")]
pub async fn load_sms_settings() -> Result<SmsSettings, String> {
    use crate::db::query;

    let rows = query("SELECT key, value FROM setting")
        .await
        .map_err(|e| e.to_string())?;
    let mut s = SmsSettings::default();
    for v in rows.iter() {
        let key = v.get("key").and_then(|x| x.as_str()).unwrap_or("");
        let val = v.get("value").and_then(|x| x.as_str()).unwrap_or("");
        match key {
            "plugin_sms_enabled" => s.enabled = val == "true",
            "sms_url" => s.url = val.to_string(),
            "sms_key" => s.api_key = val.to_string(),
            "sms_sender" => s.sender = val.to_string(),
            _ => {}
        }
    }
    Ok(s)
}

/// Изпраща SMS през настроения шлюз: POST JSON {from, to, text}.
#[cfg(feature = "server")]
pub async fn send_sms(to: &str, text: &str) -> Result<(), String> {
    let s = load_sms_settings().await?;
    if !s.enabled || s.url.trim().is_empty() {
        return Err("err.sms_not_configured".to_string());
    }
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| e.to_string())?;
    let mut req = client
        .post(s.url.trim())
        .json(&serde_json::json!({ "from": s.sender, "to": to, "text": text }));
    if !s.api_key.trim().is_empty() {
        req = req.header("Authorization", format!("Bearer {}", s.api_key.trim()));
    }
    let resp = req.send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("sms gateway: HTTP {}", resp.status().as_u16()));
    }
    Ok(())
}

#[server]
pub async fn get_sms_settings(token: String) -> Result<SmsSettings, ServerFnError> {
    crate::server::guard::require_admin(&token).await?;
    load_sms_settings().await.map_err(ServerFnError::new)
}

#[server]
pub async fn save_sms_settings(token: String, s: SmsSettings) -> Result<(), ServerFnError> {
    use crate::db::transaction;
    use crate::pages::invoice_api::upsert_setting;

    crate::server::guard::require_admin(&token).await?;
    let statements = vec![
        upsert_setting("plugin_sms_enabled", &s.enabled.to_string()),
        upsert_setting("sms_url", s.url.trim()),
        upsert_setting("sms_key", s.api_key.trim()),
        upsert_setting("sms_sender", s.sender.trim()),
    ];
    transaction(statements).await.map_err(ServerFnError::new)?;
    crate::server::guard::log_admin_action(&token, "settings.sms", "", "").await;
    Ok(())
}

/// Тестов SMS къс посочен номер — през същия шлюз.
#[server]
pub async fn sms_test(token: String, to: String) -> Result<(), ServerFnError> {
    crate::server::guard::require_admin(&token).await?;
    let to = to.trim().to_string();
    if to.is_empty() {
        return Err(ServerFnError::new("err.validation"));
    }
    send_sms(&to, "DoShop: тестово SMS съобщение.")
        .await
        .map_err(|e| {
            tracing::warn!("sms test failed: {}", e);
            ServerFnError::new("err.sms_test_failed")
        })
}

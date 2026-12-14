#![cfg(feature = "server")]

//! Web push известия (ROADMAP Фаза 3) — връщане на клиенти.
//! VAPID ключовете се генерират при първата нужда и се пазят в настройките;
//! абонаментите — в `push_subscription`. Протоколът е Web Push (aes128gcm),
//! така че не ни трябва FCM проект — браузърът дава endpoint на своя push
//! сървър, а ние го удостоверяваме с VAPID.

use base64::Engine;
use p256::elliptic_curve::sec1::ToEncodedPoint;
use sad_web_push::{
    ContentEncoding, HyperWebPushClient, SubscriptionInfo, VapidSignatureBuilder, WebPushClient,
    WebPushMessageBuilder,
};

const PUB_SETTING: &str = "push_vapid_public";
const PRIV_SETTING: &str = "push_vapid_private";

const SEND_FAILED: &str = "push.send_failed";

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PushSubscription {
    pub endpoint: String,
    #[serde(default)]
    pub p256dh: String,
    #[serde(default)]
    pub auth: String,
    #[serde(default)]
    pub user_id: Option<String>,
}

async fn setting(key: &str) -> Option<String> {
    let sql = format!(
        "SELECT `value` FROM setting WHERE `key` = {}",
        crate::db_helpers::sq(key)
    );
    crate::db::query(&sql)
        .await
        .ok()?
        .first()
        .and_then(|v| v.get("value"))
        .and_then(|x| x.as_str())
        .map(|s| s.to_string())
}

async fn save_setting(key: &str, value: &str) {
    let sql = crate::pages::invoice_api::upsert_setting(key, value);
    if let Err(e) = crate::db::query(&sql).await {
        tracing::warn!("push: не можах да запиша настройката {}: {}", key, e);
    }
}

fn pem_encode(label: &str, der: &[u8]) -> String {
    let b64 = base64::engine::general_purpose::STANDARD.encode(der);
    let mut out = format!("-----BEGIN {}-----\n", label);
    for chunk in b64.as_bytes().chunks(64) {
        out.push_str(std::str::from_utf8(chunk).unwrap_or_default());
        out.push('\n');
    }
    out.push_str(&format!("-----END {}-----\n", label));
    out
}

/// Нова P-256 двойка за VAPID: (публичен ключ base64url, частен ключ PEM).
fn generate_vapid() -> (String, String) {
    use p256::elliptic_curve::sec1::ToSec1Point;
    use p256::pkcs8::EncodePrivateKey;
    use rand_core::{OsRng, TryRngCore};

    let secret = loop {
        let mut bytes = [0u8; 32];
        OsRng
            .try_fill_bytes(&mut bytes)
            .expect("генераторът на случайни числа е недостъпен");
        if let Ok(secret) = p256::SecretKey::from_slice(&bytes) {
            break secret;
        }
    };
    let point = secret.public_key().to_encoded_point(false);
    let public = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(point.as_bytes());
    let pkcs8 = secret
        .to_pkcs8_der()
        .expect("VAPID частен ключ трябва да е PKCS#8");
    (public, pem_encode("PRIVATE KEY", pkcs8.as_bytes()))
}

/// Публичният VAPID ключ за браузъра (`applicationServerKey`).
pub async fn vapid_public_key() -> String {
    if let Some(key) = setting(PUB_SETTING).await {
        if !key.trim().is_empty() {
            return key;
        }
    }
    let (public, private) = generate_once().await;
    public
}

/// Генерира двойката само веднъж — дори да се извика паралелно от няколко
/// заявки (две различни ключове биха развалили абонаментите).
async fn generate_once() -> (String, String) {
    static LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    let _guard = LOCK.lock().await;
    if let Some(key) = setting(PUB_SETTING).await {
        if !key.trim().is_empty() {
            let private = setting(PRIV_SETTING).await.unwrap_or_default();
            return (key, private);
        }
    }
    let (public, private) = generate_vapid();
    save_setting(PUB_SETTING, &public).await;
    save_setting(PRIV_SETTING, &private).await;
    (public, private)
}

async fn private_key_pem() -> Result<String, String> {
    if let Some(key) = setting(PRIV_SETTING).await {
        if !key.trim().is_empty() {
            return Ok(key);
        }
    }
    let (_, private) = generate_once().await;
    Ok(private)
}

/// Изпраща едно известие до един абонамент.
pub async fn send_push(
    endpoint: &str,
    p256dh: &str,
    auth: &str,
    title: &str,
    body: &str,
    url: &str,
) -> Result<(), String> {
    let priv_pem = private_key_pem().await?;
    let sub = SubscriptionInfo::new(
        endpoint.to_string(),
        p256dh.to_string(),
        auth.to_string(),
    );
    let payload = serde_json::json!({
        "title": title,
        "body": body,
        "url": url,
    })
    .to_string();
    let signature = VapidSignatureBuilder::from_pem(priv_pem.as_bytes(), &sub)
        .map_err(|e| format!("{SEND_FAILED}: {e}"))?
        .build()
        .map_err(|e| format!("{SEND_FAILED}: {e}"))?;
    let mut builder = WebPushMessageBuilder::new(&sub);
    builder.set_payload(ContentEncoding::Aes128Gcm, payload.as_bytes());
    builder.set_vapid_signature(signature);
    let message = builder
        .build()
        .map_err(|e| format!("{SEND_FAILED}: {e}"))?;
    let client = HyperWebPushClient::new().map_err(|e| format!("{SEND_FAILED}: {e}"))?;
    client
        .send(message)
        .await
        .map_err(|e| format!("{SEND_FAILED}: {e}"))?;
    Ok(())
}

/// Регистрира (или обновява) абонамент за потребителя.
pub async fn subscribe(user_id: &str, endpoint: &str, p256dh: &str, auth: &str) -> Result<(), String> {
    let sql = format!(
        "UPSERT type::record('push_subscription', {}) SET endpoint = {}, p256dh = {}, auth = {}, user_id = type::record({}), created_at = time::now()",
        crate::db_helpers::sq(endpoint),
        crate::db_helpers::sq(endpoint),
        crate::db_helpers::sq(p256dh),
        crate::db_helpers::sq(auth),
        crate::db_helpers::sq(user_id),
    );
    crate::db::query(&sql)
        .await
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Премахва абонамент (при изключване или logout).
pub async fn unsubscribe(user_id: &str, endpoint: &str) -> Result<(), String> {
    let sql = format!(
        "DELETE FROM push_subscription WHERE endpoint = {} AND user_id = type::record({})",
        crate::db_helpers::sq(endpoint),
        crate::db_helpers::sq(user_id),
    );
    crate::db::query(&sql)
        .await
        .map(|_| ())
        .map_err(|e| e.to_string())
}

pub async fn subscriptions_for(user_id: &str) -> Vec<PushSubscription> {
    let sql = format!(
        "SELECT endpoint, p256dh, auth, user_id FROM push_subscription WHERE user_id = type::record({})",
        crate::db_helpers::sq(user_id)
    );
    crate::db::fetch_all(&sql).await.unwrap_or_default()
}

pub async fn all_subscriptions() -> Vec<PushSubscription> {
    crate::db::fetch_all("SELECT endpoint, p256dh, auth, user_id FROM push_subscription")
        .await
        .unwrap_or_default()
}

async fn deliver(subs: &[PushSubscription], title: &str, body: &str, url: &str) -> (usize, usize) {
    let mut ok = 0;
    let mut failed = 0;
    for sub in subs {
        match send_push(&sub.endpoint, &sub.p256dh, &sub.auth, title, body, url).await {
            Ok(()) => ok += 1,
            Err(e) => {
                failed += 1;
                tracing::warn!("push: не изпратено до {}: {}", sub.endpoint, e);
            }
        }
    }
    (ok, failed)
}

/// Известие до абонаментите на един потребител.
pub async fn send_to_user(user_id: &str, title: &str, body: &str, url: &str) -> (usize, usize) {
    let subs = subscriptions_for(user_id).await;
    deliver(&subs, title, body, url).await
}

/// Известие до всички абонаменти (админска функция).
pub async fn broadcast(title: &str, body: &str, url: &str) -> (usize, usize) {
    let subs = all_subscriptions().await;
    deliver(&subs, title, body, url).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vapid_keys_are_p256_and_base64url() {
        let (public, private) = generate_vapid();
        // 65 байта некомпресирана точка → 87 символа base64url без паддинг.
        assert_eq!(public.len(), 87, "публичният ключ трябва да е 65 байта");
        assert!(public.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'));
        assert!(private.starts_with("-----BEGIN PRIVATE KEY-----"));
        assert!(private.contains("-----END PRIVATE KEY-----"));
    }

    #[test]
    fn pem_wraps_at_64_chars() {
        let pem = pem_encode("PRIVATE KEY", &[0u8; 100]);
        let body: Vec<&str> = pem
            .lines()
            .filter(|l| !l.starts_with("-----"))
            .collect();
        assert!(body.iter().all(|l| l.len() <= 64));
        assert_eq!(body.concat().len(), 136); // base64 на 100 байта
    }
}

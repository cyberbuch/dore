#![cfg(feature = "server")]

//! Известия по събития на поръчки: outbox опашка + worker с retry.
//! Email каналът е Alibaba Direct Mail SMTP за региона Германия
//! (Франкфурт, smtpdm-eu-central-1.aliyuncs.com, порт 465 SSL); без
//! конфигурация — само лог канал. Настройките се въвеждат в админ
//! панела → Настройки и се пазят в таблица `setting`.

use crate::db::query;
use crate::db_helpers::sq;
use crate::error::{AppError, Result};
use crate::models::{NotificationEvent, CHANNEL_EMAIL, CHANNEL_LOG, CHANNEL_SMS};
use serde_json::Value;

pub struct SmtpConfig {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub password: String,
    pub from: String,
}

impl Default for SmtpConfig {
    fn default() -> Self {
        Self {
            host: "smtpdm-eu-central-1.aliyuncs.com".to_string(),
            port: 465,
            user: String::new(),
            password: String::new(),
            from: "no-reply@doshop.local".to_string(),
        }
    }
}

impl SmtpConfig {
    pub fn configured(&self) -> bool {
        !self.user.is_empty() && !self.password.is_empty()
    }
}

/// Настройките на SMTP идват от базата (Админ → Настройки), не от env.
pub async fn load_smtp_config() -> std::result::Result<SmtpConfig, String> {
    let s = crate::pages::admin_api::load_smtp_settings().await?;
    let default = SmtpConfig::default();
    Ok(SmtpConfig {
        host: if s.host.trim().is_empty() {
            default.host
        } else {
            s.host.trim().to_string()
        },
        port: s.port.trim().parse().unwrap_or(default.port),
        user: s.user.trim().to_string(),
        password: s.password.trim().to_string(),
        from: if s.from.trim().is_empty() {
            default.from
        } else {
            s.from.trim().to_string()
        },
    })
}

fn event_from(v: &Value) -> Option<NotificationEvent> {
    Some(NotificationEvent {
        id: v.get("id")?.as_str()?.to_string(),
        event_type: v.get("event_type").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        user_id: v.get("user_id").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        user_email: v
            .get("user_email")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string(),
        channel: v.get("channel").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        status: v.get("status").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        attempts: v.get("attempts").and_then(|x| x.as_i64()).unwrap_or(0),
        next_attempt: v
            .get("next_attempt")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string(),
        payload: v.get("payload").and_then(|x| x.as_str()).unwrap_or("{}").to_string(),
        created_at: v
            .get("created_at")
            .and_then(|x| x.as_str())
            .map(|s| s.to_string()),
    })
}

/// Проверява предпочитанието на потребителя. По подразбиране каналът е
/// включен, освен ако изрично е изключен.
async fn channel_enabled(user_id: &str, event_type: &str, channel: &str) -> Result<bool> {
    let rows = query(&format!(
        "SELECT enabled FROM preference WHERE user_id = type::record({}) \
         AND event_type = {} AND channel = {} LIMIT 1",
        sq(user_id),
        sq(event_type),
        sq(channel)
    ))
    .await?;
    Ok(match rows.first() {
        Some(v) => v.get("enabled").and_then(|x| x.as_bool()).unwrap_or(true),
        None => true,
    })
}

/// Поставя събитие в опашката — по един ред за всеки канал според
/// предпочитанията на получателя.
pub async fn push_event(
    user_id: &str,
    user_email: &str,
    event_type: &str,
    payload: Value,
) -> Result<()> {
    let payload_json = payload.to_string();
    let email_on = channel_enabled(user_id, event_type, CHANNEL_EMAIL).await?;
    let log_on = channel_enabled(user_id, event_type, CHANNEL_LOG).await?;
    let sms_on = channel_enabled(user_id, event_type, CHANNEL_SMS).await?;

    let mut channels: Vec<&str> = Vec::new();
    if log_on {
        channels.push(CHANNEL_LOG);
    }
    if email_on {
        let smtp_ready = load_smtp_config()
            .await
            .map(|c| c.configured())
            .unwrap_or(false);
        if smtp_ready {
            channels.push(CHANNEL_EMAIL);
        } else if !log_on {
            // Без SMTP падаме към лога, но само ако той не е вече включен —
            // иначе бихме записали дублиран ред.
            channels.push(CHANNEL_LOG);
        }
    }
    if sms_on {
        let sms_ready = crate::pages::sms_api::load_sms_settings()
            .await
            .map(|s| s.enabled && !s.url.trim().is_empty())
            .unwrap_or(false);
        if sms_ready {
            channels.push(CHANNEL_SMS);
        }
    }

    for channel in channels {
        query(&format!(
            "CREATE notification_event SET event_type = {}, user_id = type::record({}), \
             user_email = {}, channel = {}, status = 'pending', attempts = 0, \
             next_attempt = time::now(), payload = {}",
            sq(event_type),
            sq(user_id),
            sq(user_email),
            sq(channel),
            sq(&payload_json)
        ))
        .await?;
    }
    Ok(())
}

/// Удобен вход за събития по поръчки: намира имейла на потребителя и
/// поставя събитието в опашката. Неуспехът е само предупреждение —
/// известията не трябва да чупят бизнес потока.
pub async fn push_order_event(user_id: &str, event_type: &str, payload: Value) {
    let email = match crate::server::guard::load_user(user_id).await {
        Ok(u) => u.email,
        Err(e) => {
            tracing::warn!("notify: cannot load user {}: {}", user_id, e);
            return;
        }
    };
    if let Err(e) = push_event(user_id, &email, event_type, payload).await {
        tracing::warn!("notify: push_event failed: {}", e);
    }
}

/// Изгражда тема и текст на писмо за събитие (чисти данни — тестваемо).
pub fn build_email(event_type: &str, payload: &Value) -> (String, String) {
    let code = payload.get("code").and_then(|x| x.as_str()).unwrap_or("");
    let total = payload.get("total").and_then(|x| x.as_str()).unwrap_or("");
    let subject = match event_type {
        crate::models::EVENT_ORDER_CREATED => format!("DoShop: поръчка {} е приета", code),
        crate::models::EVENT_ORDER_PAID => format!("DoShop: поръчка {} е платена", code),
        crate::models::EVENT_ORDER_CANCELLED => format!("DoShop: поръчка {} е анулирана", code),
        crate::models::EVENT_CART_REMINDER => "DoShop: изоставихте нещо в количката си".to_string(),
        crate::models::EVENT_NEWSLETTER => payload
            .get("subject")
            .and_then(|x| x.as_str())
            .filter(|s| !s.trim().is_empty())
            .map(|s| s.to_string())
            .unwrap_or_else(|| "DoShop: новини от магазина".to_string()),
        crate::models::EVENT_BIRTHDAY => "DoShop: честит рожден ден!".to_string(),
        other => format!("DoShop: {}", other),
    };
    let body = match event_type {
        crate::models::EVENT_ORDER_CREATED => format!(
            "Здравейте,\n\nПоръчка {} е приета на стойност {}.\n\nБлагодарим, че пазарувате от DoShop!\n",
            code, total
        ),
        crate::models::EVENT_ORDER_PAID => format!(
            "Здравейте,\n\nПлащането за поръчка {} е получено ({}).\n\nБлагодарим!\n",
            code, total
        ),
        crate::models::EVENT_ORDER_CANCELLED => format!(
            "Здравейте,\n\nПоръчка {} е анулирана.\n\nАко имате въпроси, свържете се с нас.\n",
            code
        ),
        crate::models::EVENT_CART_REMINDER => format!(
            "Здравейте,\n\nКоличката ви все още чака — имате {} артикула в нея.\n\n\
             Върнете се, за да довършите поръчката си: {}\n",
            payload.get("items").and_then(|x| x.as_i64()).unwrap_or(0),
            payload.get("url").and_then(|x| x.as_str()).unwrap_or("")
        ),
        crate::models::EVENT_NEWSLETTER => payload
            .get("body")
            .and_then(|x| x.as_str())
            .filter(|s| !s.trim().is_empty())
            .map(|s| s.to_string())
            .unwrap_or_else(|| "Новини от DoShop.\n".to_string()),
        crate::models::EVENT_BIRTHDAY => format!(
            "Здравейте {},\n\nЧестит рожден ден! Бъдете здрави и усмихнати.\n\n\
             Благодарим, че сте с нас — екипът на DoShop.\n",
            payload.get("name").and_then(|x| x.as_str()).unwrap_or("")
        ),
        other => format!("Събитие: {}\n", other),
    };
    (subject, body)
}

/// Кратък SMS текст за събитие — до ~160 знака.
pub fn build_sms(event_type: &str, payload: &Value) -> String {
    let code = payload.get("code").and_then(|x| x.as_str()).unwrap_or("");
    match event_type {
        crate::models::EVENT_ORDER_CREATED => format!("DoShop: поръчка {} е приета.", code),
        crate::models::EVENT_ORDER_PAID => format!("DoShop: плащането за {} е получено.", code),
        crate::models::EVENT_ORDER_CANCELLED => format!("DoShop: поръчка {} е анулирана.", code),
        crate::models::EVENT_ORDER_SHIPPED => format!(
            "DoShop: поръчка {} е изпратена. Очаквайте доставка.",
            code
        ),
        crate::models::EVENT_CART_REMINDER => format!(
            "DoShop: количката ви чака — довършете поръчката: {}",
            payload.get("url").and_then(|x| x.as_str()).unwrap_or("")
        ),
        crate::models::EVENT_NEWSLETTER => payload
            .get("subject")
            .and_then(|x| x.as_str())
            .filter(|s| !s.trim().is_empty())
            .map(|s| s.to_string())
            .unwrap_or_else(|| "DoShop: новини от магазина".to_string()),
        crate::models::EVENT_BIRTHDAY => "DoShop: честит рожден ден!".to_string(),
        other => format!("DoShop: {}", other),
    }
}

/// Телефон за SMS: от payload-а (поръчката) или от адрес на потребителя.
async fn resolve_phone(user_id: &str, payload: &Value) -> String {
    if let Some(p) = payload
        .get("phone")
        .and_then(|x| x.as_str())
        .filter(|p| !p.trim().is_empty())
    {
        return p.trim().to_string();
    }
    query(&format!(
        "SELECT phone FROM address WHERE user_id = type::record({}) LIMIT 1",
        sq(user_id)
    ))
    .await
    .ok()
    .and_then(|rows| {
        rows.first()
            .and_then(|v| v.get("phone"))
            .and_then(|x| x.as_str())
            .map(|s| s.to_string())
    })
    .unwrap_or_default()
}

fn build_message(
    config: &SmtpConfig,
    to: &str,
    subject: &str,
    body: &str,
) -> Result<lettre::Message> {
    let from: lettre::message::Mailbox = config
        .from
        .parse()
        .map_err(|_| AppError::Validation("err.smtp_from_invalid".to_string()))?;
    let recipient: lettre::message::Mailbox = to
        .parse()
        .map_err(|_| AppError::Validation("err.email_invalid".to_string()))?;
    lettre::Message::builder()
        .from(from)
        .to(recipient)
        .subject(subject)
        .header(lettre::message::header::ContentType::TEXT_PLAIN)
        .body(body.to_string())
        .map_err(|_| AppError::Validation("err.smtp_from_invalid".to_string()))
}

/// Изпраща писмо чрез Alibaba Direct Mail SMTP (SMTPS/465 по подразбиране).
async fn send_email(config: &SmtpConfig, to: &str, subject: &str, body: &str) -> Result<()> {
    use lettre::transport::smtp::authentication::Credentials;
    use lettre::{AsyncSmtpTransport, AsyncTransport, Tokio1Executor};

    let message = build_message(config, to, subject, body)?;

    let credentials = Credentials::new(config.user.clone(), config.password.clone());
    let mailer: AsyncSmtpTransport<Tokio1Executor> =
        AsyncSmtpTransport::<Tokio1Executor>::relay(&config.host)
            .map_err(|e| AppError::Stripe(format!("smtp transport: {}", e)))?
            .port(config.port)
            .credentials(credentials)
            .build();

    mailer
        .send(message)
        .await
        .map_err(|e| AppError::Stripe(format!("smtp send: {}", e)))?;
    Ok(())
}

/// Тестово писмо от админ панела — използва запазените SMTP настройки.
pub async fn smtp_test(to: &str) -> std::result::Result<(), String> {
    let config = load_smtp_config().await?;
    if !config.configured() {
        return Err("err.smtp_not_configured".to_string());
    }
    if to.trim().is_empty() {
        return Err("err.email_invalid".to_string());
    }
    let subject = "DoShop: тестово писмо".to_string();
    let body = "Това е тестово писмо от DoShop.\n\nАко го получавате, SMTP настройките работят.\n"
        .to_string();
    send_email(&config, to.trim(), &subject, &body)
        .await
        .map_err(|e| {
            tracing::warn!("smtp test failed: {}", e);
            "err.smtp_test_failed".to_string()
        })
}

/// Изпраща произволно писмо директно през SMTP настройките (без опашката) —
/// напр. връзка за възстановяване на парола.
pub async fn send_direct(to: &str, subject: &str, body: &str) -> std::result::Result<(), String> {
    let config = load_smtp_config().await?;
    if !config.configured() {
        return Err("err.smtp_not_configured".to_string());
    }
    if to.trim().is_empty() {
        return Err("err.email_invalid".to_string());
    }
    send_email(&config, to.trim(), subject, body)
        .await
        .map_err(|e| {
            tracing::warn!("send_direct failed: {}", e);
            "err.smtp_test_failed".to_string()
        })
}

const MAX_ATTEMPTS: i64 = 5;

/// Обработва едно събитие от опашката.
async fn process_event(ev: &NotificationEvent) -> Result<bool> {
    let payload: Value =
        serde_json::from_str(&ev.payload).unwrap_or(Value::Object(Default::default()));
    let config = load_smtp_config().await.unwrap_or_default();

    let (subject, body) = build_email(&ev.event_type, &payload);
    let outcome: std::result::Result<(), String> = match ev.channel.as_str() {
        CHANNEL_EMAIL => {
            if !config.configured() {
                Err("err.smtp_not_configured".to_string())
            } else {
                send_email(&config, &ev.user_email, &subject, &body)
                    .await
                    .map_err(|e| e.to_string())
            }
        }
        CHANNEL_LOG => {
            tracing::info!("notify log {}: {} {}", ev.user_email, subject, body.replace('\n', " "));
            Ok(())
        }
        CHANNEL_SMS => {
            let phone = resolve_phone(&ev.user_id, &payload).await;
            if phone.is_empty() {
                Err("err.sms_no_phone".to_string())
            } else {
                let text = build_sms(&ev.event_type, &payload);
                crate::pages::sms_api::send_sms(&phone, &text).await
            }
        }
        other => Err(format!("неизвестен канал {}", other)),
    };

    match outcome {
        Ok(()) => {
            query(&format!(
                "UPDATE notification_event SET status = 'sent' WHERE id = type::record({})",
                sq(&ev.id)
            ))
            .await?;
            Ok(true)
        }
        Err(err) => {
            let attempts = ev.attempts + 1;
            if attempts >= MAX_ATTEMPTS {
                query(&format!(
                    "UPDATE notification_event SET status = 'dead', attempts = {} WHERE id = type::record({})",
                    attempts,
                    sq(&ev.id)
                ))
                .await?;
                query(&format!(
                    "CREATE dead_letter SET event_type = {}, user_email = {}, payload = {}, last_error = {}",
                    sq(&ev.event_type),
                    sq(&ev.user_email),
                    sq(&ev.payload),
                    sq(&err)
                ))
                .await?;
                tracing::warn!("notification {} dead: {}", ev.id, err);
            } else {
                query(&format!(
                    "UPDATE notification_event SET attempts = {}, next_attempt = time::now() + 5m WHERE id = type::record({})",
                    attempts,
                    sq(&ev.id)
                ))
                .await?;
                tracing::warn!("notification {} attempt {} failed: {}", ev.id, attempts, err);
            }
            Ok(false)
        }
    }
}

/// Обработва чакащите известия (извиква се от фоновия tick).
pub async fn process_pending_notifications(batch: i64) -> Result<usize> {
    let rows = query(&format!(
        "SELECT * FROM notification_event WHERE status = 'pending' AND next_attempt <= time::now() \
         ORDER BY created_at ASC LIMIT {}",
        batch
    ))
    .await?;

    let mut done = 0;
    for v in rows.iter() {
        if let Some(ev) = event_from(v) {
            if process_event(&ev).await.unwrap_or(false) {
                done += 1;
            }
        }
    }
    Ok(done)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{EVENT_ORDER_CANCELLED, EVENT_ORDER_CREATED, EVENT_ORDER_PAID};

    fn payload() -> Value {
        serde_json::json!({"code": "SO261212AB1CD", "total": "29.99 €"})
    }

    #[test]
    fn build_email_each_event() {
        for event in [EVENT_ORDER_CREATED, EVENT_ORDER_PAID, EVENT_ORDER_CANCELLED] {
            let (subject, body) = build_email(event, &payload());
            assert!(subject.contains("SO261212AB1CD"), "тема за {event}");
            assert!(!body.is_empty(), "тяло за {event}");
        }
    }

    #[test]
    fn build_email_unknown_event_is_safe() {
        let (subject, body) = build_email("weird_event", &payload());
        assert!(subject.contains("weird_event"));
        assert!(!body.is_empty());
    }

    #[test]
    fn build_sms_is_short_and_has_code() {
        use crate::models::EVENT_ORDER_SHIPPED;
        let text = build_sms(EVENT_ORDER_SHIPPED, &payload());
        assert!(text.contains("SO261212AB1CD"), "код в SMS");
        assert!(text.chars().count() <= 160, "SMS до 160 знака: {text}");

        let text = build_sms("weird_event", &payload());
        assert!(text.contains("weird_event"), "непознато събитие");
    }

    #[test]
    fn build_email_marketing_events() {
        use crate::models::{EVENT_BIRTHDAY, EVENT_CART_REMINDER, EVENT_NEWSLETTER};

        let cart = serde_json::json!({"items": 3, "url": "http://shop/cart"});
        let (subject, body) = build_email(EVENT_CART_REMINDER, &cart);
        assert!(subject.contains("количката"), "тема за количка");
        assert!(body.contains("3") && body.contains("http://shop/cart"), "тяло за количка");

        let news = serde_json::json!({"subject": "Ново в магазина", "body": "Ела да видиш."});
        let (subject, body) = build_email(EVENT_NEWSLETTER, &news);
        assert_eq!(subject, "Ново в магазина");
        assert_eq!(body, "Ела да видиш.");

        let bday = serde_json::json!({"name": "Иван"});
        let (subject, body) = build_email(EVENT_BIRTHDAY, &bday);
        assert!(subject.contains("рожден"), "тема за рожден ден");
        assert!(body.contains("Иван"), "обръщение по име");
    }

    #[test]
    fn email_message_encodes_utf8() {
        use base64::Engine;

        let cfg = SmtpConfig {
            from: "DoShop <no-reply@doshop.bg>".to_string(),
            ..Default::default()
        };
        let subject = "DoShop: възстановяване на парола";
        let body = "Здравейте,\n\nТова е тестово писмо — фактура № 2026000001.";
        let msg = build_message(&cfg, "user@example.com", subject, body).unwrap();
        let raw = msg.formatted();
        let text = String::from_utf8(raw).expect("MIME е ASCII/UTF-8");
        let (head, body_encoded) = text.split_once("\r\n\r\n").expect("headers/body");
        let lower = head.to_ascii_lowercase();

        assert!(
            lower.contains("content-type: text/plain; charset=utf-8"),
            "липсва charset=utf-8: {head}"
        );
        assert!(lower.contains("content-transfer-encoding: base64"));
        assert!(head.contains("Subject: DoShop: =?utf-8?"));

        let subject_raw = head
            .lines()
            .skip_while(|l| !l.starts_with("Subject:"))
            .skip(1)
            .take_while(|l| l.starts_with(' ') || l.starts_with('\t'))
            .fold(
                head.lines()
                    .find(|l| l.starts_with("Subject:"))
                    .unwrap()
                    .trim_start_matches("Subject:")
                    .trim()
                    .to_string(),
                |mut acc, l| {
                    acc.push(' ');
                    acc.push_str(l.trim());
                    acc
                },
            );
        let mut decoded_subject = String::new();
        for word in subject_raw.split_whitespace() {
            if let Some(rest) = word.strip_prefix("=?utf-8?b?") {
                let b64 = rest.trim_end_matches("?=");
                decoded_subject.push_str(
                    &String::from_utf8(base64::engine::general_purpose::STANDARD.decode(b64).unwrap())
                        .unwrap(),
                );
            }
        }
        assert_eq!(decoded_subject, "възстановяване на парола");

        let clean: String = body_encoded.split_whitespace().collect();
        let decoded_body = base64::engine::general_purpose::STANDARD
            .decode(clean)
            .expect("base64 тяло");
        let decoded_body = String::from_utf8(decoded_body).unwrap();
        assert_eq!(decoded_body.replace("\r\n", "\n"), body);
    }
}

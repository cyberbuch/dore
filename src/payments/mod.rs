#![cfg(feature = "server")]

//! Плъгини за плащане. Всеки доставчик е модул тук и може да се
//! активира/деактивира от админ панела; настройките се пазят в
//! таблица `setting` (ключове `plugin_<id>_*`).
//!
//! Доставчикът връща `PaymentSession`: или URL за пренасочване
//! (Stripe, Airwallex), или авто-изпращаща се форма (Paysera).

pub mod airwallex;
pub mod paysera;
pub mod stripe;

pub use crate::pages::admin_api::PaymentPluginInfo;
use crate::pages::admin_api::PaymentSession;

/// Регистърът на плъгините за плащане — нов доставчик се добавя с един
/// ред тук.
pub fn catalog_ids() -> Vec<&'static str> {
    vec!["stripe", "paysera", "airwallex"]
}

pub fn provider_name(id: &str) -> String {
    match id {
        "stripe" => "Stripe".to_string(),
        "paysera" => "Paysera".to_string(),
        "airwallex" => "Airwallex".to_string(),
        other => other.to_string(),
    }
}

pub async fn list() -> Result<Vec<PaymentPluginInfo>, String> {
    let mut out = Vec::new();
    for id in catalog_ids() {
        let enabled = crate::pages::admin_api::plugin_enabled(id).await?;
        out.push(PaymentPluginInfo {
            id: id.to_string(),
            name: provider_name(id),
            enabled,
        });
    }
    Ok(out)
}

/// Създава сесия за плащане при избрания доставчик.
pub async fn create_session(
    id: &str,
    order: &crate::models::Order,
) -> Result<PaymentSession, String> {
    match id {
        "stripe" => stripe::create_session(order).await,
        "paysera" => {
            let settings = crate::pages::admin_api::load_paysera_settings().await?;
            if !settings.enabled {
                return Err("err.payment_disabled".into());
            }
            paysera::create_session(&settings, order).await
        }
        "airwallex" => {
            let settings = crate::pages::admin_api::load_airwallex_settings().await?;
            if !settings.enabled {
                return Err("err.payment_disabled".into());
            }
            airwallex::create_session(&settings, order).await
        }
        other => Err(format!("err.payment_unknown|{}", other)),
    }
}

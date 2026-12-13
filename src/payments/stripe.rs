#![cfg(feature = "server")]

//! Stripe като платежен плъгин. Ключовете остават в средата
//! (STRIPE_SECRET_KEY/STRIPE_WEBHOOK_SECRET), а плъгинът се включва от
//! админ панела и използва съществуващата реализация на Checkout.

use crate::models::Order;

pub async fn create_session(order: &Order) -> Result<crate::pages::admin_api::PaymentSession, String> {
    let enabled = crate::pages::admin_api::plugin_enabled("stripe")
        .await
        .unwrap_or(false);
    if !enabled {
        return Err("err.payment_disabled".into());
    }
    let session = crate::server::stripe::create_checkout_session(order)
        .await
        .map_err(|e| match e {
            crate::error::AppError::Stripe(key) => key,
            other => {
                tracing::warn!("stripe: създаването на сесия се провали: {}", other);
                "err.stripe_request".to_string()
            }
        })?;
    Ok(crate::pages::admin_api::PaymentSession {
        url: Some(session.url),
        form_action: None,
        form_fields: Vec::new(),
    })
}

use crate::models::ORDER_STATUS_PAID;
use dioxus::prelude::*;

#[cfg(feature = "server")]
fn map_err(e: crate::error::AppError) -> String {
    match e {
        // Ключовете err.* се превеждат на клиента.
        crate::error::AppError::Stripe(key) => key,
        other => {
            tracing::warn!("stripe: {}", other);
            "err.stripe_request".to_string()
        }
    }
}

/// Създава Stripe Checkout сесия и връща URL, на което браузърът се
/// пренасочва (хоствана страница за плащане с карта).
#[server]
pub async fn create_payment_session(token: String, order_id: String) -> Result<String, ServerFnError> {
    let user = crate::server::guard::require_user(&token).await?;
    let order = crate::pages::order_api::load_order(&order_id)
        .await
        .map_err(|_| ServerFnError::new("err.stripe_request"))?
        .ok_or_else(|| ServerFnError::new("err.order_not_found"))?;

    if order.user_id != user.id.clone().unwrap_or_default() {
        return Err(ServerFnError::new("err.forbidden"));
    }
    if order.status == ORDER_STATUS_PAID {
        return Err(ServerFnError::new("err.already_paid"));
    }

    let session = crate::server::stripe::create_checkout_session(&order)
        .await
        .map_err(|e| ServerFnError::new(map_err(e)))?;
    Ok(session.url)
}

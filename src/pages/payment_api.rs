use dioxus::prelude::*;

/// Създава сесия при избрания платежен плъгин и връща или URL за
/// пренасочване, или авто-форма (напр. Paysera).
#[server]
pub async fn create_payment_session(
    token: String,
    order_id: String,
    provider: String,
) -> Result<crate::pages::admin_api::PaymentSession, ServerFnError> {
    crate::pages::admin_api::create_payment_session(token, order_id, provider).await
}

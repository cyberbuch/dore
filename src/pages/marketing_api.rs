use dioxus::prelude::*;

// Админ функции за email маркетинга (ROADMAP 2.3).

/// Изпраща newsletter до всички активни потребители (през опашката —
/// изключилите събитието в „Известия“ не получават). Връща броя получатели.
#[server]
pub async fn newsletter_send(
    token: String,
    subject: String,
    body: String,
) -> Result<i64, ServerFnError> {
    crate::server::guard::require_admin(&token).await?;
    let subject = subject.trim().to_string();
    let body = body.trim().to_string();
    if subject.is_empty() || body.is_empty() {
        return Err(ServerFnError::new("err.validation"));
    }
    crate::server::marketing::newsletter_enqueue(&subject, &body)
        .await
        .map_err(ServerFnError::new)
}

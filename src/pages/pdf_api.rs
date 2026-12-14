//! PDF документи — server-side генерация и base64 отговор за клиента.
//! kind: "invoice" | "packing" | "label". Batch етикети: admin_labels_pdf.

use crate::models::ORDER_STATUS_DONE;
use crate::models::ORDER_STATUS_IN_PROGRESS;
use crate::models::ORDER_STATUS_PAID;
use dioxus::prelude::*;

fn to_b64(bytes: Vec<u8>) -> String {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

#[server]
pub async fn order_document_pdf(
    token: String,
    order_id: String,
    kind: String,
) -> Result<String, ServerFnError> {
    let user = crate::server::guard::require_user(&token).await?;
    let is_admin = user.role == crate::models::ROLE_ADMIN;
    let order = crate::pages::order_api::load_order(&order_id)
        .await
        .map_err(ServerFnError::new)?
        .ok_or_else(|| ServerFnError::new("err.order_not_found"))?;
    let uid = user.id.clone().unwrap_or_default();
    if !is_admin && order.user_id != uid {
        return Err(ServerFnError::new("err.forbidden"));
    }

    let bytes = match kind.as_str() {
        "invoice" => {
            let refundable = matches!(
                order.status.as_str(),
                s if s == ORDER_STATUS_PAID || s == ORDER_STATUS_IN_PROGRESS || s == ORDER_STATUS_DONE
            );
            if !refundable {
                return Err(ServerFnError::new("err.order_not_paid"));
            }
            let inv = match crate::pages::invoice_api::issue_invoice_for_order(&order.id).await {
                Ok(Some(inv)) => inv,
                // Вече издадена фактура — печатаме съществуващата, вместо да
                // връщаме „не е приложимо“ (досега печатът се чупеше след
                // първото издаване).
                Ok(None) => match crate::pages::invoice_api::get_existing_invoice(&order.id).await {
                    Ok(Some(inv)) => inv,
                    _ => return Err(ServerFnError::new("err.invoice_not_applicable")),
                },
                Err(e) => return Err(ServerFnError::new(e)),
            };
            crate::server::pdf::invoice_pdf(&inv).map_err(ServerFnError::new)?
        }
        "packing" => crate::server::pdf::packing_slip_pdf(&order).map_err(ServerFnError::new)?,
        "label" => crate::server::pdf::label_pdf(&order).map_err(ServerFnError::new)?,
        _ => return Err(ServerFnError::new("err.pdf_kind_invalid")),
    };
    Ok(to_b64(bytes))
}

#[server]
pub async fn admin_labels_pdf(token: String, order_ids: Vec<String>) -> Result<String, ServerFnError> {
    crate::server::guard::require_perm(&token, "orders").await?;
    if order_ids.is_empty() || order_ids.len() > 100 {
        return Err(ServerFnError::new("err.pdf_labels_invalid"));
    }
    let mut orders = Vec::new();
    for id in &order_ids {
        if let Some(o) = crate::pages::order_api::load_order(id)
            .await
            .map_err(ServerFnError::new)?
        {
            orders.push(o);
        }
    }
    if orders.is_empty() {
        return Err(ServerFnError::new("err.order_not_found"));
    }
    let bytes = crate::server::pdf::labels_pdf(&orders).map_err(ServerFnError::new)?;
    Ok(to_b64(bytes))
}

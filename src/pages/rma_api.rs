//! RMA — заявки за връщане на продукти и рефбънди.
//! Поток: requested → approved → received → refunded (или rejected).

use crate::models::{
    Pagination, Rma, RmaItem, RmaList, ORDER_STATUS_DONE, ORDER_STATUS_IN_PROGRESS,
    ORDER_STATUS_PAID, RMA_APPROVED, RMA_REFUNDED, RMA_RECEIVED, RMA_REJECTED, RMA_REQUESTED,
};
use dioxus::prelude::*;
use serde_json::Value;

fn rma_from(v: &Value, order_code: &str, user_email: &str) -> Option<Rma> {
    let items: Vec<RmaItem> = v
        .get("items")
        .and_then(|i| i.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|i| {
                    serde_json::from_value(i.clone()).ok()
                })
                .collect()
        })
        .unwrap_or_default();
    Some(Rma {
        id: v.get("id")?.as_str()?.to_string(),
        order_id: v
            .get("order_id")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string(),
        order_code: order_code.to_string(),
        user_id: v
            .get("user_id")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string(),
        user_email: user_email.to_string(),
        status: v
            .get("status")
            .and_then(|x| x.as_str())
            .unwrap_or(RMA_REQUESTED)
            .to_string(),
        reason: v
            .get("reason")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string(),
        items,
        refund_cents: v.get("refund_cents").and_then(|x| x.as_i64()).unwrap_or(0),
        manual_refund: v
            .get("manual_refund")
            .and_then(|x| x.as_bool())
            .unwrap_or(false),
        stripe_refund_id: v
            .get("stripe_refund_id")
            .and_then(|x| x.as_str())
            .map(|s| s.to_string()),
        created_at: v
            .get("created_at")
            .and_then(|x| x.as_str())
            .map(|s| s.to_string()),
        updated_at: v
            .get("updated_at")
            .and_then(|x| x.as_str())
            .map(|s| s.to_string()),
    })
}

/// Помощна: зарежда order code + user email за списъци.
#[cfg(feature = "server")]
async fn rma_context(rows: &[Value]) -> (std::collections::HashMap<String, String>, std::collections::HashMap<String, String>) {
    use crate::db::query;
    use crate::db_helpers::sq;
    let mut codes = std::collections::HashMap::new();
    let mut emails = std::collections::HashMap::new();
    let oids: Vec<String> = rows
        .iter()
        .filter_map(|v| v.get("order_id").and_then(|x| x.as_str()).map(String::from))
        .collect();
    let uids: Vec<String> = rows
        .iter()
        .filter_map(|v| v.get("user_id").and_then(|x| x.as_str()).map(String::from))
        .collect();
    if !oids.is_empty() {
        let list = oids.iter().map(|i| format!("type::record({})", sq(i))).collect::<Vec<_>>().join(", ");
        if let Ok(r) = query(&format!("SELECT id, code FROM orders WHERE id IN [{}]", list)).await {
            for v in r.iter() {
                if let Some(id) = v.get("id").and_then(|x| x.as_str()) {
                    codes.insert(
                        crate::models::record_key(id).to_string(),
                        v.get("code").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                    );
                }
            }
        }
    }
    if !uids.is_empty() {
        let list = uids.iter().map(|i| format!("type::record({})", sq(i))).collect::<Vec<_>>().join(", ");
        if let Ok(r) = query(&format!("SELECT id, email FROM user WHERE id IN [{}]", list)).await {
            for v in r.iter() {
                if let Some(id) = v.get("id").and_then(|x| x.as_str()) {
                    emails.insert(
                        crate::models::record_key(id).to_string(),
                        v.get("email").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                    );
                }
            }
        }
    }
    (codes, emails)
}

/// Клиент създава RMA заявка за своя поръчка (само платени/изпълнени).
#[server]
pub async fn create_rma(
    token: String,
    order_id: String,
    items: Vec<RmaItem>,
    reason: String,
) -> Result<Rma, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::{sq, sq_opt};

    let user = crate::server::guard::require_user(&token).await?;
    let uid = user.id.clone().unwrap_or_default();
    let reason = reason.trim().to_string();
    if reason.is_empty() {
        return Err(ServerFnError::new("err.rma_reason_required"));
    }
    if items.is_empty() || items.len() > 20 {
        return Err(ServerFnError::new("err.rma_items_invalid"));
    }

    let order = crate::pages::order_api::load_order(&order_id)
        .await
        .map_err(ServerFnError::new)?
        .ok_or_else(|| ServerFnError::new("err.order_not_found"))?;
    if order.user_id != uid {
        return Err(ServerFnError::new("err.forbidden"));
    }
    if ![ORDER_STATUS_PAID, ORDER_STATUS_IN_PROGRESS, ORDER_STATUS_DONE].contains(&order.status.as_str()) {
        return Err(ServerFnError::new("err.rma_order_not_refundable"));
    }

    // Количествата трябва да са валидни спрямо редовете на поръчката и
    // вече заявените RMA (без тези в rejected).
    let mut already: std::collections::HashMap<String, i64> = std::collections::HashMap::new();
    let prev = query(&format!(
        "SELECT items FROM rma WHERE order_id = type::record({}) AND status != '{}'",
        sq(&order.id),
        RMA_REJECTED
    ))
    .await
    .map_err(ServerFnError::new)?;
    for v in prev.iter() {
        if let Some(arr) = v.get("items").and_then(|i| i.as_array()) {
            for it in arr {
                let key = format!(
                    "{}|{}",
                    it.get("product_id").and_then(|x| x.as_str()).unwrap_or(""),
                    it.get("variant_id").and_then(|x| x.as_str()).unwrap_or("")
                );
                let q = it.get("quantity").and_then(|x| x.as_i64()).unwrap_or(0);
                *already.entry(key).or_insert(0) += q;
            }
        }
    }

    let mut clean_items: Vec<RmaItem> = Vec::new();
    for it in items.iter() {
        if it.quantity < 1 {
            return Err(ServerFnError::new("err.rma_items_invalid"));
        }
        let line = order
            .lines
            .iter()
            .find(|l| {
                l.product_id == it.product_id
                    && l.variant_id.as_deref() == it.variant_id.as_deref()
            })
            .ok_or_else(|| ServerFnError::new("err.rma_item_not_in_order"))?;
        let key = format!(
            "{}|{}",
            it.product_id,
            it.variant_id.as_deref().unwrap_or("")
        );
        let used = already.get(&key).copied().unwrap_or(0);
        if used + it.quantity > line.quantity {
            return Err(ServerFnError::new("err.rma_qty_exceeded"));
        }
        clean_items.push(RmaItem {
            product_id: it.product_id.clone(),
            variant_id: it.variant_id.clone(),
            quantity: it.quantity,
            unit_price_cents: line.unit_price_cents,
        });
    }

    let items_json = serde_json::to_string(&clean_items).map_err(|_| ServerFnError::new("err.generic"))?;
    let rows = query(&format!(
        "CREATE rma SET order_id = type::record({}), user_id = type::record({}), status = '{}', reason = {}, items = {}, refund_cents = 0, manual_refund = false, created_at = time::now(), updated_at = time::now() RETURN AFTER",
        sq(&order.id),
        sq(&uid),
        RMA_REQUESTED,
        sq(&reason),
        items_json
    ))
    .await
    .map_err(ServerFnError::new)?;
    let v = rows.first().cloned().ok_or_else(|| ServerFnError::new("err.generic"))?;
    Ok(rma_from(&v, &order.code, &user.email).ok_or_else(|| ServerFnError::new("err.generic"))?)
}

/// RMA заявките на текущия потребител.
#[server]
pub async fn list_my_rmas(token: String, page: i64, limit: i64) -> Result<RmaList, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let user = crate::server::guard::require_user(&token).await?;
    let uid = user.id.clone().unwrap_or_default();
    let limit = limit.clamp(1, 20);
    let page = page.max(1);
    let count_rows = query(&format!(
        "SELECT count() FROM rma WHERE user_id = type::record({}) GROUP ALL",
        sq(&uid)
    ))
    .await
    .map_err(ServerFnError::new)?;
    let total = count_rows
        .first()
        .and_then(|v| v.get("count"))
        .and_then(|c| c.as_i64())
        .unwrap_or(0);
    let total_pages = ((total as f64) / (limit as f64)).ceil() as i64;
    let skip = (page - 1) * limit;
    let rows = query(&format!(
        "SELECT * FROM rma WHERE user_id = type::record({}) ORDER BY created_at DESC LIMIT {} START {}",
        sq(&uid),
        limit,
        skip
    ))
    .await
    .map_err(ServerFnError::new)?;
    let (codes, _) = rma_context(&rows).await;
    let items = rows
        .iter()
        .filter_map(|v| {
            let code = codes
                .get(crate::models::record_key(
                    v.get("order_id").and_then(|x| x.as_str()).unwrap_or(""),
                ))
                .cloned()
                .unwrap_or_default();
            rma_from(v, &code, &user.email)
        })
        .collect();
    Ok(RmaList {
        items,
        pagination: Pagination { page, limit, total, total_pages },
    })
}

/// Всички RMA заявки (само за админ), с филтър по статус.
#[server]
pub async fn admin_list_rmas(
    token: String,
    filter: Option<String>,
    page: i64,
    limit: i64,
) -> Result<RmaList, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    crate::server::guard::require_perm(&token, "orders").await?;
    let where_sql = match filter.as_deref() {
        Some(f) if !f.is_empty() && f != "all" => format!("WHERE status = {}", sq(f)),
        _ => String::new(),
    };
    let count_rows = query(&format!("SELECT count() FROM rma {} GROUP ALL", where_sql))
        .await
        .map_err(ServerFnError::new)?;
    let total = count_rows
        .first()
        .and_then(|v| v.get("count"))
        .and_then(|c| c.as_i64())
        .unwrap_or(0);
    let limit = limit.clamp(1, 50);
    let total_pages = ((total as f64) / (limit as f64)).ceil() as i64;
    let mut page = page.max(1);
    if total_pages > 0 && page > total_pages {
        page = total_pages;
    }
    let skip = (page - 1) * limit;
    let rows = query(&format!(
        "SELECT * FROM rma {} ORDER BY created_at DESC LIMIT {} START {}",
        where_sql, limit, skip
    ))
    .await
    .map_err(ServerFnError::new)?;
    let (codes, emails) = rma_context(&rows).await;
    let items = rows
        .iter()
        .filter_map(|v| {
            let code = codes
                .get(crate::models::record_key(
                    v.get("order_id").and_then(|x| x.as_str()).unwrap_or(""),
                ))
                .cloned()
                .unwrap_or_default();
            let email = emails
                .get(crate::models::record_key(
                    v.get("user_id").and_then(|x| x.as_str()).unwrap_or(""),
                ))
                .cloned()
                .unwrap_or_default();
            rma_from(v, &code, &email)
        })
        .collect();
    Ok(RmaList {
        items,
        pagination: Pagination { page, limit, total, total_pages },
    })
}

/// Смяна на статус на RMA от админ: requested→approved/rejected, approved→received.
#[server]
pub async fn admin_set_rma_status(
    token: String,
    rma_id: String,
    status: String,
) -> Result<(), ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    crate::server::guard::require_perm(&token, "orders").await?;
    let allowed = match status.as_str() {
        RMA_APPROVED | RMA_REJECTED => true, // от requested
        RMA_RECEIVED => true,                // от approved
        _ => false,
    };
    if !allowed {
        return Err(ServerFnError::new("err.rma_status_invalid"));
    }
    query(&format!(
        "UPDATE rma SET status = {}, updated_at = time::now() WHERE id = type::record({})",
        sq(&status),
        sq(&rma_id)
    ))
    .await
    .map_err(ServerFnError::new)?;
    Ok(())
}

/// РефбFUNCTION през Stripe (ако плащането е Stripe) или ръчен запис.
/// Връща стока на продукта/варианта и маркира RMA като refunded.
#[server]
pub async fn admin_refund_rma(token: String, rma_id: String) -> Result<Rma, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::{sq, sq_opt};

    crate::server::guard::require_perm(&token, "orders").await?;
    let rows = query(&format!(
        "SELECT * FROM ONLY type::record({})",
        sq(&rma_id)
    ))
    .await
    .map_err(ServerFnError::new)?;
    let v = rows.first().cloned().ok_or_else(|| ServerFnError::new("err.rma_not_found"))?;
    let status = v.get("status").and_then(|x| x.as_str()).unwrap_or("").to_string();
    if status == RMA_REFUNDED {
        return Err(ServerFnError::new("err.rma_already_refunded"));
    }
    if status != RMA_APPROVED && status != RMA_RECEIVED {
        return Err(ServerFnError::new("err.rma_not_approved"));
    }
    let order_id = v.get("order_id").and_then(|x| x.as_str()).unwrap_or("").to_string();
    let items: Vec<RmaItem> = v
        .get("items")
        .and_then(|i| i.as_array())
        .map(|a| a.iter().filter_map(|i| serde_json::from_value(i.clone()).ok()).collect())
        .unwrap_or_default();
    let refund_cents: i64 = items.iter().map(|i| i.unit_price_cents * i.quantity.max(0)).sum();

    // Плащането на поръчката — за Stripe refund.
    let pay_rows = query(&format!(
        "SELECT provider, provider_intent_id FROM payment WHERE order_id = type::record({}) LIMIT 1",
        sq(&order_id)
    ))
    .await
    .map_err(ServerFnError::new)?;
    let provider = pay_rows
        .first()
        .and_then(|p| p.get("provider"))
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string();
    let intent = pay_rows
        .first()
        .and_then(|p| p.get("provider_intent_id"))
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string();

    let mut stripe_refund_id: Option<String> = None;
    let mut manual = true;
    if provider == "stripe" && intent.starts_with("pi_") && refund_cents > 0 {
        match crate::server::stripe::refund_payment(&intent, refund_cents).await {
            Ok(rid) => {
                stripe_refund_id = Some(rid);
                manual = false;
            }
            Err(e) => {
                tracing::warn!("stripe refund failed for {}: {}", intent, e);
                return Err(ServerFnError::new("err.refund_failed"));
            }
        }
    }

    // Връщаме стока (продукт или вариант) — платените поръчки са я отписали.
    // MSI: стоката се връща в нивото на склада, от който е дошла поръчката.
    let level_rows = query(&format!(
        "SELECT product_id, variant_id, level FROM stock_reservation \
         WHERE order_id = type::record({})",
        sq(&order_id)
    ))
    .await
    .map_err(ServerFnError::new)?;
    let mut levels_map: std::collections::HashMap<String, String> =
        std::collections::HashMap::new();
    for r in level_rows.iter() {
        if let (Some(pid), Some(level)) = (
            r.get("product_id").and_then(|v| v.as_str()),
            r.get("level").and_then(|v| v.as_str()),
        ) {
            let vid = r.get("variant_id").and_then(|v| v.as_str()).unwrap_or("");
            levels_map.insert(format!("{}|{}", pid, vid), level.to_string());
        }
    }

    let mut statements: Vec<String> = Vec::new();
    for it in items.iter() {
        let key = format!(
            "{}|{}",
            it.product_id,
            it.variant_id.clone().unwrap_or_default()
        );
        if let Some(level) = levels_map.get(&key) {
            statements.push(format!(
                "UPDATE type::record({}) SET quantity = quantity + {}",
                sq(level),
                it.quantity
            ));
        }
        match &it.variant_id {
            Some(vid) => statements.push(format!(
                "UPDATE variant SET stock_quantity = stock_quantity + {} WHERE id = type::record({})",
                it.quantity,
                sq(vid)
            )),
            None => statements.push(format!(
                "UPDATE product SET stock_quantity = stock_quantity + {} WHERE id = type::record({})",
                it.quantity,
                sq(&it.product_id)
            )),
        }
    }
    statements.push(format!(
        "UPDATE rma SET status = '{}', refund_cents = {}, manual_refund = {}, stripe_refund_id = {}, updated_at = time::now() WHERE id = type::record({})",
        RMA_REFUNDED,
        refund_cents,
        manual,
        sq_opt(&stripe_refund_id),
        sq(&rma_id)
    ));
    crate::db::transaction_multi(statements)
        .await
        .map_err(ServerFnError::new)?;

    let rows = query(&format!(
        "SELECT * FROM ONLY type::record({})",
        sq(&rma_id)
    ))
    .await
    .map_err(ServerFnError::new)?;
    let v = rows.first().cloned().ok_or_else(|| ServerFnError::new("err.generic"))?;
    let order_code = query(&format!(
        "SELECT code FROM ONLY type::record({})",
        sq(&order_id)
    ))
    .await
    .ok()
    .and_then(|r| r.first().and_then(|x| x.get("code")).and_then(|c| c.as_str()).map(String::from))
    .unwrap_or_default();
    let email = query(&format!(
        "SELECT email FROM ONLY type::record({})",
        sq(&v.get("user_id").and_then(|x| x.as_str()).unwrap_or(""))
    ))
    .await
    .ok()
    .and_then(|r| r.first().and_then(|x| x.get("email")).and_then(|c| c.as_str()).map(String::from))
    .unwrap_or_default();
    Ok(rma_from(&v, &order_code, &email).ok_or_else(|| ServerFnError::new("err.generic"))?)
}

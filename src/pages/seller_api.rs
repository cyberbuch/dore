use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

// Marketplace режим (ROADMAP Фаза 3): продавачи, атрибуция на продажбите им и
// изплащания. Админът управлява продавачите; свързан потребителски акаунт
// получава портала `/seller`.

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct SellerStats {
    pub seller: crate::models::Seller,
    /// Оборот (бруто) от потвърдени поръчки в стотинки.
    pub gross_cents: i64,
    pub commission_cents: i64,
    pub net_cents: i64,
    /// Нетно за изплащане (неизплатени редове).
    pub pending_net_cents: i64,
    /// Нетно вече изплатено.
    pub paid_net_cents: i64,
    pub sales_count: i64,
    pub pending_count: i64,
    /// Имейл на свързания потребителски акаунт (ако има).
    pub user_email: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct SellerSale {
    pub order_code: String,
    pub order_status: String,
    pub created_at: String,
    pub product_name: String,
    pub quantity: i64,
    pub unit_price_cents: i64,
    pub gross_cents: i64,
    pub net_cents: i64,
    pub payout_status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct SellerProduct {
    pub id: String,
    pub code: String,
    pub name: String,
    pub price_cents: i64,
    pub stock_quantity: i64,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct SellerPortal {
    pub seller: crate::models::Seller,
    pub stats: SellerStats,
    pub sales: Vec<SellerSale>,
    pub products: Vec<SellerProduct>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct SellerInput {
    pub id: Option<String>,
    pub name: String,
    pub slug: String,
    pub email: String,
    pub user_email: Option<String>,
    pub commission_percent: f64,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct SellerPublic {
    pub id: String,
    pub name: String,
    pub slug: String,
}

// ---------- сървърна логика ----------

#[cfg(feature = "server")]
fn is_confirmed_sale_status(status: &str) -> bool {
    matches!(status, "new" | "paid" | "in-progress" | "done")
}

#[cfg(feature = "server")]
async fn seller_stats_for(seller: crate::models::Seller) -> Result<SellerStats, String> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let rows = query(&format!(
        "SELECT order_id, quantity, unit_price_cents, payout_status FROM order_line WHERE seller_id = type::record({})",
        sq(&seller.id)
    ))
    .await
    .map_err(|e| e.to_string())?;

    let order_ids: Vec<String> = {
        let mut v: Vec<String> = rows
            .iter()
            .filter_map(|l| l.get("order_id").and_then(|x| x.as_str()).map(String::from))
            .collect();
        v.sort();
        v.dedup();
        v
    };
    let mut statuses: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    if !order_ids.is_empty() {
        let in_list = order_ids
            .iter()
            .map(|id| format!("type::record({})", sq(id)))
            .collect::<Vec<_>>()
            .join(", ");
        let orows = query(&format!(
            "SELECT id, status FROM orders WHERE id IN [{}]",
            in_list
        ))
        .await
        .map_err(|e| e.to_string())?;
        for o in &orows {
            if let (Some(id), Some(st)) = (
                o.get("id").and_then(|x| x.as_str()),
                o.get("status").and_then(|x| x.as_str()),
            ) {
                statuses.insert(id.to_string(), st.to_string());
            }
        }
    }

    let pct = seller.commission_percent.clamp(0.0, 100.0);
    let mut gross = 0i64;
    let mut commission = 0i64;
    let mut pending = 0i64;
    let mut paid = 0i64;
    let mut sales_count = 0i64;
    let mut pending_count = 0i64;
    for l in &rows {
        let oid = l.get("order_id").and_then(|x| x.as_str()).unwrap_or("");
        let confirmed = statuses
            .get(oid)
            .map(|s| is_confirmed_sale_status(s))
            .unwrap_or(false);
        if !confirmed {
            continue;
        }
        let qty = l.get("quantity").and_then(|x| x.as_i64()).unwrap_or(0).max(0);
        let price = l
            .get("unit_price_cents")
            .and_then(|x| x.as_i64())
            .unwrap_or(0)
            .max(0);
        let line_gross = qty * price;
        let line_comm = (line_gross as f64 * pct / 100.0).round() as i64;
        let net = line_gross - line_comm;
        gross += line_gross;
        commission += line_comm;
        sales_count += 1;
        let payout = l
            .get("payout_status")
            .and_then(|x| x.as_str())
            .unwrap_or("");
        if payout == crate::models::PAYOUT_PAID {
            paid += net;
        } else {
            pending += net;
            pending_count += 1;
        }
    }
    let user_email = match seller.user_id.as_deref().filter(|u| !u.is_empty()) {
        Some(uid) => {
            let urows = query(&format!(
                "SELECT email FROM ONLY type::record({})",
                sq(uid)
            ))
            .await
            .unwrap_or_default();
            urows
                .first()
                .and_then(|v| v.get("email"))
                .and_then(|x| x.as_str())
                .map(String::from)
        }
        None => None,
    };
    Ok(SellerStats {
        seller,
        gross_cents: gross,
        commission_cents: commission,
        net_cents: gross - commission,
        pending_net_cents: pending,
        paid_net_cents: paid,
        sales_count,
        pending_count,
        user_email,
    })
}

#[cfg(feature = "server")]
async fn load_seller(id: &str) -> Result<Option<crate::models::Seller>, String> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let rows = query(&format!(
        "SELECT * FROM ONLY type::record({})",
        sq(id)
    ))
    .await
    .map_err(|e| e.to_string())?;
    Ok(rows.first().and_then(crate::models::Seller::from_value))
}

#[server]
pub async fn admin_list_sellers(token: String) -> Result<Vec<SellerStats>, ServerFnError> {
    use crate::db::query;

    crate::server::guard::require_admin(&token).await?;
    let rows = query("SELECT * FROM seller ORDER BY name ASC")
        .await
        .map_err(ServerFnError::new)?;
    let mut out = Vec::new();
    for v in &rows {
        if let Some(seller) = crate::models::Seller::from_value(v) {
            out.push(
                seller_stats_for(seller)
                    .await
                    .map_err(ServerFnError::new)?,
            );
        }
    }
    Ok(out)
}

#[server]
pub async fn admin_save_seller(
    token: String,
    input: SellerInput,
) -> Result<crate::models::Seller, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    crate::server::guard::require_admin(&token).await?;
    let name = input.name.trim();
    let slug = input.slug.trim().to_lowercase();
    let email = input.email.trim();
    if name.is_empty() || slug.is_empty() || email.is_empty() {
        return Err(ServerFnError::new("err.validation"));
    }
    if !slug
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(ServerFnError::new("err.seller_slug_invalid"));
    }
    let commission = input.commission_percent.clamp(0.0, 100.0);

    // Уникалност на slug (различна от текущия запис).
    let current_id = input.id.clone().filter(|i| !i.is_empty());
    let dup = query(&format!(
        "SELECT id FROM seller WHERE slug = {} LIMIT 1",
        sq(&slug)
    ))
    .await
    .map_err(ServerFnError::new)?;
    if let Some(existing) = dup.first().and_then(|v| v.get("id")).and_then(|x| x.as_str()) {
        if current_id.as_deref() != Some(existing) {
            return Err(ServerFnError::new("err.seller_slug_taken"));
        }
    }

    // Свързване към потребителски акаунт по имейл (без значение от регистъра).
    let user_sql = match input
        .user_email
        .as_deref()
        .map(str::trim)
        .filter(|e| !e.is_empty())
    {
        Some(ue) => {
            let urows = query(&format!(
                "SELECT id FROM user WHERE string::lowercase(email) = {} LIMIT 1",
                sq(&ue.to_lowercase())
            ))
            .await
            .map_err(ServerFnError::new)?;
            let uid = urows
                .first()
                .and_then(|v| v.get("id"))
                .and_then(|x| x.as_str())
                .unwrap_or("");
            if uid.is_empty() {
                return Err(ServerFnError::new("err.user_not_found"));
            }
            format!("type::record({})", sq(uid))
        }
        None => "NONE".to_string(),
    };

    let id = if let Some(id) = current_id {
        query(&format!(
            "UPDATE seller SET name = {}, slug = {}, email = {}, user_id = {}, commission_percent = {}, active = {} WHERE id = type::record({})",
            sq(name),
            sq(&slug),
            sq(email),
            user_sql,
            crate::db_helpers::sq_f64(commission),
            input.active,
            sq(&id),
        ))
        .await
        .map_err(ServerFnError::new)?;
        id
    } else {
        let rows = query(&format!(
            "CREATE seller SET name = {}, slug = {}, email = {}, user_id = {}, commission_percent = {}, active = {}, created_at = time::now()",
            sq(name),
            sq(&slug),
            sq(email),
            user_sql,
            crate::db_helpers::sq_f64(commission),
            input.active,
        ))
        .await
        .map_err(ServerFnError::new)?;
        rows.first()
            .and_then(|v| v.get("id"))
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string()
    };
    crate::server::guard::log_admin_action(&token, "seller.save", &id, name).await;
    load_seller(&id)
        .await
        .map_err(ServerFnError::new)?
        .ok_or_else(|| ServerFnError::new("err.generic"))
}

#[server]
pub async fn admin_delete_seller(token: String, id: String) -> Result<(), ServerFnError> {
    use crate::db_helpers::sq;

    crate::server::guard::require_admin(&token).await?;
    // Продуктите се откачват от продавача; редовете на поръчките остават за история.
    crate::db::transaction_multi(vec![
        format!(
            "UPDATE product SET seller_id = NONE WHERE seller_id = type::record({})",
            sq(&id)
        ),
        format!("DELETE seller WHERE id = type::record({})", sq(&id)),
    ])
    .await
    .map_err(ServerFnError::new)?;
    crate::server::guard::log_admin_action(&token, "seller.delete", &id, "").await;
    Ok(())
}

/// Отбелязва всички неизплатени редове на продавача (от потвърдени поръчки)
/// като изплатени. Връща броя маркирани редове.
#[server]
pub async fn admin_mark_seller_paid(token: String, seller_id: String) -> Result<usize, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    crate::server::guard::require_admin(&token).await?;
    let rows = query(&format!(
        "SELECT id, order_id, payout_status FROM order_line WHERE seller_id = type::record({})",
        sq(&seller_id)
    ))
    .await
    .map_err(ServerFnError::new)?;
    if rows.is_empty() {
        return Ok(0);
    }
    let order_ids: Vec<String> = {
        let mut v: Vec<String> = rows
            .iter()
            .filter_map(|l| l.get("order_id").and_then(|x| x.as_str()).map(String::from))
            .collect();
        v.sort();
        v.dedup();
        v
    };
    let in_list = order_ids
        .iter()
        .map(|id| format!("type::record({})", sq(id)))
        .collect::<Vec<_>>()
        .join(", ");
    let orows = query(&format!(
        "SELECT id, status FROM orders WHERE id IN [{}]",
        in_list
    ))
    .await
    .map_err(ServerFnError::new)?;
    let confirmed: std::collections::HashSet<String> = orows
        .iter()
        .filter_map(|o| {
            let id = o.get("id").and_then(|x| x.as_str())?;
            let st = o.get("status").and_then(|x| x.as_str())?;
            if is_confirmed_sale_status(st) {
                Some(id.to_string())
            } else {
                None
            }
        })
        .collect();
    let line_ids: Vec<String> = rows
        .iter()
        .filter(|l| {
            let paid = l.get("payout_status").and_then(|x| x.as_str()) == Some(crate::models::PAYOUT_PAID);
            let oid = l.get("order_id").and_then(|x| x.as_str()).unwrap_or("");
            !paid && confirmed.contains(oid)
        })
        .filter_map(|l| l.get("id").and_then(|x| x.as_str()).map(String::from))
        .collect();
    if line_ids.is_empty() {
        return Ok(0);
    }
    let ids_sql = line_ids
        .iter()
        .map(|id| format!("type::record({})", sq(id)))
        .collect::<Vec<_>>()
        .join(", ");
    query(&format!(
        "UPDATE order_line SET payout_status = {}, paid_at = time::now() WHERE id IN [{}]",
        sq(crate::models::PAYOUT_PAID),
        ids_sql
    ))
    .await
    .map_err(ServerFnError::new)?;
    let n = line_ids.len();
    crate::server::guard::log_admin_action(
        &token,
        "seller.payout",
        &seller_id,
        &format!("{} lines", n),
    )
    .await;
    Ok(n)
}

/// Данни за портала на влезналия потребител (ако е свързан като продавач).
#[server]
pub async fn seller_portal(token: String) -> Result<SellerPortal, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let user = crate::server::guard::require_user(&token).await?;
    let uid = user.id.ok_or_else(|| ServerFnError::new("err.user_not_found"))?;
    let srows = query(&format!(
        "SELECT * FROM seller WHERE user_id = type::record({}) LIMIT 1",
        sq(&uid)
    ))
    .await
    .map_err(ServerFnError::new)?;
    let seller = srows
        .first()
        .and_then(crate::models::Seller::from_value)
        .ok_or_else(|| ServerFnError::new("err.not_seller"))?;

    let stats = seller_stats_for(seller.clone())
        .await
        .map_err(ServerFnError::new)?;

    // Продукти на продавача.
    let prows = query(&format!(
        "SELECT id, code, name, price_cents, stock_quantity, active FROM product WHERE seller_id = type::record({}) ORDER BY name ASC",
        sq(&seller.id)
    ))
    .await
    .map_err(ServerFnError::new)?;
    let products: Vec<SellerProduct> = prows
        .iter()
        .map(|v| SellerProduct {
            id: v.get("id").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            code: v.get("code").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            name: v.get("name").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            price_cents: v.get("price_cents").and_then(|x| x.as_i64()).unwrap_or(0),
            stock_quantity: v.get("stock_quantity").and_then(|x| x.as_i64()).unwrap_or(0),
            active: v.get("active").and_then(|x| x.as_bool()).unwrap_or(true),
        })
        .collect();

    // Продажби (редове на поръчки, принадлежащи на продавача).
    let lrows = query(&format!(
        "SELECT order_id, product_id, quantity, unit_price_cents, payout_status FROM order_line WHERE seller_id = type::record({})",
        sq(&seller.id)
    ))
    .await
    .map_err(ServerFnError::new)?;
    let mut order_ids: Vec<String> = lrows
        .iter()
        .filter_map(|l| l.get("order_id").and_then(|x| x.as_str()).map(String::from))
        .collect();
    order_ids.sort();
    order_ids.dedup();
    let mut orders: std::collections::HashMap<String, (String, String, String)> =
        std::collections::HashMap::new();
    if !order_ids.is_empty() {
        let in_list = order_ids
            .iter()
            .map(|id| format!("type::record({})", sq(id)))
            .collect::<Vec<_>>()
            .join(", ");
        let orows = query(&format!(
            "SELECT id, code, status, created_at FROM orders WHERE id IN [{}]",
            in_list
        ))
        .await
        .map_err(ServerFnError::new)?;
        for o in &orows {
            if let Some(id) = o.get("id").and_then(|x| x.as_str()) {
                orders.insert(
                    id.to_string(),
                    (
                        o.get("code").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                        o.get("status").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                        o.get("created_at").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                    ),
                );
            }
        }
    }
    let mut product_ids: Vec<String> = lrows
        .iter()
        .filter_map(|l| l.get("product_id").and_then(|x| x.as_str()).map(String::from))
        .collect();
    product_ids.sort();
    product_ids.dedup();
    let mut pnames: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    if !product_ids.is_empty() {
        let in_list = product_ids
            .iter()
            .map(|id| format!("type::record({})", sq(id)))
            .collect::<Vec<_>>()
            .join(", ");
        let nrows = query(&format!("SELECT id, name FROM product WHERE id IN [{}]", in_list))
            .await
            .map_err(ServerFnError::new)?;
        for p in &nrows {
            if let (Some(id), Some(name)) = (
                p.get("id").and_then(|x| x.as_str()),
                p.get("name").and_then(|x| x.as_str()),
            ) {
                pnames.insert(id.to_string(), name.to_string());
            }
        }
    }
    let pct = seller.commission_percent.clamp(0.0, 100.0);
    let mut sales: Vec<SellerSale> = lrows
        .iter()
        .map(|l| {
            let oid = l.get("order_id").and_then(|x| x.as_str()).unwrap_or("");
            let (code, status, created_at) = orders.get(oid).cloned().unwrap_or_default();
            let pid = l.get("product_id").and_then(|x| x.as_str()).unwrap_or("");
            let qty = l.get("quantity").and_then(|x| x.as_i64()).unwrap_or(0);
            let price = l.get("unit_price_cents").and_then(|x| x.as_i64()).unwrap_or(0);
            let gross = qty * price;
            let comm = (gross as f64 * pct / 100.0).round() as i64;
            let payout = l
                .get("payout_status")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string();
            SellerSale {
                order_code: code,
                order_status: status,
                created_at,
                product_name: pnames.get(pid).cloned().unwrap_or_default(),
                quantity: qty,
                unit_price_cents: price,
                gross_cents: gross,
                net_cents: gross - comm,
                payout_status: payout,
            }
        })
        .collect();
    sales.sort_by(|a, b| b.created_at.cmp(&a.created_at));

    Ok(SellerPortal {
        seller,
        stats,
        sales,
        products,
    })
}

/// Публични данни за продавач (име) — за страницата на продукта.
#[server]
pub async fn get_seller_public(seller_id: String) -> Result<Option<SellerPublic>, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let rows = query(&format!(
        "SELECT id, name, slug, active FROM seller WHERE id = type::record({}) LIMIT 1",
        sq(&seller_id)
    ))
    .await
    .map_err(ServerFnError::new)?;
    Ok(rows.first().and_then(|v| {
        let active = v.get("active").and_then(|x| x.as_bool()).unwrap_or(true);
        if !active {
            return None;
        }
        Some(SellerPublic {
            id: v.get("id").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            name: v.get("name").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            slug: v.get("slug").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        })
    }))
}

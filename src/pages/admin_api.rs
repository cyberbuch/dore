use crate::models::{
    Category, Coupon, Order, OrdersList, Pagination, Product, ProductList,
};
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::Value;

fn product_from(v: &Value) -> Option<Product> {
    crate::models::Product::from_value(v, None)
}

fn coupon_from(v: &Value) -> Option<Coupon> {
    crate::models::coupon_from_value(v)
}

// ---------- Продукти ----------

#[server]
pub async fn admin_list_products(
    token: String,
    page: i64,
    limit: i64,
) -> Result<ProductList, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    crate::server::guard::require_perm(&token, "catalog").await?;

    let count_rows = query("SELECT count() FROM product GROUP ALL")
        .await
        .map_err(ServerFnError::new)?;
    let total = count_rows
        .first()
        .and_then(|v| v.get("count"))
        .and_then(|c| c.as_i64())
        .unwrap_or(0);
    let limit = limit.clamp(1, 20);
    let total_pages = ((total as f64) / (limit as f64)).ceil() as i64;
    let mut page = page.max(1);
    if total_pages > 0 && page > total_pages {
        page = total_pages;
    }
    let skip = (page - 1) * limit;

    let rows = query(&format!(
        "SELECT * FROM product ORDER BY created_at DESC LIMIT {} START {}",
        limit, skip
    ))
    .await
    .map_err(ServerFnError::new)?;

    // Категориите се зареждат на веднъж за страницата.
    let cat_rows = query("SELECT id, name FROM category ORDER BY name ASC")
        .await
        .map_err(ServerFnError::new)?;
    let cats: Vec<(String, String)> = cat_rows
        .iter()
        .filter_map(|v| {
            Some((
                v.get("id")?.as_str()?.to_string(),
                v.get("name")?.as_str()?.to_string(),
            ))
        })
        .collect();

    let items = rows
        .iter()
        .filter_map(product_from)
        .map(|mut p| {
            p.category = p.category_id.as_ref().and_then(|cid| {
                cats.iter()
                    .find(|(id, _)| id == cid)
                    .map(|(_, name)| Category {
                        id: cid.clone(),
                        name: name.clone(),
                        ..Default::default()
                    })
            });
            p
        })
        .collect();

    Ok(ProductList {
        items,
        pagination: Pagination {
            page,
            limit,
            total,
            total_pages,
        },
    })
}

#[allow(clippy::too_many_arguments)]
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ProductSettings {
    pub name_en: Option<String>,
    pub description_en: Option<String>,
    pub seo_title_bg: Option<String>,
    pub seo_title_en: Option<String>,
    pub seo_desc_bg: Option<String>,
    pub seo_desc_en: Option<String>,
    pub seo_keywords_bg: Option<String>,
    pub seo_keywords_en: Option<String>,
    pub label_data: Option<String>,
}

#[server]
#[allow(clippy::too_many_arguments)]
pub async fn save_product(
    token: String,
    id: Option<String>,
    name: String,
    code: String,
    description: String,
    price_cents: i64,
    stock_quantity: i64,
    images: Vec<String>,
    category_id: Option<String>,
    active: bool,
    settings: ProductSettings,
    variants: Vec<crate::models::VariantInput>,
    seller_id: Option<String>,
) -> Result<Product, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::{sq, sq_opt};

    crate::server::guard::require_perm(&token, "catalog").await?;

    if name.trim().is_empty() || price_cents <= 0 {
        return Err(ServerFnError::new("err.validation"));
    }

    let images_json = serde_json::to_string(&images).unwrap_or_else(|_| "[]".to_string());
    // Продавач (marketplace): празно → NONE (собствен продукт на магазина).
    let seller_sql = match seller_id.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        Some(sid) => format!("type::record({})", sq(sid)),
        None => "NONE".to_string(),
    };
    let extra = format!(
        "name_en = {}, description_en = {}, seo_title_bg = {}, seo_title_en = {}, \
         seo_desc_bg = {}, seo_desc_en = {}, seo_keywords_bg = {}, seo_keywords_en = {}, \
         label_data = {}, seller_id = {}",
        sq_opt(&settings.name_en),
        sq_opt(&settings.description_en),
        sq_opt(&settings.seo_title_bg),
        sq_opt(&settings.seo_title_en),
        sq_opt(&settings.seo_desc_bg),
        sq_opt(&settings.seo_desc_en),
        sq_opt(&settings.seo_keywords_bg),
        sq_opt(&settings.seo_keywords_en),
        sq_opt(&settings.label_data),
        seller_sql,
    );
    let rows = if let Some(pid) = id.filter(|i| !i.is_empty()) {
        query(&format!(
            "UPDATE product SET name = {}, code = {}, description = {}, price_cents = {}, \
             stock_quantity = {}, images = {}, category_id = {}, active = {}, {} \
             WHERE id = type::record({})",
            sq(name.trim()),
            sq(code.trim()),
            sq(description.trim()),
            price_cents,
            stock_quantity.max(0),
            images_json,
            sq_opt(&category_id),
            active,
            extra,
            sq(&pid)
        ))
        .await
        .map_err(ServerFnError::new)?
    } else {
        query(&format!(
            "CREATE product SET name = {}, code = {}, description = {}, price_cents = {}, \
             stock_quantity = {}, reserved_quantity = 0, images = {}, category_id = {}, \
             active = {}, avg_rating = 0, review_count = 0, {}, created_at = time::now()",
            sq(name.trim()),
            sq(code.trim()),
            sq(description.trim()),
            price_cents,
            stock_quantity.max(0),
            images_json,
            sq_opt(&category_id),
            active,
            extra
        ))
        .await
        .map_err(ServerFnError::new)?
    };

    // Варианти: upsert — премахнатите се трият, съществуващите се обновяват
    // (reserved_quantity се пази), новите се създават.
    if let Some(product_id) = rows
        .first()
        .and_then(|v| v.get("id"))
        .and_then(|x| x.as_str())
        .map(|s| s.to_string())
    {
        if !product_id.is_empty() {
            let keep_ids: Vec<String> = variants
                .iter()
                .filter_map(|v| v.id.clone().filter(|i| !i.is_empty()))
                .collect();
            let existing = query(&format!(
                "SELECT id FROM variant WHERE product_id = type::record({})",
                sq(&product_id)
            ))
            .await
            .map_err(ServerFnError::new)?;
            for v in existing.iter() {
                if let Some(vid) = v.get("id").and_then(|x| x.as_str()) {
                    if !keep_ids.iter().any(|k| k == vid) {
                        let _ = query(&format!("DELETE type::record({})", sq(vid))).await;
                    }
                }
            }
            for v in variants.iter() {
                let vname = v.name.trim();
                if vname.is_empty() {
                    continue;
                }
                let price_sql = match v.price_cents {
                    Some(p) => p.to_string(),
                    None => "NONE".to_string(),
                };
                let sku_sql = sq_opt(&v.sku);
                match &v.id {
                    Some(vid) if !vid.is_empty() => {
                        query(&format!(
                            "UPDATE variant SET name = {}, sku = {}, price_cents = {}, stock_quantity = {} \\
                             WHERE id = type::record({})",
                            sq(vname),
                            sku_sql,
                            price_sql,
                            v.stock_quantity.max(0),
                            sq(vid)
                        ))
                        .await
                        .map_err(ServerFnError::new)?;
                    }
                    _ => {
                        query(&format!(
                            "CREATE variant SET product_id = type::record({}), name = {}, sku = {}, \\
                             price_cents = {}, stock_quantity = {}, reserved_quantity = 0",
                            sq(&product_id),
                            sq(vname),
                            sku_sql,
                            price_sql,
                            v.stock_quantity.max(0)
                        ))
                        .await
                        .map_err(ServerFnError::new)?;
                    }
                }
            }
        }
    }

    rows.first()
        .and_then(product_from)
        .ok_or_else(|| ServerFnError::new("err.generic"))
}

/// Варианти на продукт (само за админ).
#[server]
pub async fn list_variants(
    token: String,
    product_id: String,
) -> Result<Vec<crate::models::ProductVariant>, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;
    crate::server::guard::require_perm(&token, "catalog").await?;
    let rows = query(&format!(
        "SELECT * FROM variant WHERE product_id = type::record({}) ORDER BY name ASC",
        sq(&product_id)
    ))
    .await
    .map_err(ServerFnError::new)?;
    Ok(rows
        .iter()
        .filter_map(|v| {
            Some(crate::models::ProductVariant {
                id: v.get("id")?.as_str()?.to_string(),
                product_id: v
                    .get("product_id")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string(),
                name: v.get("name").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                sku: v.get("sku").and_then(|x| x.as_str()).map(|s| s.to_string()),
                price_cents: v.get("price_cents").and_then(|x| x.as_i64()),
                stock_quantity: v.get("stock_quantity").and_then(|x| x.as_i64()).unwrap_or(0),
                reserved_quantity: v
                    .get("reserved_quantity")
                    .and_then(|x| x.as_i64())
                    .unwrap_or(0),
            })
        })
        .collect())
}

#[server]
pub async fn delete_product(token: String, id: String) -> Result<(), ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    crate::server::guard::require_perm(&token, "catalog").await?;
    query(&format!("DELETE product WHERE id = type::record({})", sq(&id)))
        .await
        .map_err(ServerFnError::new)?;
    crate::server::guard::log_admin_action(&token, "product.delete", &id, "").await;
    Ok(())
}

#[server]
pub async fn add_product_stock(
    token: String,
    id: String,
    quantity: i64,
) -> Result<Product, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    crate::server::guard::require_perm(&token, "catalog").await?;
    if quantity <= 0 {
        return Err(ServerFnError::new("err.validation"));
    }
    let rows = query(&format!(
        "UPDATE product SET stock_quantity = stock_quantity + {} WHERE id = type::record({})",
        quantity,
        sq(&id)
    ))
    .await
    .map_err(ServerFnError::new)?;
    // MSI: добавената наличност влиза в основния склад.
    let wh = crate::server::stock::ensure_default_warehouse()
        .await
        .map_err(ServerFnError::new)?;
    match crate::server::stock::level_row_id(&wh, &id, None)
        .await
        .map_err(ServerFnError::new)?
    {
        Some(level) => {
            query(&format!(
                "UPDATE type::record({}) SET quantity = quantity + {}",
                sq(&level),
                quantity
            ))
            .await
            .map_err(ServerFnError::new)?;
        }
        None => {
            query(&format!(
                "CREATE stock_level SET warehouse = type::record({}), product = type::record({}), \
                 variant = NONE, quantity = {}",
                sq(&wh),
                sq(&id),
                quantity
            ))
            .await
            .map_err(ServerFnError::new)?;
        }
    }
    rows.first()
        .and_then(product_from)
        .ok_or_else(|| ServerFnError::new("err.generic"))
}

// ---------- Категории ----------

#[server]
pub async fn save_category(
    token: String,
    id: Option<String>,
    name: String,
    slug: String,
    description: String,
) -> Result<Category, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    crate::server::guard::require_perm(&token, "catalog").await?;
    if name.trim().is_empty() || slug.trim().is_empty() {
        return Err(ServerFnError::new("err.validation"));
    }

    let rows = if let Some(cid) = id.filter(|i| !i.is_empty()) {
        query(&format!(
            "UPDATE category SET name = {}, slug = {}, description = {} WHERE id = type::record({})",
            sq(name.trim()),
            sq(slug.trim()),
            sq(description.trim()),
            sq(&cid)
        ))
        .await
        .map_err(ServerFnError::new)?
    } else {
        query(&format!(
            "CREATE category SET name = {}, slug = {}, description = {}",
            sq(name.trim()),
            sq(slug.trim()),
            sq(description.trim())
        ))
        .await
        .map_err(ServerFnError::new)?
    };

    rows.first()
        .cloned()
        .and_then(|v| {
            Some(Category {
                id: v.get("id")?.as_str()?.to_string(),
                name: v.get("name")?.as_str()?.to_string(),
                slug: v.get("slug")?.as_str()?.to_string(),
                description: v.get("description")?.as_str()?.to_string(),
            })
        })
        .ok_or_else(|| ServerFnError::new("err.generic"))
}

#[server]
pub async fn delete_category(token: String, id: String) -> Result<(), ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    crate::server::guard::require_perm(&token, "catalog").await?;
    query(&format!("DELETE category WHERE id = type::record({})", sq(&id)))
        .await
        .map_err(ServerFnError::new)?;
    Ok(())
}

// ---------- Купони ----------

#[server]
pub async fn admin_list_coupons(token: String) -> Result<Vec<Coupon>, ServerFnError> {
    use crate::db::query;

    crate::server::guard::require_perm(&token, "catalog").await?;
    let rows = query("SELECT * FROM coupon ORDER BY code ASC")
        .await
        .map_err(ServerFnError::new)?;
    Ok(rows.iter().filter_map(coupon_from).collect())
}

#[server]
pub async fn save_coupon(
    token: String,
    id: Option<String>,
    code: String,
    discount_type: String,
    discount_value: f64,
    min_order_cents: i64,
    max_usage: i64,
    expires_at: Option<String>,
    promo_kind: String,
    auto_apply: bool,
    buy_product_id: Option<String>,
    buy_qty: i64,
    get_product_id: Option<String>,
    get_qty: i64,
) -> Result<Coupon, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    crate::server::guard::require_perm(&token, "catalog").await?;
    if code.trim().is_empty() || !(discount_type == "fixed" || discount_type == "percentage") {
        return Err(ServerFnError::new("err.validation"));
    }
    let promo_kind = promo_kind.trim().to_string();
    if promo_kind != "standard" && promo_kind != "bogo" {
        return Err(ServerFnError::new("err.validation"));
    }
    // За „купи X вземи Y“ и двата продукта са задължителни.
    let buy = buy_product_id.as_deref().map(|s| s.trim()).filter(|s| !s.is_empty());
    let get = get_product_id.as_deref().map(|s| s.trim()).filter(|s| !s.is_empty());
    if promo_kind == "bogo" && (buy.is_none() || get.is_none()) {
        return Err(ServerFnError::new("err.validation"));
    }

    let expires_sql = match &expires_at {
        Some(e) if !e.trim().is_empty() => sq(e.trim()),
        _ => "NONE".to_string(),
    };
    let buy_sql = match buy {
        Some(b) => sq(b),
        _ => "NONE".to_string(),
    };
    let get_sql = match get {
        Some(g) => sq(g),
        _ => "NONE".to_string(),
    };
    let fields = format!(
        "code = {}, discount_type = {}, discount_value = {}, min_order_cents = {}, \
         max_usage = {}, expires_at = {}, promo_kind = {}, auto_apply = {}, \
         buy_product_id = {}, buy_qty = {}, get_product_id = {}, get_qty = {}",
        sq(code.trim().to_uppercase().as_str()),
        sq(&discount_type),
        discount_value,
        min_order_cents.max(0),
        max_usage.max(0),
        expires_sql,
        sq(&promo_kind),
        auto_apply,
        buy_sql,
        buy_qty.max(1),
        get_sql,
        get_qty.max(1),
    );

    let rows = if let Some(cid) = id.filter(|i| !i.is_empty()) {
        query(&format!(
            "UPDATE coupon SET {} WHERE id = type::record({})",
            fields,
            sq(&cid)
        ))
        .await
        .map_err(ServerFnError::new)?
    } else {
        query(&format!(
            "CREATE coupon SET {}, used_count = 0",
            fields
        ))
        .await
        .map_err(ServerFnError::new)?
    };

    rows.first()
        .and_then(coupon_from)
        .ok_or_else(|| ServerFnError::new("err.generic"))
}

#[server]
pub async fn delete_coupon(token: String, id: String) -> Result<(), ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    crate::server::guard::require_perm(&token, "catalog").await?;
    query(&format!("DELETE coupon WHERE id = type::record({})", sq(&id)))
        .await
        .map_err(ServerFnError::new)?;
    crate::server::guard::log_admin_action(&token, "coupon.delete", &id, "").await;
    Ok(())
}

// ---------- Поръчки ----------

#[server]
pub async fn admin_list_orders(
    token: String,
    status: Option<String>,
    page: i64,
    limit: i64,
) -> Result<OrdersList, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    crate::server::guard::require_perm(&token, "orders").await?;

    let mut clauses: Vec<String> = Vec::new();
    if let Some(s) = status.as_deref().filter(|s| !s.trim().is_empty()) {
        clauses.push(format!("status = {}", sq(s)));
    }
    let where_sql = if clauses.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", clauses.join(" AND "))
    };

    let count_rows = query(&format!("SELECT count() FROM orders {} GROUP ALL", where_sql))
        .await
        .map_err(ServerFnError::new)?;
    let total = count_rows
        .first()
        .and_then(|v| v.get("count"))
        .and_then(|c| c.as_i64())
        .unwrap_or(0);
    let limit = limit.clamp(1, 20);
    let total_pages = ((total as f64) / (limit as f64)).ceil() as i64;
    let mut page = page.max(1);
    if total_pages > 0 && page > total_pages {
        page = total_pages;
    }
    let skip = (page - 1) * limit;

    let rows = query(&format!(
        "SELECT * FROM orders {} ORDER BY created_at DESC LIMIT {} START {}",
        where_sql, limit, skip
    ))
    .await
    .map_err(ServerFnError::new)?;

    Ok(OrdersList {
        items: rows
            .iter()
            .filter_map(crate::pages::order_api::order_from_value)
            .map(|mut o| {
                o.lines = Vec::new();
                o
            })
            .collect::<Vec<Order>>(),
        pagination: Pagination {
            page,
            limit,
            total,
            total_pages,
        },
    })
}

#[server]
pub async fn set_order_status(
    token: String,
    id: String,
    status: String,
) -> Result<Order, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    crate::server::guard::require_perm(&token, "orders").await?;

    const ALLOWED: [&str; 7] = [
        "new",
        "pending_payment",
        "paid",
        "in-progress",
        "done",
        "cancelled",
        "payment_failed",
    ];
    if !ALLOWED.contains(&status.as_str()) {
        return Err(ServerFnError::new("err.invalid_status"));
    }

    let current = crate::pages::order_api::load_order(&id)
        .await
        .map_err(ServerFnError::new)?
        .ok_or_else(|| ServerFnError::new("err.order_not_found"))?;
    if !crate::models::can_transition(&current.status, &status) {
        return Err(ServerFnError::new("err.invalid_transition"));
    }

    let paid_extra = if status == "paid" {
        ", paid_at = IF paid_at = NONE THEN time::now() ELSE paid_at END"
    } else {
        ""
    };
    query(&format!(
        "UPDATE orders SET status = {}{} WHERE id = type::record({})",
        sq(&status),
        paid_extra,
        sq(&id)
    ))
    .await
    .map_err(ServerFnError::new)?;

    // Доставката получава документален номер (чл. 52о).
    if status == "paid" || status == "done" {
        if let Err(e) = crate::pages::invoice_api::ensure_doc_no(&id).await {
            tracing::warn!("doc_no assignment failed for {}: {}", id, e);
        }
    }

    // Отказ: връща списаната стока (committed) и освобождава резервациите.
    if status == "cancelled" {
        let reservations = query(&format!(
            "SELECT id, product_id, variant_id, quantity, status, level FROM stock_reservation \
             WHERE order_id = type::record({}) AND status IN ['active', 'committed']",
            sq(&id)
        ))
        .await
        .map_err(ServerFnError::new)?;
        let mut stmts: Vec<String> = Vec::new();
        for r in reservations.iter() {
            let rid = r.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let pid = r.get("product_id").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let vid = r.get("variant_id").and_then(|v| v.as_str()).map(|s| s.to_string());
            let qty = r.get("quantity").and_then(|v| v.as_i64()).unwrap_or(0);
            let st = r.get("status").and_then(|v| v.as_str()).unwrap_or("");
            let target = match &vid {
                Some(v) => format!("variant:{}", crate::models::record_key(v)),
                None => pid.clone(),
            };
            let table = if vid.is_some() { "variant" } else { "product" };
            if st == "committed" {
                stmts.push(format!(
                    "UPDATE {} SET stock_quantity = stock_quantity + {} WHERE id = type::record({})",
                    table,
                    qty,
                    sq(&target)
                ));
                // MSI: стоката се връща в нивото на разпределилия склад.
                if let Some(level) = r.get("level").and_then(|v| v.as_str()) {
                    stmts.push(format!(
                        "UPDATE type::record({}) SET quantity = quantity + {}",
                        sq(level),
                        qty
                    ));
                }
            } else {
                stmts.push(format!(
                    "UPDATE {} SET reserved_quantity = reserved_quantity - {} \
                     WHERE id = type::record({}) AND reserved_quantity >= {}",
                    table,
                    qty,
                    sq(&target),
                    qty
                ));
            }
            stmts.push(format!(
                "UPDATE stock_reservation SET status = 'released' WHERE id = type::record({})",
                sq(&rid)
            ));
        }
        if !stmts.is_empty() {
            use crate::db::transaction_multi;
            transaction_multi(stmts).await.map_err(ServerFnError::new)?;
        }
    }

    // Webhook събитие при реална смяна на статуса (ROADMAP 2.2).
    if current.status != status {
        let event = match status.as_str() {
            "paid" => Some("order.paid"),
            "cancelled" => Some("order.cancelled"),
            "done" => Some("order.shipped"),
            _ => None,
        };
        if let Some(ev) = event {
            crate::server::webhooks::emit(ev, &id).await;
        }
        crate::server::guard::log_admin_action(
            &token,
            "order.status",
            &id,
            &format!("{} -> {}", current.status, status),
        )
        .await;
    }

    crate::pages::order_api::load_order(&id)
        .await
        .map_err(ServerFnError::new)?
        .ok_or_else(|| ServerFnError::new("err.order_not_found"))
}

// ---------- Контролен панел ----------

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DashboardStats {
    pub orders_total: i64,
    pub orders_today: i64,
    pub orders_pending: i64,
    /// Приходи от платени/изпълнени поръчки, в стотинки.
    pub revenue_cents: i64,
    pub products_count: i64,
    pub low_stock: Vec<Product>,
    pub recent_orders: Vec<Order>,
    /// Посещения на витрината за последните 30 дни (дневен брояч visit_day).
    pub visits_30d: i64,
    /// Поръчки (без отменените) за последните 30 дни.
    pub orders_30d: i64,
    /// Конверсия в проценти: orders_30d / visits_30d.
    pub conversion_percent: f64,
}

/// Агрегирани показатели за таблото на администратора.
#[server]
pub async fn admin_dashboard(token: String) -> Result<DashboardStats, ServerFnError> {
    use crate::db::query;

    crate::server::guard::require_perm(&token, "dashboard").await?;

    let count = |sql: String| async move {
        query(&sql)
            .await
            .map_err(ServerFnError::new)
            .map(|rows| {
                rows.first()
                    .and_then(|v| v.get("count"))
                    .and_then(|c| c.as_i64())
                    .unwrap_or(0)
            })
    };

    let orders_total = count("SELECT count() FROM orders GROUP ALL".to_string()).await?;
    let orders_pending = count(
        "SELECT count() FROM orders WHERE status = 'pending_payment' GROUP ALL".to_string(),
    )
    .await?;
    let products_count = count("SELECT count() FROM product GROUP ALL".to_string()).await?;

    // Поръчки за днешния ден — по ISO дата (сравнение на низове със
    // същия формат работи коректно).
    let today = crate::models::now_iso_utc();
    let today = today[..10.min(today.len())].to_string();
    let rows = query("SELECT created_at FROM orders")
        .await
        .map_err(ServerFnError::new)?;
    let orders_today = rows
        .iter()
        .filter(|v| {
            v.get("created_at")
                .and_then(|x| x.as_str())
                .map(|s| s.starts_with(&today))
                .unwrap_or(false)
        })
        .count() as i64;

    let revenue_rows = query("SELECT final_cents, status FROM orders")
        .await
        .map_err(ServerFnError::new)?;
    let revenue_cents: i64 = revenue_rows
        .iter()
        .filter(|v| {
            let st = v.get("status").and_then(|x| x.as_str()).unwrap_or("");
            st == "paid" || st == "done"
        })
        .map(|v| v.get("final_cents").and_then(|x| x.as_i64()).unwrap_or(0))
        .sum();

    // Ниски наличности — продукти, при които свободната наличност е под
    // прага (както при бейджа в каталога).
    let product_rows = query("SELECT * FROM product ORDER BY created_at DESC")
        .await
        .map_err(ServerFnError::new)?;
    let low_stock: Vec<Product> = product_rows
        .iter()
        .filter_map(product_from)
        .filter(|p| {
            crate::models::available_stock(p.stock_quantity, p.reserved_quantity)
                <= crate::models::LOW_STOCK_THRESHOLD
        })
        .collect();

    // Последни поръчки — `SELECT *` включва created_at, нужно за ORDER BY.
    let order_rows = query("SELECT * FROM orders ORDER BY created_at DESC LIMIT 5")
        .await
        .map_err(ServerFnError::new)?;
    let recent_orders: Vec<Order> = order_rows
        .iter()
        .filter_map(crate::pages::order_api::order_from_value)
        .collect();

    // Конверсия: посещения на витрината срещу поръчки за 30 дни.
    let visits_30d = query(
        "SELECT math::sum(visits) AS v FROM visit_day \
         WHERE date >= time::format(time::now() - 30d, '%Y-%m-%d') GROUP ALL",
    )
    .await
    .ok()
    .and_then(|r| {
        r.first()
            .and_then(|v| v.get("v"))
            .and_then(|v| v.as_i64())
    })
    .unwrap_or(0)
    .max(0);
    let orders_30d = count(
        "SELECT count() FROM orders WHERE status != 'cancelled' \
         AND created_at >= time::now() - 30d GROUP ALL"
            .to_string(),
    )
    .await?;
    let conversion_percent = if visits_30d > 0 {
        (orders_30d as f64 / visits_30d as f64) * 100.0
    } else {
        0.0
    };

    Ok(DashboardStats {
        orders_total,
        orders_today,
        orders_pending,
        revenue_cents,
        products_count,
        low_stock,
        recent_orders,
        visits_30d,
        orders_30d,
        conversion_percent,
    })
}

/// Настройки на Cloudflare R2 — пазят се в таблица `setting` и се
/// редактират от админ панела (лентата за снимки не е env конфигурация).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct R2Settings {
    pub account_id: String,
    pub access_key_id: String,
    pub secret_access_key: String,
    pub bucket: String,
    pub public_base_url: String,
    /// Празно = https://<account_id>.r2.cloudflarestorage.com
    pub endpoint: String,
}

#[cfg(feature = "server")]
pub async fn load_r2_settings() -> Result<R2Settings, String> {
    use crate::db::query;

    let rows = query("SELECT key, value FROM setting")
        .await
        .map_err(|e| e.to_string())?;
    let mut s = R2Settings::default();
    for v in rows.iter() {
        let key = v.get("key").and_then(|x| x.as_str()).unwrap_or("");
        let val = v.get("value").and_then(|x| x.as_str()).unwrap_or("");
        match key {
            "r2_account_id" => s.account_id = val.to_string(),
            "r2_access_key_id" => s.access_key_id = val.to_string(),
            "r2_secret_access_key" => s.secret_access_key = val.to_string(),
            "r2_bucket" => s.bucket = val.to_string(),
            "r2_public_base_url" => s.public_base_url = val.to_string(),
            "r2_endpoint" => s.endpoint = val.to_string(),
            _ => {}
        }
    }
    Ok(s)
}

#[server]
pub async fn get_r2_settings(token: String) -> Result<R2Settings, ServerFnError> {
    crate::server::guard::require_admin(&token).await?;
    load_r2_settings().await.map_err(ServerFnError::new)
}

#[server]
pub async fn save_r2_settings(
    token: String,
    settings: R2Settings,
) -> Result<R2Settings, ServerFnError> {
    use crate::pages::invoice_api::upsert_setting;

    crate::server::guard::require_admin(&token).await?;

    let filled = [
        &settings.account_id,
        &settings.access_key_id,
        &settings.secret_access_key,
        &settings.bucket,
        &settings.public_base_url,
    ]
    .iter()
    .filter(|v| !v.trim().is_empty())
    .count();
    if filled > 0 && filled < 5 {
        return Err(ServerFnError::new("err.r2_incomplete"));
    }

    let statements = vec![
        upsert_setting("r2_account_id", &settings.account_id),
        upsert_setting("r2_access_key_id", &settings.access_key_id),
        upsert_setting("r2_secret_access_key", &settings.secret_access_key),
        upsert_setting("r2_bucket", &settings.bucket),
        upsert_setting("r2_public_base_url", &settings.public_base_url),
        upsert_setting("r2_endpoint", &settings.endpoint),
    ];
    crate::db::transaction_multi(statements)
        .await
        .map_err(ServerFnError::new)?;
    Ok(settings)
}

/// Настройки на транзакционната поща (SMTP) — от админ панела,
/// пазят се в таблица `setting` (не са env конфигурация).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SmtpSettings {
    pub host: String,
    pub port: String,
    pub user: String,
    pub password: String,
    pub from: String,
}

#[cfg(feature = "server")]
pub async fn load_smtp_settings() -> Result<SmtpSettings, String> {
    use crate::db::query;

    let rows = query("SELECT key, value FROM setting")
        .await
        .map_err(|e| e.to_string())?;
    let mut s = SmtpSettings::default();
    for v in rows.iter() {
        let key = v.get("key").and_then(|x| x.as_str()).unwrap_or("");
        let val = v.get("value").and_then(|x| x.as_str()).unwrap_or("");
        match key {
            "smtp_host" => s.host = val.to_string(),
            "smtp_port" => s.port = val.to_string(),
            "smtp_user" => s.user = val.to_string(),
            "smtp_password" => s.password = val.to_string(),
            "email_from" => s.from = val.to_string(),
            _ => {}
        }
    }
    Ok(s)
}

#[server]
pub async fn get_smtp_settings(token: String) -> Result<SmtpSettings, ServerFnError> {
    crate::server::guard::require_admin(&token).await?;
    load_smtp_settings().await.map_err(ServerFnError::new)
}

#[server]
pub async fn save_smtp_settings(
    token: String,
    settings: SmtpSettings,
) -> Result<SmtpSettings, ServerFnError> {
    use crate::pages::invoice_api::upsert_setting;

    crate::server::guard::require_admin(&token).await?;

    let port = settings.port.trim();
    if !port.is_empty() && port.parse::<u16>().is_err() {
        return Err(ServerFnError::new("err.smtp_port"));
    }

    let statements = vec![
        upsert_setting("smtp_host", &settings.host),
        upsert_setting("smtp_port", &settings.port),
        upsert_setting("smtp_user", &settings.user),
        upsert_setting("smtp_password", &settings.password),
        upsert_setting("email_from", &settings.from),
    ];
    crate::db::transaction_multi(statements)
        .await
        .map_err(ServerFnError::new)?;
    crate::server::guard::log_admin_action(&token, "settings.smtp", "", "").await;
    Ok(settings)
}

/// Изпраща тестово писмо с запазените SMTP настройки.
#[server]
pub async fn smtp_test(token: String, to: String) -> Result<(), ServerFnError> {
    crate::server::guard::require_admin(&token).await?;
    crate::server::notifier::smtp_test(&to)
        .await
        .map_err(ServerFnError::new)
}

/// Качва продуктово изображение в Cloudflare R2 и връща публичния URL.
#[server]
pub async fn upload_product_image(
    token: String,
    file_name: String,
    content_type: String,
    data_base64: String,
) -> Result<String, ServerFnError> {
    use base64::Engine;

    crate::server::guard::require_perm(&token, "catalog").await?;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(data_base64.as_bytes())
        .map_err(|_| ServerFnError::new("err.image_data"))?;
    crate::server::r2::upload_product_image(&file_name, &content_type, &bytes)
        .await
        .map_err(ServerFnError::new)
}

// ---------- Плъгини за куриери ----------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PluginInfo {
    pub id: String,
    pub name: String,
    pub enabled: bool,
}

/// Настройки на плъгина Еконт — се въвеждат в Админ → Настройки и се
/// пазят в таблица `setting`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EcontSettings {
    pub enabled: bool,
    pub test_mode: bool,
    pub username: String,
    pub password: String,
    pub sender_name: String,
    pub sender_city: String,
    pub sender_post_code: String,
    pub sender_address: String,
    pub sender_phone: String,
    pub sender_email: String,
    /// Ако е попълнено, пратките се изпращат от този офис (без адрес).
    pub sender_office_code: String,
    /// Клиентски номер на платец (key word) — задължителен при плащане по договор.
    pub payment_key_word: String,
    pub default_weight: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EcontShipment {
    pub loading_num: String,
    pub pdf_url: String,
    pub total: String,
    pub currency: String,
    pub delivery_date: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EcontStatus {
    pub loading_num: String,
    pub short_status: String,
    pub status_step: String,
    pub expected_day: String,
}

#[cfg(feature = "server")]
pub async fn plugin_enabled(id: &str) -> Result<bool, String> {
    use crate::db::query;
    let rows = query(&format!(
        "SELECT * FROM setting WHERE `key` = {}",
        crate::db_helpers::sq(&format!("plugin_{}_enabled", id))
    ))
    .await
    .map_err(|e| e.to_string())?;
    Ok(rows
        .first()
        .and_then(|v| v.get("value"))
        .and_then(|x| x.as_str())
        .map(|v| v == "1")
        .unwrap_or(false))
}

#[cfg(feature = "server")]
pub async fn load_econt_settings() -> Result<EcontSettings, String> {
    use crate::db::query;
    let rows = query("SELECT key, value FROM setting")
        .await
        .map_err(|e| e.to_string())?;
    let mut s = EcontSettings::default();
    for v in rows.iter() {
        let key = v.get("key").and_then(|x| x.as_str()).unwrap_or("");
        let val = v.get("value").and_then(|x| x.as_str()).unwrap_or("");
        match key {
            "plugin_econt_enabled" => s.enabled = val == "1",
            "plugin_econt_test_mode" => s.test_mode = val == "1",
            "econt_username" => s.username = val.to_string(),
            "econt_password" => s.password = val.to_string(),
            "econt_sender_name" => s.sender_name = val.to_string(),
            "econt_sender_city" => s.sender_city = val.to_string(),
            "econt_sender_post_code" => s.sender_post_code = val.to_string(),
            "econt_sender_address" => s.sender_address = val.to_string(),
            "econt_sender_phone" => s.sender_phone = val.to_string(),
            "econt_sender_email" => s.sender_email = val.to_string(),
            "econt_sender_office_code" => s.sender_office_code = val.to_string(),
            "econt_payment_key_word" => s.payment_key_word = val.to_string(),
            "econt_default_weight" => s.default_weight = val.to_string(),
            _ => {}
        }
    }
    Ok(s)
}

#[server]
pub async fn plugin_catalog(token: String) -> Result<Vec<PluginInfo>, ServerFnError> {
    crate::server::guard::require_admin(&token).await?;
    crate::plugins::list_plugins()
        .await
        .map_err(ServerFnError::new)
}

#[server]
pub async fn get_econt_settings(token: String) -> Result<EcontSettings, ServerFnError> {
    crate::server::guard::require_admin(&token).await?;
    load_econt_settings().await.map_err(ServerFnError::new)
}

#[server]
pub async fn save_econt_settings(
    token: String,
    settings: EcontSettings,
) -> Result<EcontSettings, ServerFnError> {
    use crate::pages::invoice_api::upsert_setting;

    crate::server::guard::require_admin(&token).await?;

    if settings.enabled {
        let office = !settings.sender_office_code.trim().is_empty();
        let mut required: Vec<&String> = vec![
            &settings.username,
            &settings.password,
            &settings.sender_name,
            &settings.sender_phone,
            &settings.sender_email,
        ];
        if !office {
            required.push(&settings.sender_city);
            required.push(&settings.sender_post_code);
            required.push(&settings.sender_address);
        }
        if required.iter().any(|v| v.trim().is_empty()) {
            return Err(ServerFnError::new("err.plugin_incomplete"));
        }
    }

    let flag = if settings.enabled { "1" } else { "0" };
    let test_flag = if settings.test_mode { "1" } else { "0" };
    let weight = if settings.default_weight.trim().is_empty() {
        "1"
    } else {
        settings.default_weight.trim()
    };
    let statements = vec![
        upsert_setting("plugin_econt_enabled", flag),
        upsert_setting("plugin_econt_test_mode", test_flag),
        upsert_setting("econt_username", &settings.username),
        upsert_setting("econt_password", &settings.password),
        upsert_setting("econt_sender_name", &settings.sender_name),
        upsert_setting("econt_sender_city", &settings.sender_city),
        upsert_setting("econt_sender_post_code", &settings.sender_post_code),
        upsert_setting("econt_sender_address", &settings.sender_address),
        upsert_setting("econt_sender_phone", &settings.sender_phone),
        upsert_setting("econt_sender_email", &settings.sender_email),
        upsert_setting("econt_sender_office_code", &settings.sender_office_code),
        upsert_setting("econt_payment_key_word", &settings.payment_key_word),
        upsert_setting("econt_default_weight", weight),
    ];
    crate::db::transaction_multi(statements)
        .await
        .map_err(ServerFnError::new)?;
    Ok(settings)
}

#[server]
pub async fn econt_test(token: String) -> Result<String, ServerFnError> {
    crate::server::guard::require_admin(&token).await?;
    let settings = load_econt_settings()
        .await
        .map_err(ServerFnError::new)?;
    if settings.username.trim().is_empty() || settings.password.trim().is_empty() {
        return Err(ServerFnError::new("err.plugin_not_configured"));
    }
    crate::plugins::econt::test_connection(&settings)
        .await
        .map_err(ServerFnError::new)
}

#[server]
pub async fn econt_create_shipment(
    token: String,
    order_id: String,
) -> Result<EcontShipment, ServerFnError> {
    use crate::db_helpers::sq;

    crate::server::guard::require_perm(&token, "orders").await?;
    let settings = load_econt_settings()
        .await
        .map_err(ServerFnError::new)?;
    if !settings.enabled {
        return Err(ServerFnError::new("err.plugin_not_enabled"));
    }
    if settings.username.trim().is_empty() || settings.password.trim().is_empty() {
        return Err(ServerFnError::new("err.plugin_not_configured"));
    }
    let order = crate::pages::order_api::load_order(&order_id)
        .await
        .map_err(ServerFnError::new)?
        .ok_or_else(|| ServerFnError::new("err.order_not_found"))?;
    let shipment = crate::plugins::econt::create_shipment(&settings, &order)
        .await
        .map_err(ServerFnError::new)?;
    crate::db::query(&format!(
        "UPDATE orders SET shipping_carrier = 'econt', shipping_num = {}, shipping_pdf = {} \
         WHERE id = type::record({})",
        sq(&shipment.loading_num),
        sq(&shipment.pdf_url),
        sq(&order_id)
    ))
    .await
    .map_err(ServerFnError::new)?;
    crate::server::webhooks::emit("order.shipped", &order_id).await;
    crate::server::notifier::push_order_event(
        &order.user_id,
        crate::models::EVENT_ORDER_SHIPPED,
        serde_json::json!({
            "code": order.code.clone(),
            "phone": order.address.as_ref().map(|a| a.phone.clone()).unwrap_or_default(),
        }),
    )
    .await;
    Ok(shipment)
}

#[server]
pub async fn econt_track(token: String, order_id: String) -> Result<EcontStatus, ServerFnError> {
    crate::server::guard::require_perm(&token, "orders").await?;
    let settings = load_econt_settings()
        .await
        .map_err(ServerFnError::new)?;
    let order = crate::pages::order_api::load_order(&order_id)
        .await
        .map_err(ServerFnError::new)?
        .ok_or_else(|| ServerFnError::new("err.order_not_found"))?;
    let num = order
        .shipping_num
        .clone()
        .filter(|n| !n.is_empty())
        .ok_or_else(|| ServerFnError::new("err.econt_not_created"))?;
    crate::plugins::econt::track(&settings, &num)
        .await
        .map_err(ServerFnError::new)
}

#[server]
pub async fn econt_cancel_shipment(token: String, order_id: String) -> Result<(), ServerFnError> {
    crate::server::guard::require_perm(&token, "orders").await?;
    let settings = load_econt_settings()
        .await
        .map_err(ServerFnError::new)?;
    if !settings.enabled {
        return Err(ServerFnError::new("err.plugin_not_enabled"));
    }
    let order = crate::pages::order_api::load_order(&order_id)
        .await
        .map_err(ServerFnError::new)?
        .ok_or_else(|| ServerFnError::new("err.order_not_found"))?;
    let num = order
        .shipping_num
        .clone()
        .filter(|n| !n.is_empty())
        .ok_or_else(|| ServerFnError::new("err.econt_not_created"))?;
    crate::plugins::econt::cancel(&settings, &num)
        .await
        .map_err(ServerFnError::new)?;
    crate::db::query(&format!(
        "UPDATE orders SET shipping_num = NONE, shipping_pdf = NONE, shipping_carrier = NONE \
         WHERE id = type::record({})",
        crate::db_helpers::sq(&order_id)
    ))
    .await
    .map_err(ServerFnError::new)?;
    Ok(())
}

// ---------- Плъгин Speedy ----------

/// Настройки на плъгина Speedy — Админ → Настройки, база (`setting`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SpeedySettings {
    pub enabled: bool,
    pub username: String,
    pub password: String,
    /// Код на услуга (serviceId) за товарителниците.
    pub service_id: String,
    pub sender_name: String,
    pub sender_phone: String,
    pub sender_email: String,
    pub sender_city: String,
    pub sender_post_code: String,
    pub sender_address: String,
    /// Офис за отдалечане (dropoffOfficeId) — по избор.
    pub sender_office_id: String,
    pub default_weight: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SpeedyShipment {
    pub shipment_id: String,
    pub parcel_id: String,
    pub total: String,
    pub currency: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SpeedyStatus {
    pub parcel_id: String,
    pub description: String,
    pub place: String,
    pub datetime: String,
}

#[cfg(feature = "server")]
pub async fn load_speedy_settings() -> Result<SpeedySettings, String> {
    use crate::db::query;
    let rows = query("SELECT key, value FROM setting")
        .await
        .map_err(|e| e.to_string())?;
    let mut s = SpeedySettings::default();
    for v in rows.iter() {
        let key = v.get("key").and_then(|x| x.as_str()).unwrap_or("");
        let val = v.get("value").and_then(|x| x.as_str()).unwrap_or("");
        match key {
            "plugin_speedy_enabled" => s.enabled = val == "1",
            "speedy_username" => s.username = val.to_string(),
            "speedy_password" => s.password = val.to_string(),
            "speedy_service_id" => s.service_id = val.to_string(),
            "speedy_sender_name" => s.sender_name = val.to_string(),
            "speedy_sender_phone" => s.sender_phone = val.to_string(),
            "speedy_sender_email" => s.sender_email = val.to_string(),
            "speedy_sender_city" => s.sender_city = val.to_string(),
            "speedy_sender_post_code" => s.sender_post_code = val.to_string(),
            "speedy_sender_address" => s.sender_address = val.to_string(),
            "speedy_sender_office_id" => s.sender_office_id = val.to_string(),
            "speedy_default_weight" => s.default_weight = val.to_string(),
            _ => {}
        }
    }
    Ok(s)
}

#[server]
pub async fn get_speedy_settings(token: String) -> Result<SpeedySettings, ServerFnError> {
    crate::server::guard::require_admin(&token).await?;
    load_speedy_settings().await.map_err(ServerFnError::new)
}

#[server]
pub async fn save_speedy_settings(
    token: String,
    settings: SpeedySettings,
) -> Result<SpeedySettings, ServerFnError> {
    use crate::pages::invoice_api::upsert_setting;
    crate::server::guard::require_admin(&token).await?;

    if settings.enabled {
        let office = !settings.sender_office_id.trim().is_empty();
        let mut required: Vec<&String> = vec![
            &settings.username,
            &settings.password,
            &settings.service_id,
            &settings.sender_name,
            &settings.sender_phone,
            &settings.sender_email,
        ];
        if !office {
            required.push(&settings.sender_city);
            required.push(&settings.sender_post_code);
            required.push(&settings.sender_address);
        }
        if required.iter().any(|v| v.trim().is_empty()) {
            return Err(ServerFnError::new("err.plugin_incomplete"));
        }
        if settings.service_id.trim().parse::<i64>().is_err() {
            return Err(ServerFnError::new("err.speedy_service"));
        }
    }

    let flag = if settings.enabled { "1" } else { "0" };
    let weight = if settings.default_weight.trim().is_empty() {
        "1"
    } else {
        settings.default_weight.trim()
    };
    let statements = vec![
        upsert_setting("plugin_speedy_enabled", flag),
        upsert_setting("speedy_username", &settings.username),
        upsert_setting("speedy_password", &settings.password),
        upsert_setting("speedy_service_id", &settings.service_id),
        upsert_setting("speedy_sender_name", &settings.sender_name),
        upsert_setting("speedy_sender_phone", &settings.sender_phone),
        upsert_setting("speedy_sender_email", &settings.sender_email),
        upsert_setting("speedy_sender_city", &settings.sender_city),
        upsert_setting("speedy_sender_post_code", &settings.sender_post_code),
        upsert_setting("speedy_sender_address", &settings.sender_address),
        upsert_setting("speedy_sender_office_id", &settings.sender_office_id),
        upsert_setting("speedy_default_weight", weight),
    ];
    crate::db::transaction_multi(statements)
        .await
        .map_err(ServerFnError::new)?;
    Ok(settings)
}

#[server]
pub async fn speedy_test(token: String) -> Result<String, ServerFnError> {
    crate::server::guard::require_admin(&token).await?;
    let settings = load_speedy_settings().await.map_err(ServerFnError::new)?;
    if settings.username.trim().is_empty() || settings.password.trim().is_empty() {
        return Err(ServerFnError::new("err.plugin_not_configured"));
    }
    crate::plugins::speedy::test_connection(&settings)
        .await
        .map_err(ServerFnError::new)
}

#[server]
pub async fn speedy_create_shipment(
    token: String,
    order_id: String,
) -> Result<SpeedyShipment, ServerFnError> {
    use crate::db_helpers::sq;
    crate::server::guard::require_perm(&token, "orders").await?;
    let settings = load_speedy_settings().await.map_err(ServerFnError::new)?;
    if !settings.enabled {
        return Err(ServerFnError::new("err.plugin_not_enabled"));
    }
    if settings.username.trim().is_empty() || settings.password.trim().is_empty() {
        return Err(ServerFnError::new("err.plugin_not_configured"));
    }
    let order = crate::pages::order_api::load_order(&order_id)
        .await
        .map_err(ServerFnError::new)?
        .ok_or_else(|| ServerFnError::new("err.order_not_found"))?;
    let shipment = crate::plugins::speedy::create_shipment(&settings, &order)
        .await
        .map_err(ServerFnError::new)?;
    crate::db::query(&format!(
        "UPDATE orders SET shipping_carrier = 'speedy', shipping_num = {}, \
         shipping_parcel_id = {}, shipping_pdf = {} WHERE id = type::record({})",
        sq(&shipment.shipment_id),
        sq(&shipment.parcel_id),
        sq(&shipment.shipment_id),
        sq(&order_id)
    ))
    .await
    .map_err(ServerFnError::new)?;
    crate::server::webhooks::emit("order.shipped", &order_id).await;
    crate::server::notifier::push_order_event(
        &order.user_id,
        crate::models::EVENT_ORDER_SHIPPED,
        serde_json::json!({
            "code": order.code.clone(),
            "phone": order.address.as_ref().map(|a| a.phone.clone()).unwrap_or_default(),
        }),
    )
    .await;
    Ok(shipment)
}

#[server]
pub async fn speedy_track(token: String, order_id: String) -> Result<SpeedyStatus, ServerFnError> {
    crate::server::guard::require_perm(&token, "orders").await?;
    let settings = load_speedy_settings().await.map_err(ServerFnError::new)?;
    let order = crate::pages::order_api::load_order(&order_id)
        .await
        .map_err(ServerFnError::new)?
        .ok_or_else(|| ServerFnError::new("err.order_not_found"))?;
    let parcel_id = order
        .shipping_parcel_id
        .clone()
        .filter(|v| !v.is_empty())
        .or_else(|| order.shipping_num.clone())
        .ok_or_else(|| ServerFnError::new("err.speedy_not_created"))?;
    crate::plugins::speedy::track(&settings, &parcel_id)
        .await
        .map_err(ServerFnError::new)
}

#[server]
pub async fn speedy_cancel_shipment(token: String, order_id: String) -> Result<(), ServerFnError> {
    use crate::db_helpers::sq;
    crate::server::guard::require_perm(&token, "orders").await?;
    let settings = load_speedy_settings().await.map_err(ServerFnError::new)?;
    if !settings.enabled {
        return Err(ServerFnError::new("err.plugin_not_enabled"));
    }
    let order = crate::pages::order_api::load_order(&order_id)
        .await
        .map_err(ServerFnError::new)?
        .ok_or_else(|| ServerFnError::new("err.order_not_found"))?;
    let shipment_id = order
        .shipping_num
        .clone()
        .ok_or_else(|| ServerFnError::new("err.speedy_not_created"))?;
    crate::plugins::speedy::cancel(&settings, &shipment_id)
        .await
        .map_err(ServerFnError::new)?;
    crate::db::query(&format!(
        "UPDATE orders SET shipping_num = NONE, shipping_parcel_id = NONE, \
         shipping_pdf = NONE, shipping_carrier = NONE WHERE id = type::record({})",
        sq(&order_id)
    ))
    .await
    .map_err(ServerFnError::new)?;
    Ok(())
}

// ---------- Плъгин BoxNow ----------

/// Настройки на плъгина BoxNow — Админ → Настройки, база (`setting`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BoxNowSettings {
    pub enabled: bool,
    /// true = stage ( sandbox ), false = production.
    pub test_mode: bool,
    pub client_id: String,
    pub client_secret: String,
    /// Склад/точка за вземане (locationId от /origins).
    pub origin_location_id: String,
    /// Шкаф за доставка (locationId от /destinations).
    pub destination_location_id: String,
    pub sender_name: String,
    pub sender_phone: String,
    pub sender_email: String,
    pub default_weight: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BoxNowShipment {
    pub reference_number: String,
    pub parcel_id: String,
}

#[cfg(feature = "server")]
pub async fn load_boxnow_settings() -> Result<BoxNowSettings, String> {
    use crate::db::query;
    let rows = query("SELECT key, value FROM setting")
        .await
        .map_err(|e| e.to_string())?;
    let mut s = BoxNowSettings::default();
    for v in rows.iter() {
        let key = v.get("key").and_then(|x| x.as_str()).unwrap_or("");
        let val = v.get("value").and_then(|x| x.as_str()).unwrap_or("");
        match key {
            "plugin_boxnow_enabled" => s.enabled = val == "1",
            "plugin_boxnow_test_mode" => s.test_mode = val == "1",
            "boxnow_client_id" => s.client_id = val.to_string(),
            "boxnow_client_secret" => s.client_secret = val.to_string(),
            "boxnow_origin_location_id" => s.origin_location_id = val.to_string(),
            "boxnow_destination_location_id" => s.destination_location_id = val.to_string(),
            "boxnow_sender_name" => s.sender_name = val.to_string(),
            "boxnow_sender_phone" => s.sender_phone = val.to_string(),
            "boxnow_sender_email" => s.sender_email = val.to_string(),
            "boxnow_default_weight" => s.default_weight = val.to_string(),
            _ => {}
        }
    }
    Ok(s)
}

#[server]
pub async fn get_boxnow_settings(token: String) -> Result<BoxNowSettings, ServerFnError> {
    crate::server::guard::require_admin(&token).await?;
    load_boxnow_settings().await.map_err(ServerFnError::new)
}

#[server]
pub async fn save_boxnow_settings(
    token: String,
    settings: BoxNowSettings,
) -> Result<BoxNowSettings, ServerFnError> {
    use crate::pages::invoice_api::upsert_setting;
    crate::server::guard::require_admin(&token).await?;

    if settings.enabled {
        let required = [
            &settings.client_id,
            &settings.client_secret,
            &settings.origin_location_id,
            &settings.destination_location_id,
            &settings.sender_name,
            &settings.sender_phone,
            &settings.sender_email,
        ];
        if required.iter().any(|v| v.trim().is_empty()) {
            return Err(ServerFnError::new("err.plugin_incomplete"));
        }
    }

    let flag = if settings.enabled { "1" } else { "0" };
    let test_flag = if settings.test_mode { "1" } else { "0" };
    let weight = if settings.default_weight.trim().is_empty() {
        "1"
    } else {
        settings.default_weight.trim()
    };
    let statements = vec![
        upsert_setting("plugin_boxnow_enabled", flag),
        upsert_setting("plugin_boxnow_test_mode", test_flag),
        upsert_setting("boxnow_client_id", &settings.client_id),
        upsert_setting("boxnow_client_secret", &settings.client_secret),
        upsert_setting("boxnow_origin_location_id", &settings.origin_location_id),
        upsert_setting("boxnow_destination_location_id", &settings.destination_location_id),
        upsert_setting("boxnow_sender_name", &settings.sender_name),
        upsert_setting("boxnow_sender_phone", &settings.sender_phone),
        upsert_setting("boxnow_sender_email", &settings.sender_email),
        upsert_setting("boxnow_default_weight", weight),
    ];
    crate::db::transaction_multi(statements)
        .await
        .map_err(ServerFnError::new)?;
    Ok(settings)
}

#[server]
pub async fn boxnow_test(token: String) -> Result<String, ServerFnError> {
    crate::server::guard::require_admin(&token).await?;
    let settings = load_boxnow_settings().await.map_err(ServerFnError::new)?;
    if settings.client_id.trim().is_empty() || settings.client_secret.trim().is_empty() {
        return Err(ServerFnError::new("err.plugin_not_configured"));
    }
    crate::plugins::boxnow::test_connection(&settings)
        .await
        .map_err(ServerFnError::new)
}

#[server]
pub async fn boxnow_create_shipment(
    token: String,
    order_id: String,
) -> Result<BoxNowShipment, ServerFnError> {
    use crate::db_helpers::sq;
    crate::server::guard::require_perm(&token, "orders").await?;
    let settings = load_boxnow_settings().await.map_err(ServerFnError::new)?;
    if !settings.enabled {
        return Err(ServerFnError::new("err.plugin_not_enabled"));
    }
    if settings.client_id.trim().is_empty() || settings.client_secret.trim().is_empty() {
        return Err(ServerFnError::new("err.plugin_not_configured"));
    }
    let order = crate::pages::order_api::load_order(&order_id)
        .await
        .map_err(ServerFnError::new)?
        .ok_or_else(|| ServerFnError::new("err.order_not_found"))?;
    let shipment = crate::plugins::boxnow::create_shipment(&settings, &order)
        .await
        .map_err(ServerFnError::new)?;
    crate::db::query(&format!(
        "UPDATE orders SET shipping_carrier = 'boxnow', shipping_num = {}, \
         shipping_parcel_id = {} WHERE id = type::record({})",
        sq(&shipment.reference_number),
        sq(&shipment.parcel_id),
        sq(&order_id)
    ))
    .await
    .map_err(ServerFnError::new)?;
    crate::server::webhooks::emit("order.shipped", &order_id).await;
    crate::server::notifier::push_order_event(
        &order.user_id,
        crate::models::EVENT_ORDER_SHIPPED,
        serde_json::json!({
            "code": order.code.clone(),
            "phone": order.address.as_ref().map(|a| a.phone.clone()).unwrap_or_default(),
        }),
    )
    .await;
    Ok(shipment)
}

#[server]
pub async fn boxnow_cancel_shipment(token: String, order_id: String) -> Result<(), ServerFnError> {
    use crate::db_helpers::sq;
    crate::server::guard::require_perm(&token, "orders").await?;
    let settings = load_boxnow_settings().await.map_err(ServerFnError::new)?;
    if !settings.enabled {
        return Err(ServerFnError::new("err.plugin_not_enabled"));
    }
    let order = crate::pages::order_api::load_order(&order_id)
        .await
        .map_err(ServerFnError::new)?
        .ok_or_else(|| ServerFnError::new("err.order_not_found"))?;
    let parcel_id = order
        .shipping_parcel_id
        .clone()
        .filter(|v| !v.is_empty())
        .ok_or_else(|| ServerFnError::new("err.boxnow_not_created"))?;
    crate::plugins::boxnow::cancel(&settings, &parcel_id)
        .await
        .map_err(ServerFnError::new)?;
    crate::db::query(&format!(
        "UPDATE orders SET shipping_num = NONE, shipping_parcel_id = NONE, \
         shipping_pdf = NONE, shipping_carrier = NONE WHERE id = type::record({})",
        sq(&order_id)
    ))
    .await
    .map_err(ServerFnError::new)?;
    Ok(())
}

// ---------- Плъгин OSS (ДДС в ЕС) ----------

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ViesResult {
    pub valid: bool,
    pub name: String,
    pub address: String,
    pub country: String,
    pub number: String,
    pub date: String,
}

/// Рекапитулация на нулевите ДДС продажби по държави — за ръчната
/// OSS справка-декларация в НАП.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct OssRow {
    pub country: String,
    pub orders: i64,
    pub net_cents: i64,
    pub vat_cents: i64,
    pub gross_cents: i64,
}

#[server]
pub async fn save_oss_settings(token: String, enabled: bool) -> Result<bool, ServerFnError> {
    use crate::pages::invoice_api::upsert_setting;
    crate::server::guard::require_admin(&token).await?;
    let value = if enabled { "1" } else { "0" };
    crate::db::transaction_multi(vec![upsert_setting("plugin_oss_enabled", value)])
        .await
        .map_err(ServerFnError::new)?;
    Ok(enabled)
}

#[server]
pub async fn oss_report(token: String, year: i64) -> Result<Vec<OssRow>, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    crate::server::guard::require_admin(&token).await?;
    let rows = query(&format!(
        "SELECT buyer_country, count() AS orders, math::sum(total_net_cents) AS net_cents, \
         math::sum(total_vat_cents) AS vat_cents, math::sum(total_gross_cents) AS gross_cents \
         FROM invoice WHERE string::starts_with(date, {}) AND buyer_country != 'BG' \
         AND buyer_country != '' GROUP BY buyer_country ORDER BY buyer_country",
        sq(&year.to_string())
    ))
    .await
    .map_err(ServerFnError::new)?;

    Ok(rows
        .iter()
        .map(|v| OssRow {
            country: v
                .get("buyer_country")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string(),
            orders: v.get("orders").and_then(|x| x.as_i64()).unwrap_or(0),
            net_cents: money_value(v, "net_cents"),
            vat_cents: money_value(v, "vat_cents"),
            gross_cents: money_value(v, "gross_cents"),
        })
        .filter(|r| !r.country.is_empty())
        .collect())
}

#[cfg(feature = "server")]
fn money_value(v: &serde_json::Value, key: &str) -> i64 {
    v.get(key)
        .and_then(|x| x.as_i64())
        .or_else(|| v.get(key).and_then(|x| x.as_f64().map(|f| f.round() as i64)))
        .unwrap_or(0)
}

#[server]
pub async fn get_oss_settings(token: String) -> Result<bool, ServerFnError> {
    crate::server::guard::require_admin(&token).await?;
    plugin_enabled("oss").await.map_err(ServerFnError::new)
}

// ---------- Плъгини за плащане ----------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PaymentPluginInfo {
    pub id: String,
    pub name: String,
    pub enabled: bool,
}

/// Как клиентът плати: пренасочване към URL или авто-форма.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PaymentSession {
    pub url: Option<String>,
    pub form_action: Option<String>,
    pub form_fields: Vec<(String, String)>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PayseraSettings {
    pub enabled: bool,
    pub test_mode: bool,
    pub project_id: String,
    pub project_password: String,
    /// Публичен адрес на магазина (VPS/IP) за callback и accept/cancel URL.
    pub public_base_url: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AirwallexSettings {
    pub enabled: bool,
    pub test_mode: bool,
    pub api_key: String,
    pub client_id: String,
}

#[cfg(feature = "server")]
pub async fn load_paysera_settings() -> Result<PayseraSettings, String> {
    use crate::db::query;
    let rows = query("SELECT key, value FROM setting")
        .await
        .map_err(|e| e.to_string())?;
    let mut s = PayseraSettings::default();
    for v in rows.iter() {
        let key = v.get("key").and_then(|x| x.as_str()).unwrap_or("");
        let val = v.get("value").and_then(|x| x.as_str()).unwrap_or("");
        match key {
            "plugin_paysera_enabled" => s.enabled = val == "1",
            "plugin_paysera_test_mode" => s.test_mode = val == "1",
            "paysera_project_id" => s.project_id = val.to_string(),
            "paysera_project_password" => s.project_password = val.to_string(),
            "paysera_public_base_url" => s.public_base_url = val.to_string(),
            _ => {}
        }
    }
    Ok(s)
}

#[cfg(feature = "server")]
pub async fn load_airwallex_settings() -> Result<AirwallexSettings, String> {
    use crate::db::query;
    let rows = query("SELECT key, value FROM setting")
        .await
        .map_err(|e| e.to_string())?;
    let mut s = AirwallexSettings::default();
    for v in rows.iter() {
        let key = v.get("key").and_then(|x| x.as_str()).unwrap_or("");
        let val = v.get("value").and_then(|x| x.as_str()).unwrap_or("");
        match key {
            "plugin_airwallex_enabled" => s.enabled = val == "1",
            "plugin_airwallex_test_mode" => s.test_mode = val == "1",
            "airwallex_api_key" => s.api_key = val.to_string(),
            "airwallex_client_id" => s.client_id = val.to_string(),
            _ => {}
        }
    }
    Ok(s)
}

#[server]
pub async fn payment_providers() -> Result<Vec<PaymentPluginInfo>, ServerFnError> {
    crate::payments::list().await.map_err(ServerFnError::new)
}

#[server]
pub async fn get_paysera_settings(token: String) -> Result<PayseraSettings, ServerFnError> {
    crate::server::guard::require_admin(&token).await?;
    load_paysera_settings().await.map_err(ServerFnError::new)
}

#[server]
pub async fn save_paysera_settings(
    token: String,
    settings: PayseraSettings,
) -> Result<PayseraSettings, ServerFnError> {
    use crate::pages::invoice_api::upsert_setting;
    crate::server::guard::require_admin(&token).await?;
    if settings.enabled
        && (settings.project_id.trim().is_empty() || settings.project_password.trim().is_empty())
    {
        return Err(ServerFnError::new("err.plugin_incomplete"));
    }
    let flag = if settings.enabled { "1" } else { "0" };
    let test_flag = if settings.test_mode { "1" } else { "0" };
    let statements = vec![
        upsert_setting("plugin_paysera_enabled", flag),
        upsert_setting("plugin_paysera_test_mode", test_flag),
        upsert_setting("paysera_project_id", &settings.project_id),
        upsert_setting("paysera_project_password", &settings.project_password),
        upsert_setting("paysera_public_base_url", &settings.public_base_url),
    ];
    crate::db::transaction_multi(statements)
        .await
        .map_err(ServerFnError::new)?;
    Ok(settings)
}

#[server]
pub async fn get_airwallex_settings(token: String) -> Result<AirwallexSettings, ServerFnError> {
    crate::server::guard::require_admin(&token).await?;
    load_airwallex_settings().await.map_err(ServerFnError::new)
}

#[server]
pub async fn save_airwallex_settings(
    token: String,
    settings: AirwallexSettings,
) -> Result<AirwallexSettings, ServerFnError> {
    use crate::pages::invoice_api::upsert_setting;
    crate::server::guard::require_admin(&token).await?;
    if settings.enabled
        && (settings.api_key.trim().is_empty() || settings.client_id.trim().is_empty())
    {
        return Err(ServerFnError::new("err.plugin_incomplete"));
    }
    let flag = if settings.enabled { "1" } else { "0" };
    let test_flag = if settings.test_mode { "1" } else { "0" };
    let statements = vec![
        upsert_setting("plugin_airwallex_enabled", flag),
        upsert_setting("plugin_airwallex_test_mode", test_flag),
        upsert_setting("airwallex_api_key", &settings.api_key),
        upsert_setting("airwallex_client_id", &settings.client_id),
    ];
    crate::db::transaction_multi(statements)
        .await
        .map_err(ServerFnError::new)?;
    Ok(settings)
}

#[server]
pub async fn save_stripe_enabled(
    token: String,
    enabled: bool,
) -> Result<bool, ServerFnError> {
    use crate::pages::invoice_api::upsert_setting;
    crate::server::guard::require_admin(&token).await?;
    let value = if enabled { "1" } else { "0" };
    crate::db::transaction_multi(vec![upsert_setting("plugin_stripe_enabled", value)])
        .await
        .map_err(ServerFnError::new)?;
    Ok(enabled)
}

/// Създава сесия при избрания доставчик и връща URL за пренасочване.
#[server]
pub async fn create_payment_session(
    token: String,
    order_id: String,
    provider: String,
) -> Result<PaymentSession, ServerFnError> {
    let user = crate::server::guard::require_user(&token).await?;
    let order = crate::pages::order_api::load_order(&order_id)
        .await
        .map_err(ServerFnError::new)?
        .ok_or_else(|| ServerFnError::new("err.order_not_found"))?;
    if order.user_id != user.id.clone().unwrap_or_default() {
        return Err(ServerFnError::new("err.forbidden"));
    }
    if order.status == crate::models::ORDER_STATUS_PAID {
        return Err(ServerFnError::new("err.already_paid"));
    }
    crate::payments::create_session(&provider, &order)
        .await
        .map_err(ServerFnError::new)
}

#[server]
pub async fn get_stripe_enabled(token: String) -> Result<bool, ServerFnError> {
    crate::server::guard::require_admin(&token).await?;
    plugin_enabled("stripe").await.map_err(ServerFnError::new)
}

// ---------- AI плъгин (SEO и преводи) ----------

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AiSettings {
    /// mistral | longcat
    pub provider: String,
    pub api_key: String,
    pub model: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SeoResult {
    pub title: String,
    pub description: String,
    pub keywords: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Translation {
    pub name: String,
    pub description: String,
}

#[cfg(feature = "server")]
pub async fn load_ai_settings() -> Result<AiSettings, String> {
    use crate::db::query;
    let rows = query("SELECT key, value FROM setting")
        .await
        .map_err(|e| e.to_string())?;
    let mut s = AiSettings {
        provider: "mistral".to_string(),
        ..Default::default()
    };
    for v in rows.iter() {
        let key = v.get("key").and_then(|x| x.as_str()).unwrap_or("");
        let val = v.get("value").and_then(|x| x.as_str()).unwrap_or("");
        match key {
            "ai_provider" => {
                if val == "longcat" {
                    s.provider = "longcat".to_string()
                } else if val == "mistral" {
                    s.provider = "mistral".to_string()
                }
            }
            "ai_api_key" => s.api_key = val.to_string(),
            "ai_model" => s.model = val.to_string(),
            _ => {}
        }
    }
    Ok(s)
}

#[server]
pub async fn get_ai_settings(token: String) -> Result<AiSettings, ServerFnError> {
    crate::server::guard::require_admin(&token).await?;
    load_ai_settings().await.map_err(ServerFnError::new)
}

#[server]
pub async fn save_ai_settings(
    token: String,
    settings: AiSettings,
) -> Result<AiSettings, ServerFnError> {
    use crate::pages::invoice_api::upsert_setting;
    crate::server::guard::require_admin(&token).await?;
    let provider = if settings.provider.trim() == "longcat" {
        "longcat"
    } else {
        "mistral"
    };
    let statements = vec![
        upsert_setting("ai_provider", provider),
        upsert_setting("ai_api_key", &settings.api_key),
        upsert_setting("ai_model", &settings.model),
    ];
    crate::db::transaction_multi(statements)
        .await
        .map_err(ServerFnError::new)?;
    Ok(settings)
}

#[server]
pub async fn ai_test(token: String) -> Result<String, ServerFnError> {
    crate::server::guard::require_admin(&token).await?;
    let settings = load_ai_settings().await.map_err(ServerFnError::new)?;
    crate::ai::test_key(&settings)
        .await
        .map_err(ServerFnError::new)
}

#[server]
pub async fn ai_generate_seo(
    token: String,
    product_id: String,
    lang: String,
) -> Result<SeoResult, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::{sq, sq_opt};

    crate::server::guard::require_admin(&token).await?;
    let settings = load_ai_settings().await.map_err(ServerFnError::new)?;
    let rows = query(&format!(
        "SELECT * FROM product WHERE id = type::record({}) LIMIT 1",
        sq(&product_id)
    ))
    .await
    .map_err(ServerFnError::new)?;
    let product = rows
        .first()
        .and_then(|v| crate::models::Product::from_value(v, None))
        .ok_or_else(|| ServerFnError::new("err.product_not_found"))?;
    let locale = if lang == "en" {
        crate::i18n::Locale::En
    } else {
        crate::i18n::Locale::Bg
    };
    let category = product
        .category
        .as_ref()
        .map(|c| c.name.clone())
        .unwrap_or_default();
    let seo = crate::ai::generate_seo(
        &settings,
        if lang == "en" { "EN" } else { "BG" },
        product.name_for(locale),
        product.description_for(locale),
        &category,
    )
    .await
    .map_err(ServerFnError::new)?;

    let mut sets: Vec<String> = Vec::new();
    let title_key = if lang == "en" { "seo_title_en" } else { "seo_title_bg" };
    let desc_key = if lang == "en" { "seo_desc_en" } else { "seo_desc_bg" };
    let kw_key = if lang == "en" { "seo_keywords_en" } else { "seo_keywords_bg" };
    sets.push(format!("{} = {}", title_key, sq(&seo.title)));
    sets.push(format!("{} = {}", desc_key, sq(&seo.description)));
    sets.push(format!("{} = {}", kw_key, sq(&seo.keywords)));
    query(&format!(
        "UPDATE product SET {} WHERE id = type::record({})",
        sets.join(", "),
        sq(&product_id)
    ))
    .await
    .map_err(|_| ServerFnError::new("err.generic"))?;
    Ok(seo)
}

#[server]
pub async fn ai_translate_product(
    token: String,
    product_id: String,
    to_lang: String,
) -> Result<Translation, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    crate::server::guard::require_admin(&token).await?;
    let settings = load_ai_settings().await.map_err(ServerFnError::new)?;
    let rows = query(&format!(
        "SELECT * FROM product WHERE id = type::record({}) LIMIT 1",
        sq(&product_id)
    ))
    .await
    .map_err(ServerFnError::new)?;
    let product = rows
        .first()
        .and_then(|v| crate::models::Product::from_value(v, None))
        .ok_or_else(|| ServerFnError::new("err.product_not_found"))?;

    // Източник е другият език; ако липсва — пада на основния.
    let (source_name, source_desc) = if to_lang == "en" {
        (
            product
                .name_en
                .clone()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| product.name.clone()),
            product
                .description_en
                .clone()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| product.description.clone()),
        )
    } else {
        (product.name.clone(), product.description.clone())
    };
    let (translated_name, translated_desc) = crate::ai::translate(
        &settings,
        if to_lang == "en" { "EN" } else { "BG" },
        &source_name,
        &source_desc,
    )
    .await
    .map_err(ServerFnError::new)?;

    let sets = if to_lang == "en" {
        format!(
            "name_en = {}, description_en = {}",
            sq(&translated_name),
            sq(&translated_desc)
        )
    } else {
        format!(
            "name = {}, description = {}",
            sq(&translated_name),
            sq(&translated_desc)
        )
    };
    query(&format!(
        "UPDATE product SET {} WHERE id = type::record({})",
        sets,
        sq(&product_id)
    ))
    .await
    .map_err(|_| ServerFnError::new("err.generic"))?;
    Ok(Translation {
        name: translated_name,
        description: translated_desc,
    })
}

/// Извлича структурирани данни от етикет/спецификация (снимка или PDF).
#[server]
pub async fn ai_extract_label(
    token: String,
    kind: String,
    lang: String,
    file_name: String,
    content_type: String,
    data_base64: String,
) -> Result<String, ServerFnError> {
    crate::server::guard::require_admin(&token).await?;
    let settings = load_ai_settings().await.map_err(ServerFnError::new)?;
    crate::ai::extract::extract(
        &settings,
        crate::ai::extract::ExtractionRequest {
            kind,
            lang,
            file_name,
            content_type,
            data_base64,
        },
    )
    .await
    .map_err(ServerFnError::new)
}

// ---------- Клиенти (админ) ----------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct CustomerRow {
    pub id: String,
    pub email: String,
    pub name: Option<String>,
    pub role: String,
    pub is_active: bool,
    pub must_change_password: bool,
    pub orders_count: i64,
    pub spent_cents: i64,
    pub last_order_at: Option<String>,
    /// Бележка на администратора за клиента.
    pub admin_note: Option<String>,
}

/// Кратък ред за поръчка в профила на клиента (админ екран „Клиенти“).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct CustomerOrderRow {
    pub id: String,
    pub code: String,
    pub status: String,
    pub final_cents: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct CustomersList {
    pub items: Vec<CustomerRow>,
    pub pagination: crate::models::Pagination,
}

/// Списък клиенти с агрегирана история на поръчките (платени/изпълнени).
#[server]
pub async fn admin_list_customers(
    token: String,
    search: Option<String>,
    page: i64,
    limit: i64,
) -> Result<CustomersList, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    crate::server::guard::require_perm(&token, "customers").await?;

    let mut clauses: Vec<String> = Vec::new();
    if let Some(s) = search.as_deref().filter(|s| !s.trim().is_empty()) {
        let q = sq(&s.trim().to_lowercase());
        clauses.push(format!(
            "(string::lowercase(email) CONTAINS {} OR string::lowercase(name) CONTAINS {})",
            q, q
        ));
    }
    let where_sql = if clauses.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", clauses.join(" AND "))
    };

    let count_rows = query(&format!("SELECT count() FROM user {} GROUP ALL", where_sql))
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
        "SELECT id, email, name, role, is_active, must_change_password, admin_note FROM user {} ORDER BY email ASC LIMIT {} START {}",
        where_sql, limit, skip
    ))
    .await
    .map_err(ServerFnError::new)?;

    // Агрегация на поръчките per потребител (без отменените).
    let agg = query(
        "SELECT user_id, count() AS c, math::sum(final_cents) AS s, math::max(created_at) AS last \
         FROM orders WHERE status != 'cancelled' GROUP BY user_id",
    )
    .await
    .map_err(ServerFnError::new)?;
    let mut stats: std::collections::HashMap<String, (i64, i64, Option<String>)> =
        std::collections::HashMap::new();
    for v in agg.iter() {
        let uid = v
            .get("user_id")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        let c = v.get("c").and_then(|x| x.as_i64()).unwrap_or(0);
        let s = v.get("s").and_then(|x| x.as_i64()).unwrap_or(0);
        let last = v
            .get("last")
            .and_then(|x| x.as_str())
            .map(|s| s.to_string());
        stats.insert(crate::models::record_key(&uid).to_string(), (c, s, last));
    }

    let items = rows
        .iter()
        .filter_map(|v| {
            let id = v.get("id")?.as_str()?.to_string();
            let (c, s, last) = stats
                .get(crate::models::record_key(&id))
                .cloned()
                .unwrap_or((0, 0, None));
            Some(CustomerRow {
                id,
                email: v.get("email").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                name: v
                    .get("name")
                    .and_then(|x| x.as_str())
                    .map(|s| s.to_string()),
                role: v.get("role").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                is_active: v.get("is_active").and_then(|x| x.as_bool()).unwrap_or(true),
                must_change_password: v
                    .get("must_change_password")
                    .and_then(|x| x.as_bool())
                    .unwrap_or(false),
                orders_count: c,
                spent_cents: s,
                last_order_at: last,
                admin_note: v
                    .get("admin_note")
                    .and_then(|x| x.as_str())
                    .map(|s| s.to_string()),
            })
        })
        .collect();

    Ok(CustomersList {
        items,
        pagination: crate::models::Pagination {
            page,
            limit,
            total,
            total_pages,
        },
    })
}

/// Последните поръчки на клиент (за админ екрана „Клиенти“).
#[server]
pub async fn admin_customer_orders(
    token: String,
    user_id: String,
) -> Result<Vec<CustomerOrderRow>, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    crate::server::guard::require_perm(&token, "customers").await?;
    let rows = query(&format!(
        "SELECT id, code, status, final_cents, created_at FROM orders WHERE user_id = type::record({}) \
         ORDER BY created_at DESC LIMIT 50",
        sq(&user_id)
    ))
    .await
    .map_err(ServerFnError::new)?;
    Ok(rows
        .iter()
        .map(|v| CustomerOrderRow {
            id: v.get("id").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            code: v.get("code").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            status: v.get("status").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            final_cents: v.get("final_cents").and_then(|x| x.as_i64()).unwrap_or(0),
            created_at: v.get("created_at").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        })
        .collect())
}

/// Бележка на администратора за клиент (празна → NONE).
#[server]
pub async fn admin_set_customer_note(
    token: String,
    user_id: String,
    note: String,
) -> Result<(), ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    crate::server::guard::require_perm(&token, "customers").await?;
    let trimmed = note.trim();
    let note_sql = if trimmed.is_empty() {
        "NONE".to_string()
    } else {
        sq(trimmed)
    };
    query(&format!(
        "UPDATE user SET admin_note = {} WHERE id = type::record({})",
        note_sql,
        sq(&user_id)
    ))
    .await
    .map_err(ServerFnError::new)?;
    crate::server::guard::log_admin_action(&token, "customer.note", &user_id, "").await;
    Ok(())
}

/// Блокиране/активиране на клиент. Не може да се променя собствения акаунт
/// (да не се заключи админът); при блокиране сесиите му се отнемат.
#[server]
pub async fn admin_set_user_active(
    token: String,
    user_id: String,
    active: bool,
) -> Result<(), ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let admin = crate::server::guard::require_perm(&token, "customers").await?;
    let admin_id = admin.id.clone().unwrap_or_default();
    if crate::models::record_key(&user_id) == crate::models::record_key(&admin_id) {
        return Err(ServerFnError::new("err.cannot_modify_self"));
    }
    query(&format!(
        "UPDATE user SET is_active = {} WHERE id = type::record({})",
        active,
        sq(&user_id)
    ))
    .await
    .map_err(ServerFnError::new)?;
    if !active {
        query(&format!(
            "UPDATE session SET revoked = true WHERE user_id = type::record({})",
            sq(&user_id)
        ))
        .await
        .map_err(ServerFnError::new)?;
    }
    crate::server::guard::log_admin_action(
        &token,
        "user.set_active",
        &user_id,
        &active.to_string(),
    )
    .await;
    Ok(())
}

/// Смяна на ролята на потребител (само админ) — admin/editor/stock/user.
#[server]
pub async fn set_user_role(
    token: String,
    user_id: String,
    role: String,
) -> Result<(), ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    crate::server::guard::require_admin(&token).await?;
    let role = role.trim().to_string();
    if !matches!(
        role.as_str(),
        crate::models::ROLE_ADMIN
            | crate::models::ROLE_EDITOR
            | crate::models::ROLE_STOCK
            | crate::models::ROLE_USER
    ) {
        return Err(ServerFnError::new("err.validation"));
    }
    query(&format!(
        "UPDATE user SET role = {} WHERE id = type::record({})",
        sq(&role),
        sq(&user_id)
    ))
    .await
    .map_err(ServerFnError::new)?;
    crate::server::guard::log_admin_action(&token, "user.set_role", &user_id, &role).await;
    Ok(())
}

// ---------- Bulk операции и CSV импорт/експорт ----------

#[server]
pub async fn admin_bulk_delete_products(
    token: String,
    ids: Vec<String>,
) -> Result<usize, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    crate::server::guard::require_perm(&token, "catalog").await?;
    if ids.len() > 500 {
        return Err(ServerFnError::new("err.too_many_items"));
    }
    let mut deleted = 0usize;
    for id in ids.iter().filter(|i| !i.is_empty()) {
        // Не трием продукти, които участват в поръчки (историята остава).
        let used = query(&format!(
            "SELECT count() FROM order_line WHERE product_id = type::record({}) GROUP ALL",
            sq(id)
        ))
        .await
        .map_err(ServerFnError::new)?;
        let n = used
            .first()
            .and_then(|v| v.get("count"))
            .and_then(|c| c.as_i64())
            .unwrap_or(0);
        if n > 0 {
            continue;
        }
        query(&format!(
            "DELETE variant WHERE product_id = type::record({})",
            sq(id)
        ))
        .await
        .map_err(ServerFnError::new)?;
        query(&format!("DELETE type::record({})", sq(id)))
            .await
            .map_err(ServerFnError::new)?;
        deleted += 1;
    }
    Ok(deleted)
}

#[server]
pub async fn admin_bulk_set_products_active(
    token: String,
    ids: Vec<String>,
    active: bool,
) -> Result<usize, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    crate::server::guard::require_perm(&token, "catalog").await?;
    if ids.len() > 500 {
        return Err(ServerFnError::new("err.too_many_items"));
    }
    let in_list = ids
        .iter()
        .filter(|i| !i.is_empty())
        .map(|id| format!("type::record({})", sq(id)))
        .collect::<Vec<_>>()
        .join(", ");
    if in_list.is_empty() {
        return Ok(0);
    }
    let rows = query(&format!(
        "UPDATE product SET active = {} WHERE id IN [{}] RETURN AFTER",
        active,
        in_list
    ))
    .await
    .map_err(ServerFnError::new)?;
    Ok(rows.len())
}

#[server]
pub async fn admin_bulk_set_order_status(
    token: String,
    ids: Vec<String>,
    status: String,
) -> Result<usize, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    crate::server::guard::require_perm(&token, "orders").await?;
    if ids.len() > 200 {
        return Err(ServerFnError::new("err.too_many_items"));
    }
    let mut changed = 0usize;
    for id in ids.iter().filter(|i| !i.is_empty()) {
        let rows = query(&format!(
            "SELECT status FROM ONLY type::record({})",
            sq(id)
        ))
        .await
        .map_err(ServerFnError::new)?;
        let current = rows
            .first()
            .and_then(|v| v.get("status"))
            .and_then(|s| s.as_str())
            .unwrap_or("")
            .to_string();
        if current.is_empty() || !crate::models::can_transition(&current, &status) {
            continue;
        }
        query(&format!(
            "UPDATE orders SET status = {} WHERE id = type::record({})",
            sq(&status),
            sq(id)
        ))
        .await
        .map_err(ServerFnError::new)?;
        changed += 1;
    }
    if changed > 0 {
        crate::server::guard::log_admin_action(
            &token,
            "order.bulk_status",
            "",
            &format!("{} -> {}", status, changed),
        )
        .await;
    }
    Ok(changed)
}

/// Експорт на каталога като CSV (заглавен ред: code,name,description,price_eur,stock,active,category).
#[server]
pub async fn admin_export_products_csv(token: String) -> Result<String, ServerFnError> {
    use crate::db::query;

    crate::server::guard::require_perm(&token, "catalog").await?;
    let rows = query(
        "SELECT code, name, description, price_cents, stock_quantity, active, category_id FROM product ORDER BY code ASC",
    )
    .await
    .map_err(ServerFnError::new)?;

    fn esc(field: &str) -> String {
        if field.contains([',', '"', '\n', '\r']) {
            format!("\"{}\"", field.replace('"', "\"\""))
        } else {
            field.to_string()
        }
    }

    let mut out = String::from("code,name,description,price_eur,stock,active,category\n");
    for v in rows.iter() {
        let code = v.get("code").and_then(|x| x.as_str()).unwrap_or("");
        let name = v.get("name").and_then(|x| x.as_str()).unwrap_or("");
        let desc = v.get("description").and_then(|x| x.as_str()).unwrap_or("");
        let price = v
            .get("price_cents")
            .and_then(|x| x.as_i64())
            .map(crate::models::from_cents)
            .unwrap_or(0.0);
        let stock = v.get("stock_quantity").and_then(|x| x.as_i64()).unwrap_or(0);
        let active = v.get("active").and_then(|x| x.as_bool()).unwrap_or(true);
        let cat = v
            .get("category_id")
            .and_then(|x| x.as_str())
            .map(crate::models::record_key)
            .unwrap_or("");
        out.push_str(&format!(
            "{},{},{},{:.2},{},{},{}\n",
            esc(code),
            esc(name),
            esc(desc),
            price,
            stock,
            if active { "true" } else { "false" },
            esc(cat)
        ));
    }
    Ok(out)
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct CsvImportReport {
    pub created: i64,
    pub updated: i64,
    pub errors: Vec<String>,
}

/// Импорт на продукти от CSV (същия формат като експорта). Upsert по code.
/// Ограничение: 5000 реда.
#[server]
pub async fn admin_import_products_csv(
    token: String,
    csv: String,
) -> Result<CsvImportReport, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::{sq, sq_opt};

    crate::server::guard::require_perm(&token, "catalog").await?;

    let rows = parse_csv(&csv);
    if rows.is_empty() {
        return Err(ServerFnError::new("err.csv_empty"));
    }
    let header: Vec<String> = rows[0].iter().map(|h| h.trim().to_lowercase()).collect();
    let idx = |name: &str| header.iter().position(|h| h == name);
    let (Some(i_code), Some(i_name)) = (idx("code"), idx("name")) else {
        return Err(ServerFnError::new("err.csv_header"));
    };
    let i_desc = idx("description");
    let i_price = idx("price_eur").or_else(|| idx("price"));
    let i_stock = idx("stock").or_else(|| idx("stock_quantity"));
    let i_active = idx("active");
    let i_cat = idx("category").or_else(|| idx("category_code"));

    if rows.len() - 1 > 5000 {
        return Err(ServerFnError::new("err.csv_too_many"));
    }

    let mut report = CsvImportReport::default();
    for (n, row) in rows.iter().enumerate().skip(1) {
        let get = |i: Option<usize>| i.and_then(|i| row.get(i)).map(|s| s.trim()).unwrap_or("");
        let code = get(Some(i_code));
        let name = get(Some(i_name));
        if code.is_empty() || name.is_empty() {
            report.errors.push(format!("ред {}: липсва code или name", n + 1));
            continue;
        }
        let price_cents = match i_price {
            Some(i) => match row.get(i).and_then(|s| s.trim().replace(',', ".").parse::<f64>().ok()) {
                Some(v) if v > 0.0 => crate::models::to_cents(v),
                _ => {
                    report.errors.push(format!("ред {}: невалидна цена", n + 1));
                    continue;
                }
            },
            None => 0,
        };
        let stock = get(i_stock).parse::<i64>().unwrap_or(0).max(0);
        let active = match get(i_active).to_lowercase().as_str() {
            "false" | "0" | "no" => false,
            _ => true,
        };
        let desc = get(i_desc).to_string();
        let cat = get(i_cat);
        let cat_sql = if cat.is_empty() {
            "NONE".to_string()
        } else {
            format!("type::record({})", sq(&format!("category:{}", cat)))
        };

        let existing = query(&format!(
            "SELECT id FROM product WHERE code = {} LIMIT 1",
            sq(code)
        ))
        .await
        .map_err(ServerFnError::new)?;
        if let Some(v) = existing.first() {
            let pid = v.get("id").and_then(|x| x.as_str()).unwrap_or("");
            query(&format!(
                "UPDATE product SET name = {}, description = {}, price_cents = {}, stock_quantity = {}, active = {}, category_id = {} WHERE id = type::record({})",
                sq(name),
                sq(&desc),
                price_cents,
                stock,
                active,
                cat_sql,
                sq(pid)
            ))
            .await
            .map_err(ServerFnError::new)?;
            report.updated += 1;
        } else {
            query(&format!(
                "CREATE product SET code = {}, name = {}, description = {}, price_cents = {}, stock_quantity = {}, reserved_quantity = 0, active = {}, images = [], avg_rating = 0, review_count = 0, category_id = {}, created_at = time::now()",
                sq(code),
                sq(name),
                sq(&desc),
                price_cents,
                stock,
                active,
                cat_sql
            ))
            .await
            .map_err(ServerFnError::new)?;
            report.created += 1;
        }
    }
    Ok(report)
}

/// Minimal CSV parser: запетая-разделител, двойни кавички с "" екраниране.
pub fn parse_csv(input: &str) -> Vec<Vec<String>> {
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if in_quotes && chars.peek() == Some(&'"') => {
                chars.next();
                field.push('"');
            }
            '"' => in_quotes = !in_quotes,
            ',' if !in_quotes => {
                row.push(std::mem::take(&mut field));
            }
            '\n' if !in_quotes => {
                row.push(std::mem::take(&mut field));
                if !row.iter().all(|f| f.is_empty()) {
                    rows.push(std::mem::take(&mut row));
                }
            }
            '\r' if !in_quotes => {}
            _ => field.push(c),
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        if !row.iter().all(|f| f.is_empty()) {
            rows.push(row);
        }
    }
    rows
}

// ---------- Графики на таблото (ROADMAP 1.7) ----------

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DayPoint {
    pub date: String,
    pub orders: i64,
    pub revenue_cents: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TopProduct {
    pub name: String,
    pub quantity: i64,
    pub revenue_cents: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ChartData {
    pub days: Vec<DayPoint>,
    pub top_products: Vec<TopProduct>,
}

/// Агрегати за таблото: поръчки/приходи по дни и топ продукти.
#[server]
pub async fn dashboard_charts(token: String, days: i64) -> Result<ChartData, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    crate::server::guard::require_perm(&token, "dashboard").await?;
    let days = days.clamp(7, 90);

    // Последните поръчки (вкл. анулирани — броят се вижда както е).
    let order_rows = query("SELECT id, created_at, final_cents FROM orders ORDER BY created_at DESC LIMIT 500")
        .await
        .map_err(ServerFnError::new)?;
    let mut ids: Vec<String> = Vec::new();
    let mut by_date: std::collections::BTreeMap<String, (i64, i64)> =
        std::collections::BTreeMap::new();
    for row in order_rows.iter() {
        let id = row.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let created = row.get("created_at").and_then(|v| v.as_str()).unwrap_or("");
        if created.len() < 10 {
            continue;
        }
        ids.push(id);
        let revenue = row.get("final_cents").and_then(|v| v.as_i64()).unwrap_or(0);
        let entry = by_date.entry(created[..10].to_string()).or_insert((0, 0));
        entry.0 += 1;
        entry.1 += revenue;
    }

    let mut points: Vec<DayPoint> = by_date
        .into_iter()
        .map(|(date, (orders, revenue_cents))| DayPoint {
            date,
            orders,
            revenue_cents,
        })
        .collect();
    if points.len() > days as usize {
        let skip = points.len() - days as usize;
        points = points.split_off(skip);
    }

    // Топ продукти по количество от редовете на същите поръчки.
    let mut top_products: Vec<TopProduct> = Vec::new();
    if !ids.is_empty() {
        let id_list = ids
            .iter()
            .map(|id| format!("type::record({})", sq(id)))
            .collect::<Vec<_>>()
            .join(", ");
        let line_rows = query(&format!(
            "SELECT product_id, quantity, unit_price_cents FROM order_line WHERE order_id IN [{}]",
            id_list
        ))
        .await
        .map_err(ServerFnError::new)?;
        let mut agg: std::collections::BTreeMap<String, (i64, i64, i64)> =
            std::collections::BTreeMap::new();
        for row in line_rows.iter() {
            let pid = row.get("product_id").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let qty = row.get("quantity").and_then(|v| v.as_i64()).unwrap_or(0);
            let unit = row.get("unit_price_cents").and_then(|v| v.as_i64()).unwrap_or(0);
            let entry = agg.entry(pid).or_insert((0, 0, 0));
            entry.0 += qty;
            entry.1 += qty * unit;
            entry.2 += 1;
        }
        let mut rows: Vec<(String, (i64, i64, i64))> = agg.into_iter().collect();
        rows.sort_by(|a, b| b.1 .0.cmp(&a.1 .0));
        rows.truncate(5);
        for (pid, (qty, revenue, _count)) in rows {
            let name_rows = query(&format!(
                "SELECT name FROM ONLY type::record({})",
                sq(&pid)
            ))
            .await
            .map_err(ServerFnError::new)?;
            let name = name_rows
                .first()
                .and_then(|v| v.get("name"))
                .and_then(|v| v.as_str())
                .unwrap_or("(без име)")
                .to_string();
            top_products.push(TopProduct {
                name,
                quantity: qty,
                revenue_cents: revenue,
            });
        }
    }

    Ok(ChartData {
        days: points,
        top_products,
    })
}

// ---------- Ръчна поръчка от админ (ROADMAP 1.8) ----------

/// Създава поръчка от името на избран клиент (телефонна поръчка).
/// Наличността се списва веднага (поръчката е факт — без резервация).
#[server]
pub async fn admin_create_order(
    token: String,
    user_id: String,
    lines: Vec<crate::models::OrderLineReq>,
    address: crate::models::AddressSnapshot,
) -> Result<Order, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    crate::server::guard::require_perm(&token, "orders").await?;
    if user_id.trim().is_empty() {
        return Err(ServerFnError::new("err.user_not_found"));
    }
    if lines.is_empty() {
        return Err(ServerFnError::new("err.cart_empty"));
    }

    // Дедупликация по продукт и проверка на цените.
    let mut merged: Vec<(String, i64, i64, String)> = Vec::new();
    for line in lines {
        if line.quantity < 1 {
            return Err(ServerFnError::new("err.invalid_quantity"));
        }
        let pid = line.product_id.trim().to_string();
        if pid.is_empty() {
            return Err(ServerFnError::new("err.product_not_found"));
        }
        if let Some(existing) = merged.iter_mut().find(|e| e.0 == pid) {
            existing.1 += line.quantity;
            continue;
        }
        let rows = query(&format!(
            "SELECT price_cents, active, seller_id FROM ONLY type::record({})",
            sq(&pid)
        ))
        .await
        .map_err(ServerFnError::new)?;
        let price = rows
            .first()
            .and_then(|v| v.get("price_cents"))
            .and_then(|x| x.as_i64())
            .ok_or_else(|| ServerFnError::new("err.product_not_found"))?;
        let seller = rows
            .first()
            .and_then(|v| v.get("seller_id"))
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        merged.push((pid, line.quantity, price, seller));
    }

    let total: i64 = merged.iter().map(|(_, q, price, _)| q * price).sum();
    let order_ident = format!("orders:{}", crate::models::random_alnum(20).to_lowercase());
    let code = crate::models::generate_order_code();
    let address_json =
        serde_json::to_string(&address).map_err(|_| ServerFnError::new("err.generic"))?;
    // Разпределение по склад (MSI) — ръчната поръчка списва веднага.
    let mut allocs: std::collections::HashMap<String, crate::server::stock::Allocation> =
        std::collections::HashMap::new();
    for (pid, qty, _, _) in merged.iter() {
        let a = crate::server::stock::allocate_warehouse(pid, None, *qty)
            .await
            .map_err(ServerFnError::new)?;
        allocs.insert(pid.clone(), a);
    }
    let lines_json = serde_json::to_string(
        &merged
            .iter()
            .map(|(pid, qty, price, seller)| {
                let a = &allocs[pid];
                serde_json::json!({
                    "id": pid,
                    "qty": qty,
                    "price": price,
                    "wh": a.warehouse_id,
                    "level": a.level_id,
                    "seller": seller,
                })
            })
            .collect::<Vec<_>>(),
    )
    .map_err(|_| ServerFnError::new("err.generic"))?;

    let script = format!(
        "LET $uid = {};\n\
         LET $lines = {};\n\
         LET $order = type::record('{}');\n\
         CREATE {} SET code = {}, user_id = type::record($uid), status = '{}', \
         total_cents = {}, discount_cents = 0, shipping_cents = 0, final_cents = {}, \
         coupon_code = NONE, address = {}, buyer = NONE, vies_valid = NONE, vies_name = NONE, \
         created_at = time::now();\n\
         FOR $line IN $lines {{\n\
             LET $pid = $line.id;\n\
             LET $qty = $line.qty;\n\
             LET $sid = IF $line.seller != '' {{ type::record($line.seller) }} ELSE {{ NONE }};\n\
             LET $payout = IF $line.seller != '' {{ 'pending' }} ELSE {{ NONE }};\n\
             LET $qty_before = type::record($pid).stock_quantity;\n\
             UPDATE product SET stock_quantity = stock_quantity - $qty \
                 WHERE id = type::record($pid) AND stock_quantity >= $qty;\n\
             LET $qty_after = type::record($pid).stock_quantity;\n\
             IF $qty_after - $qty_before != -$qty {{ THROW 'err.insufficient_stock'; }};\n\
             UPDATE type::record($line.level) SET quantity = quantity - $qty;\n\
             CREATE order_line SET order_id = $order, product_id = type::record($pid), \
                 variant_id = NONE, quantity = $qty, unit_price_cents = $line.price, \
                 seller_id = $sid, payout_status = $payout;\n\
             CREATE stock_reservation SET order_id = $order, product_id = type::record($pid), \
                 variant_id = NONE, quantity = $qty, status = 'committed', \
                 warehouse = type::record($line.wh), level = type::record($line.level), \
                 expires_at = time::now() + 3650d;\n\
         }};",
        sq(&user_id),
        lines_json,
        order_ident,
        order_ident,
        sq(&code),
        crate::models::ORDER_STATUS_NEW,
        total,
        total,
        address_json
    );
    crate::db::transaction(vec![script])
        .await
        .map_err(ServerFnError::new)?;

    crate::server::webhooks::emit("order.created", &order_ident).await;
    crate::server::guard::log_admin_action(&token, "order.create", &order_ident, &code).await;

    crate::pages::order_api::load_order(&order_ident)
        .await
        .map_err(ServerFnError::new)?
        .ok_or_else(|| ServerFnError::new("err.generic"))
}

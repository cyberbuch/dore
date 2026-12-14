use crate::models::{
    Address, Order, OrdersList, Pagination, WishlistItem, ORDER_STATUS_CANCELLED, ORDER_STATUS_DONE,
    ORDER_STATUS_PAID,
};
use dioxus::prelude::*;
use serde_json::Value;
use std::collections::HashMap;

/// Кеш на идентификаторите в желаните продукти — за състояние на сърцето
/// в каталога. Обновява се при toggle и при зареждане на профила.
pub static WISHLIST_IDS: GlobalSignal<Vec<String>> = Signal::global(Vec::new);

fn address_from(v: &Value) -> Option<Address> {
    Some(Address {
        id: v.get("id")?.as_str()?.to_string(),
        user_id: v.get("user_id").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        name: v.get("name").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        phone: v.get("phone").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        street: v.get("street").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        city: v.get("city").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        country: v.get("country").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        is_default: v.get("is_default").and_then(|x| x.as_bool()).unwrap_or(false),
    })
}

#[server]
pub async fn list_addresses(token: String) -> Result<Vec<Address>, ServerFnError> {
    use crate::db::query;

    let user = crate::server::guard::require_user(&token).await?;
    let uid = user.id.clone().unwrap_or_default();
    let rows = query(&format!(
        "SELECT * FROM address WHERE user_id = type::record({}) \
         ORDER BY is_default DESC, created_at ASC",
        crate::db_helpers::sq(&uid)
    ))
    .await
    .map_err(ServerFnError::new)?;
    Ok(rows.iter().filter_map(address_from).collect())
}

#[server]
pub async fn create_address(
    token: String,
    name: String,
    phone: String,
    street: String,
    city: String,
    country: String,
) -> Result<Address, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let user = crate::server::guard::require_user(&token).await?;
    let uid = user.id.clone().unwrap_or_default();
    for v in [&name, &street, &city] {
        if v.trim().is_empty() {
            return Err(ServerFnError::new("err.address_required"));
        }
    }

    // Първият адрес автоматично става по подразбиране — удобство; после само ръчно.
    let existing = query(&format!(
        "SELECT count() FROM address WHERE user_id = type::record({}) GROUP ALL",
        sq(&uid)
    ))
    .await
    .map_err(ServerFnError::new)?;
    let count = existing
        .first()
        .and_then(|v| v.get("count"))
        .and_then(|c| c.as_i64())
        .unwrap_or(0);
    let is_default = count == 0;

    let rows = query(&format!(
        "CREATE address SET user_id = type::record({}), name = {}, phone = {}, street = {}, \
         city = {}, country = {}, is_default = {}",
        sq(&uid),
        sq(name.trim()),
        sq(phone.trim()),
        sq(street.trim()),
        sq(city.trim()),
        sq(country.trim()),
        is_default
    ))
    .await
    .map_err(ServerFnError::new)?;

    rows.first()
        .and_then(address_from)
        .ok_or_else(|| ServerFnError::new("err.generic"))
}

#[server]
pub async fn update_address(
    token: String,
    id: String,
    name: String,
    phone: String,
    street: String,
    city: String,
    country: String,
) -> Result<Address, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let user = crate::server::guard::require_user(&token).await?;
    let uid = user.id.clone().unwrap_or_default();
    let owned = query(&format!(
        "SELECT id FROM address WHERE id = type::record({}) AND user_id = type::record({}) LIMIT 1",
        sq(&id),
        sq(&uid)
    ))
    .await
    .map_err(ServerFnError::new)?;
    if owned.is_empty() {
        return Err(ServerFnError::new("err.forbidden"));
    }

    let rows = query(&format!(
        "UPDATE address SET name = {}, phone = {}, street = {}, city = {}, country = {} \
         WHERE id = type::record({})",
        sq(name.trim()),
        sq(phone.trim()),
        sq(street.trim()),
        sq(city.trim()),
        sq(country.trim()),
        sq(&id)
    ))
    .await
    .map_err(ServerFnError::new)?;

    rows.first()
        .and_then(address_from)
        .ok_or_else(|| ServerFnError::new("err.generic"))
}

#[server]
pub async fn delete_address(token: String, id: String) -> Result<(), ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let user = crate::server::guard::require_user(&token).await?;
    let uid = user.id.clone().unwrap_or_default();
    query(&format!(
        "DELETE address WHERE id = type::record({}) AND user_id = type::record({})",
        sq(&id),
        sq(&uid)
    ))
    .await
    .map_err(ServerFnError::new)?;
    Ok(())
}

#[server]
pub async fn set_default_address(token: String, id: String) -> Result<(), ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let user = crate::server::guard::require_user(&token).await?;
    let uid = user.id.clone().unwrap_or_default();

    let statements = vec![
        format!(
            "UPDATE address SET is_default = false WHERE user_id = type::record({})",
            sq(&uid)
        ),
        format!(
            "UPDATE address SET is_default = true WHERE id = type::record({}) AND user_id = type::record({})",
            sq(&id),
            sq(&uid)
        ),
    ];
    crate::db::transaction_multi(statements)
        .await
        .map_err(ServerFnError::new)?;
    Ok(())
}

#[server]
pub async fn change_password(
    token: String,
    current_password: String,
    new_password: String,
) -> Result<(), ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let user = crate::server::guard::require_user(&token).await?;
    let uid = user.id.clone().unwrap_or_default();

    if new_password.chars().count() < 8 {
        return Err(ServerFnError::new("err.password_short"));
    }
    let hash = user
        .password_hash
        .clone()
        .ok_or_else(|| ServerFnError::new("err.invalid_credentials"))?;
    let ok = bcrypt::verify(&current_password, &hash)
        .map_err(|_| ServerFnError::new("err.invalid_credentials"))?;
    if !ok {
        return Err(ServerFnError::new("err.invalid_credentials"));
    }

    let new_hash = bcrypt::hash(&new_password, 12)
        .map_err(|_| ServerFnError::new("err.generic"))?;
    query(&format!(
        "UPDATE user SET password_hash = '{}', must_change_password = false WHERE id = type::record({})",
        new_hash.replace('\\', "\\\\").replace('\'', "\\'"),
        sq(&uid)
    ))
    .await
    .map_err(ServerFnError::new)?;
    // Сигурност: при смяна на паролата останалите сесии се
    // отнемат (текущата остава валидна).
    query(&format!(
        "UPDATE session SET revoked = true WHERE user_id = type::record({}) AND token != {}",
        sq(&uid),
        sq(&token)
    ))
    .await
    .map_err(ServerFnError::new)?;
    Ok(())
}

#[cfg(feature = "server")]
async fn orders_page(
    uid: &str,
    status: Option<&str>,
    page: i64,
    limit: i64,
) -> Result<OrdersList, String> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let mut clauses = vec![format!("user_id = type::record({})", sq(uid))];
    if let Some(s) = status.filter(|s| !s.trim().is_empty()) {
        clauses.push(format!("status = {}", sq(s)));
    }
    let where_sql = format!("WHERE {}", clauses.join(" AND "));

    let count_rows = query(&format!(
        "SELECT count() FROM orders {} GROUP ALL",
        where_sql
    ))
    .await
    .map_err(|e| e.to_string())?;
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
    .map_err(|e| e.to_string())?;

    let items = rows
        .iter()
        .filter_map(crate::pages::order_api::order_from_value)
        .map(|mut o| {
            o.lines = Vec::new(); // списъкът не нуждае от редове
            o
        })
        .collect::<Vec<Order>>();

    Ok(OrdersList {
        items,
        pagination: Pagination {
            page,
            limit,
            total,
            total_pages,
        },
    })
}

#[server]
pub async fn list_my_orders(
    token: String,
    status: Option<String>,
    page: i64,
    limit: i64,
) -> Result<OrdersList, ServerFnError> {
    let user = crate::server::guard::require_user(&token).await?;
    let uid = user.id.clone().unwrap_or_default();
    orders_page(&uid, status.as_deref(), page, limit)
        .await
        .map_err(ServerFnError::new)
}

#[server]
pub async fn cancel_order(token: String, id: String) -> Result<Order, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let user = crate::server::guard::require_user(&token).await?;
    let uid = user.id.clone().unwrap_or_default();

    let order = crate::pages::order_api::load_order(&id)
        .await
        .map_err(ServerFnError::new)?
        .ok_or_else(|| ServerFnError::new("err.order_not_found"))?;
    if order.user_id != uid {
        return Err(ServerFnError::new("err.forbidden"));
    }
    if order.status == ORDER_STATUS_PAID
        || order.status == ORDER_STATUS_DONE
        || order.status == ORDER_STATUS_CANCELLED
    {
        return Err(ServerFnError::new("err.order_cannot_cancel"));
    }

    let res_rows = query(&format!(
        "SELECT id, product_id, quantity FROM stock_reservation \
         WHERE order_id = type::record({}) AND status = 'active'",
        sq(&order.id)
    ))
    .await
    .map_err(ServerFnError::new)?;

    let mut statements: Vec<String> = vec![format!(
        "UPDATE orders SET status = '{}' WHERE id = type::record({})",
        ORDER_STATUS_CANCELLED,
        sq(&order.id)
    )];
    for v in res_rows.iter() {
        let rid = v.get("id").and_then(|x| x.as_str()).unwrap_or("");
        let pid = v.get("product_id").and_then(|x| x.as_str()).unwrap_or("");
        let qty = v.get("quantity").and_then(|x| x.as_i64()).unwrap_or(0);
        statements.push(format!(
            "UPDATE product SET reserved_quantity = reserved_quantity - {} \
             WHERE id = type::record({}) AND reserved_quantity >= {}",
            qty,
            sq(pid),
            qty
        ));
        statements.push(format!(
            "UPDATE stock_reservation SET status = 'released' WHERE id = type::record({})",
            sq(rid)
        ));
    }
    crate::db::transaction_multi(statements)
        .await
        .map_err(ServerFnError::new)?;

    crate::server::notifier::push_order_event(
        &uid,
        crate::models::EVENT_ORDER_CANCELLED,
        serde_json::json!({
            "code": order.code.clone(),
            "total": format!("{:.2} €", crate::models::from_cents(order.final_cents)),
        }),
    )
    .await;

    crate::pages::order_api::load_order(&order.id)
        .await
        .map_err(ServerFnError::new)?
        .ok_or_else(|| ServerFnError::new("err.order_not_found"))
}

#[server]
pub async fn list_wishlist(token: String) -> Result<Vec<WishlistItem>, ServerFnError> {
    let user = crate::server::guard::require_user(&token).await?;
    let uid = user.id.clone().unwrap_or_default();
    wishlist_with_products(&uid)
        .await
        .map_err(ServerFnError::new)
}

#[cfg(feature = "server")]
async fn wishlist_with_products(uid: &str) -> Result<Vec<WishlistItem>, String> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let rows = query(&format!(
        "SELECT * FROM wishlist WHERE user_id = type::record({}) ORDER BY created_at DESC",
        sq(uid)
    ))
    .await
    .map_err(|e| e.to_string())?;

    let mut items = Vec::new();
    let mut pids: Vec<String> = Vec::new();
    for v in rows.iter() {
        let pid = v
            .get("product_id")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        if !pid.is_empty() {
            pids.push(pid.clone());
        }
        items.push(WishlistItem {
            id: v.get("id").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            user_id: v.get("user_id").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            product_id: pid,
            product: None,
        });
    }

    let mut products: HashMap<String, crate::models::Product> = HashMap::new();
    if !pids.is_empty() {
        let in_list = pids
            .iter()
            .map(|id| format!("type::record({})", sq(id)))
            .collect::<Vec<_>>()
            .join(", ");
        let prows = query(&format!(
            "SELECT * FROM product WHERE id IN [{}]",
            in_list
        ))
        .await
        .map_err(|e| e.to_string())?;
        for v in prows.iter() {
            if let Some(p) = crate::models::Product::from_value(v, None) {
                products.insert(p.id.clone(), p);
            }
        }
    }

    for item in items.iter_mut() {
        item.product = products.get(&item.product_id).cloned();
    }
    Ok(items)
}

/// Списък с идентификаторите на желаните продукти — за сърцетата в каталога.
#[server]
pub async fn wishlist_product_ids(token: String) -> Result<Vec<String>, ServerFnError> {
    let user = crate::server::guard::require_user(&token).await?;
    let uid = user.id.clone().unwrap_or_default();
    use crate::db::query;
    use crate::db_helpers::sq;

    let rows = query(&format!(
        "SELECT product_id FROM wishlist WHERE user_id = type::record({})",
        sq(&uid)
    ))
    .await
    .map_err(ServerFnError::new)?;
    Ok(rows
        .iter()
        .filter_map(|v| v.get("product_id")?.as_str().map(|s| s.to_string()))
        .collect())
}

#[server]
pub async fn toggle_wishlist(token: String, product_id: String) -> Result<bool, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let user = crate::server::guard::require_user(&token).await?;
    let uid = user.id.clone().unwrap_or_default();

    let existing = query(&format!(
        "SELECT id FROM wishlist WHERE user_id = type::record({}) AND product_id = type::record({}) LIMIT 1",
        sq(&uid),
        sq(&product_id)
    ))
    .await
    .map_err(ServerFnError::new)?;

    if existing.is_empty() {
        query(&format!(
            "CREATE wishlist SET user_id = type::record({}), product_id = type::record({})",
            sq(&uid),
            sq(&product_id)
        ))
        .await
        .map_err(ServerFnError::new)?;
        Ok(true)
    } else {
        query(&format!(
            "DELETE wishlist WHERE user_id = type::record({}) AND product_id = type::record({})",
            sq(&uid),
            sq(&product_id)
        ))
        .await
        .map_err(ServerFnError::new)?;
        Ok(false)
    }
}

/// Записва рожден ден (YYYY-MM-DD) за профила — за поздравително писмо.
/// Празен низ изчиства полето.
#[server]
pub async fn save_birthday(token: String, birthday: String) -> Result<(), ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let user = crate::server::guard::require_user(&token).await?;
    let uid = user.id.ok_or_else(|| ServerFnError::new("err.user_not_found"))?;
    let b = birthday.trim().to_string();
    if !b.is_empty() {
        let valid = b.len() == 10
            && b.chars().enumerate().all(|(i, c)| match i {
                4 | 7 => c == '-',
                _ => c.is_ascii_digit(),
            })
            && b.as_str() >= "1900-01-01";
        if !valid {
            return Err(ServerFnError::new("err.validation"));
        }
    }
    let value_sql = if b.is_empty() {
        "NONE".to_string()
    } else {
        sq(&b)
    };
    query(&format!(
        "UPDATE user SET birthday = {} WHERE id = type::record({})",
        value_sql,
        sq(&uid)
    ))
    .await
    .map_err(ServerFnError::new)?;
    Ok(())
}

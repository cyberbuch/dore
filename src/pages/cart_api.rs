//! Server-side количка за регистрирани потребители.
//! Гостите (role = guest) остават на localStorage — за тях cart_* връщат празно.
//! Сървърът е източник на истина за цена/сток/name — клиентът праща само
//! (product_id, variant_id, quantity).

use crate::models::{CartItem, OrderLineReq, ROLE_GUEST};
use dioxus::prelude::*;
use serde_json::Value;

fn is_guest(user: &crate::models::User) -> bool {
    user.role == ROLE_GUEST
}

/// option<record> стойност: type::record('...') или NONE.
#[cfg(feature = "server")]
fn sq_rec_opt(value: &Option<String>) -> String {
    use crate::db_helpers::sq;
    match value {
        Some(v) if !v.trim().is_empty() => format!("type::record({})", sq(v)),
        _ => "NONE".to_string(),
    }
}

/// Зарежда един продукт (+ варианта, ако има) и връща пълния CartItem.
#[cfg(feature = "server")]
async fn build_cart_item(product_id: &str, variant_id: Option<&str>, quantity: i64) -> Result<Option<CartItem>, String> {
    use crate::db::query;
    use crate::db_helpers::{sq, sq_opt};

    let pid = if product_id.contains(':') {
        product_id.to_string()
    } else {
        format!("product:{}", product_id)
    };
    let rows = query(&format!(
        "SELECT id, code, name, price_cents, stock_quantity, images, active FROM ONLY type::record({})",
        sq(&pid)
    ))
    .await
    .map_err(|e| e.to_string())?;
    let p = match rows.first() {
        Some(v) => v,
        None => return Ok(None),
    };
    if p.get("active").and_then(|a| a.as_bool()).unwrap_or(true) == false {
        return Ok(None); // деактивиран продукт — излиза от количката
    }

    let (price_cents, stock, variant_name): (i64, i64, Option<String>) = match variant_id {
        Some(v) if !v.is_empty() => {
            let vid = if v.contains(':') { v.to_string() } else { format!("variant:{}", v) };
            let vrows = query(&format!("SELECT name, price_cents, stock_quantity FROM ONLY type::record({})", sq(&vid)))
                .await
                .map_err(|e| e.to_string())?;
            match vrows.first() {
                Some(vv) => (
                    vv.get("price_cents").and_then(|x| x.as_i64()).unwrap_or_else(|| p.get("price_cents").and_then(|x| x.as_i64()).unwrap_or(0)),
                    vv.get("stock_quantity").and_then(|x| x.as_i64()).unwrap_or(0),
                    vv.get("name").and_then(|x| x.as_str()).map(|s| s.to_string()),
                ),
                None => (
                    p.get("price_cents").and_then(|x| x.as_i64()).unwrap_or(0),
                    p.get("stock_quantity").and_then(|x| x.as_i64()).unwrap_or(0),
                    None,
                ),
            }
        }
        _ => (
            p.get("price_cents").and_then(|x| x.as_i64()).unwrap_or(0),
            p.get("stock_quantity").and_then(|x| x.as_i64()).unwrap_or(0),
            None,
        ),
    };

    let qty = quantity.max(0).min(stock.max(0));
    if qty <= 0 {
        return Ok(None);
    }
    Ok(Some(CartItem {
        product_id: pid.clone(),
        product_code: p.get("code").and_then(|c| c.as_str()).unwrap_or("").to_string(),
        quantity: qty,
        name: p.get("name").and_then(|n| n.as_str()).unwrap_or("").to_string(),
        price: crate::models::from_cents(price_cents),
        images: p
            .get("images")
            .and_then(|i| i.as_array())
            .map(|a| a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
            .unwrap_or_default(),
        stock_quantity: stock,
        variant_id: variant_id.filter(|v| !v.is_empty()).map(|v| if v.contains(':') { v.to_string() } else { format!("variant:{}", v) }),
        variant_name,
    }))
}

/// Пълно презаписване на server-side количката. Връща актуализирания списък
/// (с реални цени/сток от каталога).
#[server]
pub async fn cart_sync(token: String, items: Vec<OrderLineReq>) -> Result<Vec<CartItem>, ServerFnError> {
    use crate::db::{query, transaction_multi};
    use crate::db_helpers::{sq, sq_opt};

    let user = crate::server::guard::require_user(&token).await?;
    if is_guest(&user) {
        return Ok(Vec::new());
    }
    let uid = user.id.clone().unwrap_or_default();

    // Изтриваме старите редове и пишем новите в jedna транзакция.
    let mut stmts = vec![format!(
        "DELETE FROM cart_item WHERE user = type::record({}) AND (saved = false OR saved IS NONE);",
        sq(&uid)
    )];
    for it in &items {
        if it.quantity <= 0 {
            continue;
        }
        stmts.push(format!(
            "CREATE cart_item SET user = type::record({}), product = type::record({}), variant = {}, quantity = {}, updated_at = time::now();",
            sq(&uid),
            sq(&it.product_id),
            sq_rec_opt(&it.variant_id),
            it.quantity
        ));
    }
    transaction_multi(stmts).await.map_err(ServerFnError::new)?;
    cart_get(token).await
}

/// Зарежда server-side количката (с join към каталога за цени/сток).
#[server]
pub async fn cart_get(token: String) -> Result<Vec<CartItem>, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let user = crate::server::guard::require_user(&token).await?;
    if is_guest(&user) {
        return Ok(Vec::new());
    }
    let uid = user.id.clone().unwrap_or_default();
    let rows = query(&format!(
        "SELECT product, variant, quantity, updated_at FROM cart_item \
         WHERE user = type::record({}) AND (saved = false OR saved IS NONE) \
         ORDER BY updated_at ASC",
        sq(&uid)
    ))
    .await
    .map_err(ServerFnError::new)?;

    let mut out = Vec::new();
    for r in rows.iter() {
        let pid = r.get("product").and_then(|p| p.as_str()).unwrap_or("").to_string();
        let vid = r.get("variant").and_then(|v| v.as_str()).map(|s| s.to_string());
        let qty = r.get("quantity").and_then(|q| q.as_i64()).unwrap_or(0);
        if let Ok(Some(item)) = build_cart_item(&pid, vid.as_deref(), qty).await {
            out.push(item);
        }
    }
    Ok(out)
}

/// При логин: мерж на локалната (localStorage) количка в server-side.
/// Връща обединения списък.
#[server]
pub async fn cart_merge_local(token: String, local: Vec<OrderLineReq>) -> Result<Vec<CartItem>, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::{sq, sq_opt};

    let user = crate::server::guard::require_user(&token).await?;
    if is_guest(&user) {
        return Ok(Vec::new());
    }
    let uid = user.id.clone().unwrap_or_default();

    // Текущи server редове.
    let existing = query(&format!(
        "SELECT id, product, variant, quantity, saved FROM cart_item WHERE user = type::record({})",
        sq(&uid)
    ))
    .await
    .map_err(ServerFnError::new)?;

    let mut stmts: Vec<String> = Vec::new();
    for l in &local {
        if l.quantity <= 0 {
            continue;
        }
        let pid = if l.product_id.contains(':') { l.product_id.clone() } else { format!("product:{}", l.product_id) };
        let vid_norm = l.variant_id.clone().filter(|v| !v.is_empty()).map(|v| if v.contains(':') { v } else { format!("variant:{}", v) });
        // съвпадение по (product, variant)?
        let found = existing.iter().find(|r| {
            r.get("product").and_then(|p| p.as_str()) == Some(pid.as_str())
                && r.get("variant").and_then(|v| v.as_str()) == vid_norm.as_deref()
        });
        match found {
            Some(r) => {
                let id = r.get("id").and_then(|i| i.as_str()).unwrap_or("");
                let q = r.get("quantity").and_then(|q| q.as_i64()).unwrap_or(0) + l.quantity;
                // Ако артикулът е бил в „запазено за по-късно“, се връща в
                // активната количка — иначе количеството се крие в запазените.
                stmts.push(format!(
                    "UPDATE type::record({}) SET quantity = {}, saved = false, updated_at = time::now();",
                    sq(&id.to_string()),
                    q
                ));
            }
            None => {
                stmts.push(format!(
                    "CREATE cart_item SET user = type::record({}), product = type::record({}), variant = {}, quantity = {}, updated_at = time::now();",
                    sq(&uid),
                    sq(&pid),
                    sq_rec_opt(&vid_norm),
                    l.quantity
                ));
            }
        }
    }
    if !stmts.is_empty() {
        crate::db::transaction_multi(stmts).await.map_err(ServerFnError::new)?;
    }
    cart_get(token).await
}

/// „Запазено за по-късно“ — списъкът с запазени артикули.
#[server]
pub async fn cart_saved_list(token: String) -> Result<Vec<CartItem>, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let user = crate::server::guard::require_user(&token).await?;
    if is_guest(&user) {
        return Ok(Vec::new());
    }
    let uid = user.id.clone().unwrap_or_default();
    let rows = query(&format!(
        "SELECT product, variant, quantity, updated_at FROM cart_item \
         WHERE user = type::record({}) AND saved = true ORDER BY updated_at ASC",
        sq(&uid)
    ))
    .await
    .map_err(ServerFnError::new)?;

    let mut out = Vec::new();
    for r in rows.iter() {
        let pid = r.get("product").and_then(|p| p.as_str()).unwrap_or("").to_string();
        let vid = r.get("variant").and_then(|v| v.as_str()).map(|s| s.to_string());
        let qty = r.get("quantity").and_then(|q| q.as_i64()).unwrap_or(0);
        if let Ok(Some(item)) = build_cart_item(&pid, vid.as_deref(), qty).await {
            out.push(item);
        }
    }
    Ok(out)
}

/// Мести артикул между количката и „запазено за по-късно“.
/// Връща актуалната количка (без запазените).
#[server]
pub async fn cart_save_item(
    token: String,
    product_id: Option<String>,
    variant_id: Option<String>,
    saved: bool,
) -> Result<Vec<CartItem>, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let user = crate::server::guard::require_user(&token).await?;
    if is_guest(&user) {
        return Ok(Vec::new());
    }
    let uid = user.id.clone().unwrap_or_default();
    let pid = match product_id.filter(|p| !p.trim().is_empty()) {
        Some(p) => {
            if p.contains(':') {
                p
            } else {
                format!("product:{}", p)
            }
        }
        None => return Err(ServerFnError::new("err.product_not_found")),
    };
    let vid = variant_id
        .filter(|v| !v.trim().is_empty())
        .map(|v| if v.contains(':') { v } else { format!("variant:{}", v) });

    let vid_sql = match &vid {
        Some(v) => format!("type::record({})", sq(v)),
        None => "NONE".to_string(),
    };
    let rows = query(&format!(
        "UPDATE cart_item SET saved = {}, updated_at = time::now() \
         WHERE user = type::record({}) AND product = type::record({}) \
         AND (variant = {} OR (variant IS NONE AND {} = 'NONE'));",
        saved,
        sq(&uid),
        sq(&pid),
        vid_sql,
        sq(&vid.clone().unwrap_or_default())
    ))
    .await
    .map_err(ServerFnError::new)?;

    // Ако ред няма (местим от количката при guest или при липса) — създаваме.
    if rows.is_empty() && !saved {
        query(&format!(
            "CREATE cart_item SET user = type::record({}), product = type::record({}), variant = {}, quantity = 1, saved = false, updated_at = time::now();",
            sq(&uid),
            sq(&pid),
            vid_sql
        ))
        .await
        .map_err(ServerFnError::new)?;
    }
    cart_get(token).await
}

/// Премахва артикул от „запазено за по-късно“.
#[server]
pub async fn cart_saved_remove(
    token: String,
    product_id: String,
    variant_id: Option<String>,
) -> Result<(), ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let user = crate::server::guard::require_user(&token).await?;
    if is_guest(&user) {
        return Ok(());
    }
    let uid = user.id.clone().unwrap_or_default();
    let pid = if product_id.contains(':') {
        product_id
    } else {
        format!("product:{}", product_id)
    };
    let vid = variant_id
        .filter(|v| !v.trim().is_empty())
        .map(|v| if v.contains(':') { v } else { format!("variant:{}", v) });
    let vid_sql = match &vid {
        Some(v) => format!("type::record({})", sq(v)),
        None => "NONE".to_string(),
    };
    query(&format!(
        "DELETE FROM cart_item WHERE user = type::record({}) AND product = type::record({}) \
         AND (variant = {} OR (variant IS NONE AND {} = 'NONE')) AND saved = true;",
        sq(&uid),
        sq(&pid),
        vid_sql,
        sq(&vid.clone().unwrap_or_default())
    ))
    .await
    .map_err(ServerFnError::new)?;
    Ok(())
}

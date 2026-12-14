use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

// Мулти-склад (ROADMAP 2.6): складове, нива и трансфери.

use crate::models::{StockLevel, StockTransfer, Warehouse};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct WarehouseChoice {
    pub id: String,
    pub name: String,
}

fn warehouse_from(v: &serde_json::Value) -> Option<Warehouse> {
    Some(Warehouse {
        id: v.get("id")?.as_str()?.to_string(),
        name: v.get("name").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        is_default: v
            .get("is_default")
            .and_then(|x| x.as_bool())
            .unwrap_or(false),
        active: v.get("active").and_then(|x| x.as_bool()).unwrap_or(true),
    })
}

#[server]
pub async fn warehouses_list(token: String) -> Result<Vec<Warehouse>, ServerFnError> {
    use crate::db::query;

    crate::server::guard::require_perm(&token, "orders").await?;
    let rows = query("SELECT id, name, is_default, active FROM warehouse").await.map_err(ServerFnError::new)?;
    let mut out: Vec<Warehouse> = rows.iter().filter_map(warehouse_from).collect();
    out.sort_by_key(|w| !w.is_default);
    Ok(out)
}

#[server]
pub async fn warehouse_create(token: String, name: String) -> Result<Warehouse, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    crate::server::guard::require_perm(&token, "orders").await?;
    let name = name.trim().to_string();
    if name.is_empty() {
        return Err(ServerFnError::new("err.validation"));
    }
    let rows = query(&format!(
        "CREATE warehouse SET name = {}, is_default = false, active = true",
        sq(&name)
    ))
    .await
    .map_err(ServerFnError::new)?;
    crate::server::guard::log_admin_action(&token, "warehouse.create", "", &name).await;
    rows.first()
        .and_then(warehouse_from)
        .ok_or_else(|| ServerFnError::new("err.generic"))
}

#[server]
pub async fn warehouse_set_active(
    token: String,
    id: String,
    active: bool,
) -> Result<(), ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    crate::server::guard::require_perm(&token, "orders").await?;
    query(&format!(
        "UPDATE warehouse SET active = {} WHERE id = type::record({}) AND is_default = false",
        active,
        sq(&id)
    ))
    .await
    .map_err(ServerFnError::new)?;
    crate::server::guard::log_admin_action(
        &token,
        "warehouse.set_active",
        &id,
        &active.to_string(),
    )
    .await;
    Ok(())
}

/// Всички нива с имена на склад/продукт/вариант.
#[server]
pub async fn stock_levels_list(token: String) -> Result<Vec<StockLevel>, ServerFnError> {
    use crate::db::query;

    crate::server::guard::require_perm(&token, "orders").await?;
    let rows = query(
        "SELECT id, warehouse, product, variant, quantity FROM stock_level",
    )
    .await
    .map_err(ServerFnError::new)?;

    let wh_rows = query("SELECT id, name FROM warehouse").await.map_err(ServerFnError::new)?;
    let prod_rows = query("SELECT id, name FROM product").await.map_err(ServerFnError::new)?;
    let var_rows = query("SELECT id, name FROM variant").await.map_err(ServerFnError::new)?;
    let lookup = |rows: &[serde_json::Value], id: &str| -> String {
        rows.iter()
            .find(|r| r.get("id").and_then(|x| x.as_str()) == Some(id))
            .and_then(|r| r.get("name"))
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string()
    };

    Ok(rows
        .iter()
        .filter_map(|v| {
            let wh = v.get("warehouse")?.as_str()?.to_string();
            let prod = v.get("product")?.as_str()?.to_string();
            let variant = v.get("variant").and_then(|x| x.as_str()).map(|s| s.to_string());
            Some(StockLevel {
                id: v.get("id")?.as_str()?.to_string(),
                warehouse_name: lookup(&wh_rows, &wh),
                product_name: lookup(&prod_rows, &prod),
                variant_name: variant.as_deref().map(|vv| lookup(&var_rows, vv)).filter(|s| !s.is_empty()),
                warehouse_id: wh,
                product_id: prod,
                variant_id: variant,
                quantity: v.get("quantity").and_then(|x| x.as_i64()).unwrap_or(0),
            })
        })
        .collect())
}

/// Избор на продукти за формите (трансфер, промоции) — имената са публични.
#[server]
pub async fn stock_product_choices(token: String) -> Result<Vec<WarehouseChoice>, ServerFnError> {
    use crate::db::query;

    crate::server::guard::require_user(&token).await?;
    let rows = query("SELECT id, name FROM product ORDER BY name ASC")
        .await
        .map_err(ServerFnError::new)?;
    Ok(rows
        .iter()
        .filter_map(|v| {
            Some(WarehouseChoice {
                id: v.get("id")?.as_str()?.to_string(),
                name: v.get("name").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            })
        })
        .collect())
}

/// Създава трансфер и мести стоката между нивата (в една транзакция).
#[server]
pub async fn stock_transfer_create(
    token: String,
    from_wh: String,
    to_wh: String,
    product_id: String,
    variant_id: Option<String>,
    quantity: i64,
) -> Result<(), ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    crate::server::guard::require_perm(&token, "orders").await?;
    if quantity <= 0 || from_wh == to_wh || product_id.trim().is_empty() {
        return Err(ServerFnError::new("err.validation"));
    }
    let variant = variant_id.as_deref().map(|v| v.trim()).filter(|v| !v.is_empty());

    let from_level = crate::server::stock::level_row_id(&from_wh, &product_id, variant)
        .await
        .map_err(ServerFnError::new)?
        .ok_or_else(|| ServerFnError::new("err.insufficient_stock"))?;

    // Нивото в приемащия склад — създава се при липса.
    let to_level = crate::server::stock::level_row_id(&to_wh, &product_id, variant)
        .await
        .map_err(ServerFnError::new)?;

    let to_stmt = match &to_level {
        Some(level) => format!(
            "UPDATE type::record({}) SET quantity = quantity + {};",
            sq(level),
            quantity
        ),
        None => format!(
            "CREATE stock_level SET warehouse = type::record({}), product = type::record({}), \
             variant = {}, quantity = {};",
            sq(&to_wh),
            sq(&product_id),
            match variant {
                Some(v) => format!("type::record({})", sq(v)),
                None => "NONE".to_string(),
            },
            quantity
        ),
    };

    let variant_sql = match variant {
        Some(v) => format!("type::record({})", sq(v)),
        None => "NONE".to_string(),
    };
    let script = format!(
        "LET $qty_before = type::record({}).quantity;\n\
         UPDATE type::record({}) SET quantity = quantity - {} WHERE quantity >= {};\n\
         LET $qty_after = type::record({}).quantity;\n\
         IF $qty_after - $qty_before != -{} {{ THROW 'err.insufficient_stock'; }};\n\
         {}\n\
         CREATE stock_transfer SET from_wh = type::record({}), to_wh = type::record({}), \
         product = type::record({}), variant = {}, quantity = {}, created_at = time::now();",
        sq(&from_level),
        sq(&from_level),
        quantity,
        quantity,
        sq(&from_level),
        quantity,
        to_stmt,
        sq(&from_wh),
        sq(&to_wh),
        sq(&product_id),
        variant_sql,
        quantity
    );
    crate::db::transaction(vec![script])
        .await
        .map_err(ServerFnError::new)?;
    crate::server::guard::log_admin_action(
        &token,
        "stock.transfer",
        &product_id,
        &format!("{} -> {} ×{}", from_wh, to_wh, quantity),
    )
        .await;
    Ok(())
}

/// Последни трансфери.
#[server]
pub async fn stock_transfers_list(token: String) -> Result<Vec<StockTransfer>, ServerFnError> {
    use crate::db::query;

    crate::server::guard::require_perm(&token, "orders").await?;
    let rows = query(
        "SELECT id, from_wh, to_wh, product, variant, quantity, created_at FROM stock_transfer \
         ORDER BY created_at DESC LIMIT 20",
    )
    .await
    .map_err(ServerFnError::new)?;

    let wh_rows = query("SELECT id, name FROM warehouse").await.map_err(ServerFnError::new)?;
    let prod_rows = query("SELECT id, name FROM product").await.map_err(ServerFnError::new)?;
    let var_rows = query("SELECT id, name FROM variant").await.map_err(ServerFnError::new)?;
    let lookup = |rows: &[serde_json::Value], id: &str| -> String {
        rows.iter()
            .find(|r| r.get("id").and_then(|x| x.as_str()) == Some(id))
            .and_then(|r| r.get("name"))
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string()
    };

    Ok(rows
        .iter()
        .filter_map(|v| {
            let from = v.get("from_wh")?.as_str()?.to_string();
            let to = v.get("to_wh")?.as_str()?.to_string();
            let prod = v.get("product")?.as_str()?.to_string();
            let variant = v.get("variant").and_then(|x| x.as_str()).map(|s| s.to_string());
            Some(StockTransfer {
                id: v.get("id")?.as_str()?.to_string(),
                from_name: lookup(&wh_rows, &from),
                to_name: lookup(&wh_rows, &to),
                product_name: lookup(&prod_rows, &prod),
                variant_name: variant.as_deref().map(|vv| lookup(&var_rows, vv)).filter(|s| !s.is_empty()),
                quantity: v.get("quantity").and_then(|x| x.as_i64()).unwrap_or(0),
                created_at: v
                    .get("created_at")
                    .and_then(|x| x.as_str())
                    .map(|s| s.to_string()),
            })
        })
        .collect())
}

#![cfg(feature = "server")]

//! Мулти-склад (ROADMAP 2.6), опростен.
//!
//! Инвариант: `product.stock_quantity` = Σ `stock_level.quantity` по складове
//! (същото и за вариантите). Наличността за продажба в склад е
//! `level.quantity − активни резервации за склада`. Резервацията носи
//! `warehouse` и `level`, за да се върне стоката на точното място.
//! Поръчките се изпълняват от ЕДИН склад (без разделени доставки).

use crate::db::query;
use crate::db_helpers::sq;
use crate::error::Result;
use std::collections::HashMap;

/// Избран склад при разпределение.
pub struct Allocation {
    pub warehouse_id: String,
    pub level_id: String,
}

fn match_variant(stored: Option<&str>, wanted: Option<&str>) -> bool {
    let s = stored.unwrap_or("");
    let w = wanted.unwrap_or("");
    s == w
}

/// Създава основния склад, ако няма нито един. Връща id-то му.
pub async fn ensure_default_warehouse() -> Result<String> {
    let rows = query("SELECT id, is_default FROM warehouse").await?;
    if let Some(def) = rows
        .iter()
        .find(|v| v.get("is_default").and_then(|x| x.as_bool()).unwrap_or(false))
    {
        if let Some(id) = def.get("id").and_then(|x| x.as_str()) {
            return Ok(id.to_string());
        }
    }
    if let Some(first) = rows.first().and_then(|v| v.get("id")).and_then(|x| x.as_str()) {
        return Ok(first.to_string());
    }
    let created = query(
        "CREATE warehouse SET name = 'Основен склад', is_default = true, active = true",
    )
    .await?;
    Ok(created
        .first()
        .and_then(|v| v.get("id"))
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string())
}

/// Първоначално зареждане на нива — само ако таблицата е празна:
/// текущите наличности от product/variant отиват в основния склад.
pub async fn seed_stock_levels() -> Result<()> {
    let count_rows = query("SELECT count() FROM stock_level GROUP ALL").await?;
    let count = count_rows
        .first()
        .and_then(|v| v.get("count"))
        .and_then(|c| c.as_i64())
        .unwrap_or(0);
    if count > 0 {
        return Ok(());
    }
    let wh = ensure_default_warehouse().await?;
    if wh.is_empty() {
        return Ok(());
    }

    let prods = query("SELECT id, stock_quantity FROM product").await?;
    for p in prods.iter() {
        let pid = p.get("id").and_then(|v| v.as_str()).unwrap_or("");
        let qty = p.get("stock_quantity").and_then(|v| v.as_i64()).unwrap_or(0);
        if pid.is_empty() {
            continue;
        }
        query(&format!(
            "CREATE stock_level SET warehouse = type::record({}), product = type::record({}), \
             variant = NONE, quantity = {}",
            sq(&wh),
            sq(pid),
            qty
        ))
        .await?;
    }

    let vars = query("SELECT id, product_id, stock_quantity FROM variant").await?;
    for v in vars.iter() {
        let vid = v.get("id").and_then(|x| x.as_str()).unwrap_or("");
        let pid = v.get("product_id").and_then(|x| x.as_str()).unwrap_or("");
        let qty = v.get("stock_quantity").and_then(|x| x.as_i64()).unwrap_or(0);
        if vid.is_empty() || pid.is_empty() {
            continue;
        }
        query(&format!(
            "CREATE stock_level SET warehouse = type::record({}), product = type::record({}), \
             variant = type::record({}), quantity = {}",
            sq(&wh),
            sq(pid),
            sq(vid),
            qty
        ))
        .await?;
    }
    tracing::info!("stock: seeded stock_level rows into warehouse {}", wh);
    Ok(())
}

/// Наличност по складове за продукт/вариант (level − активни резервации).
async fn availability(product_id: &str, variant_id: Option<&str>) -> Result<HashMap<String, i64>> {
    let levels = query(&format!(
        "SELECT warehouse, variant, quantity FROM stock_level WHERE product = type::record({})",
        sq(product_id)
    ))
    .await?;
    let reservations = query(&format!(
        "SELECT warehouse, quantity, variant_id FROM stock_reservation \
         WHERE product_id = type::record({}) AND status = 'active'",
        sq(product_id)
    ))
    .await?;

    let mut avail: HashMap<String, i64> = HashMap::new();
    for l in levels.iter() {
        let wh = l.get("warehouse").and_then(|x| x.as_str()).unwrap_or("");
        let variant = l.get("variant").and_then(|x| x.as_str());
        if !wh.is_empty() && match_variant(variant, variant_id) {
            *avail.entry(wh.to_string()).or_default() +=
                l.get("quantity").and_then(|x| x.as_i64()).unwrap_or(0);
        }
    }
    for r in reservations.iter() {
        let wh = r.get("warehouse").and_then(|x| x.as_str()).unwrap_or("");
        let variant = r.get("variant_id").and_then(|x| x.as_str());
        if !wh.is_empty() && match_variant(variant, variant_id) {
            *avail.entry(wh.to_string()).or_default() -=
                r.get("quantity").and_then(|x| x.as_i64()).unwrap_or(0);
        }
    }
    Ok(avail)
}

/// Избира склад с достатъчно наличност (основния — първи) и връща
/// склада + реда stock_level, от който ще се списва.
pub async fn allocate_warehouse(
    product_id: &str,
    variant_id: Option<&str>,
    qty: i64,
) -> Result<Allocation> {
    let avail = availability(product_id, variant_id).await?;
    let mut whs = query("SELECT id, is_default FROM warehouse WHERE active = true").await?;
    whs.sort_by_key(|v| !v.get("is_default").and_then(|x| x.as_bool()).unwrap_or(false));
    for w in whs.iter() {
        let wh = w.get("id").and_then(|x| x.as_str()).unwrap_or("");
        if wh.is_empty() {
            continue;
        }
        if avail.get(wh).copied().unwrap_or(0) >= qty {
            let level = level_row_id(wh, product_id, variant_id).await?;
            if let Some(level_id) = level {
                return Ok(Allocation {
                    warehouse_id: wh.to_string(),
                    level_id,
                });
            }
        }
    }
    Err(crate::error::AppError::Validation(
        "err.insufficient_stock".to_string(),
    ))
}

/// Намира реда stock_level за (склад, продукт, вариант).
pub async fn level_row_id(
    warehouse: &str,
    product_id: &str,
    variant_id: Option<&str>,
) -> Result<Option<String>> {
    let rows = query(&format!(
        "SELECT id, variant FROM stock_level WHERE warehouse = type::record({}) \
         AND product = type::record({})",
        sq(warehouse),
        sq(product_id)
    ))
    .await?;
    Ok(rows
        .iter()
        .find(|l| match_variant(l.get("variant").and_then(|x| x.as_str()), variant_id))
        .and_then(|l| l.get("id"))
        .and_then(|x| x.as_str())
        .map(|s| s.to_string()))
}

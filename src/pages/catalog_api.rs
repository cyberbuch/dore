use crate::models::{Category, Pagination, Product, ProductList};
use dioxus::prelude::*;
use serde_json::Value;
use std::collections::HashMap;

// Удобства за работа с базата се внасят в тялото на функциите, защото модулите
// `db`/`db_helpers` съществуват само под `server` feature (по образец на skbot).

fn category_from(v: &Value) -> Option<Category> {
    Some(Category {
        id: v.get("id")?.as_str()?.to_string(),
        name: v.get("name").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        slug: v.get("slug").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        description: v
            .get("description")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string(),
    })
}

/// Разрешени полета за сортиране — защита от инжекция в ORDER BY.
fn sanitize_order(order_by: Option<&str>, desc: bool) -> (&'static str, bool) {
    let field = match order_by.unwrap_or("") {
        "price" => "price_cents",
        "created_at" => "created_at",
        "name" => "name",
        "avg_rating" => "avg_rating",
        _ => "created_at",
    };
    (field, desc)
}

#[server]
pub async fn list_categories() -> Result<Vec<Category>, ServerFnError> {
    use crate::db::query;

    let rows = query(
        "SELECT id, name, slug, description FROM category ORDER BY name ASC",
    )
    .await
    .map_err(ServerFnError::new)?;
    Ok(rows.iter().filter_map(category_from).collect())
}

#[server]
pub async fn get_product(id: String) -> Result<Option<Product>, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    // Slug URL: търсим по код (SKU), с fallback към record id — старите
    // линкове /products/product:xxx продължават да работят.
    let rows = if id.contains(':') {
        query(&format!("SELECT * FROM ONLY type::thing({})", sq(&id)))
            .await
            .map_err(ServerFnError::new)?
    } else {
        // Fallback към record id — само ако id е „чист“ ключ (без тирета и др.);
        // иначе type::thing('product:MS-M1') не се парсва.
        let sql = if id.chars().all(|c| c.is_alphanumeric()) {
            format!(
                "SELECT * FROM product WHERE code = {} OR id = type::thing({}) LIMIT 1",
                sq(&id),
                sq(&format!("product:{}", id))
            )
        } else {
            format!("SELECT * FROM product WHERE code = {} LIMIT 1", sq(&id))
        };
        query(&sql).await.map_err(ServerFnError::new)?
    };

    let value = match rows.first() {
        Some(v) => v.clone(),
        None => return Ok(None),
    };

    // Деактивираните продукти не се показват публично (админът ги вижда
    // през admin_list_products).
    if !value.get("active").and_then(|a| a.as_bool()).unwrap_or(true) {
        return Ok(None);
    }

    let category = match value
        .get("category_id")
        .and_then(|x| x.as_str())
        .map(|s| s.to_string())
    {
        Some(cid) => {
            let crows = query(&format!(
                "SELECT id, name, slug, description FROM ONLY type::thing({})",
                sq(&cid)
            ))
            .await
            .map_err(ServerFnError::new)?;
            crows.first().and_then(category_from)
        }
        None => None,
    };

    let mut product = match Product::from_value(&value, category) {
        Some(p) => p,
        None => return Ok(None),
    };
    // Варианти (размер/цвят) — зареждат се отделно от таблица variant.
    if let Ok(vrows) = query(&format!(
        "SELECT * FROM variant WHERE product_id = type::thing({}) ORDER BY name ASC",
        sq(&product.id)
    ))
    .await
    {
        product.variants = vrows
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
                    sku: v
                        .get("sku")
                        .and_then(|x| x.as_str())
                        .map(|s| s.to_string()),
                    price_cents: v.get("price_cents").and_then(|x| x.as_i64()),
                    stock_quantity: v.get("stock_quantity").and_then(|x| x.as_i64()).unwrap_or(0),
                    reserved_quantity: v
                        .get("reserved_quantity")
                        .and_then(|x| x.as_i64())
                        .unwrap_or(0),
                })
            })
            .collect();
    }

    Ok(Some(product))
}

#[server]
pub async fn list_products(
    name: Option<String>,
    code: Option<String>,
    category_id: Option<String>,
    page: i64,
    limit: i64,
    order_by: Option<String>,
    order_desc: Option<bool>,
) -> Result<ProductList, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    // Публичната витрина показва само активни продукти.
    let mut clauses: Vec<String> = vec!["active = true".to_string()];
    if let Some(n) = name.as_deref().filter(|n| !n.trim().is_empty()) {
        clauses.push(format!("string::contains(name, {})", sq(n.trim())));
    }
    if let Some(c) = code.as_deref().filter(|c| !c.trim().is_empty()) {
        clauses.push(format!("code = {}", sq(c.trim())));
    }
    if let Some(cid) = category_id.as_deref().filter(|c| !c.trim().is_empty()) {
        // category_id се записва като record id — сравняваме чрез type::thing,
        // иначе сравнението с обикновен низ върне 0 резултата.
        clauses.push(format!("category_id = type::thing({})", sq(cid.trim())));
    }
    let where_sql = if clauses.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", clauses.join(" AND "))
    };

    let count_rows = query(&format!(
        "SELECT count() FROM product {} GROUP ALL",
        where_sql
    ))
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

    let (order_field, desc) = sanitize_order(order_by.as_deref(), order_desc.unwrap_or(false));
    let direction = if desc { "DESC" } else { "ASC" };

    let item_rows = query(&format!(
        "SELECT * FROM product {} ORDER BY {} {} LIMIT {} START {}",
        where_sql, order_field, direction, limit, skip
    ))
    .await
    .map_err(ServerFnError::new)?;

    let mut cat_ids: Vec<String> = item_rows
        .iter()
        .filter_map(|v| v.get("category_id").and_then(|x| x.as_str()).map(String::from))
        .collect();
    cat_ids.sort();
    cat_ids.dedup();

    let mut cats: HashMap<String, Category> = HashMap::new();
    if !cat_ids.is_empty() {
        let in_list = cat_ids.iter().map(|id| sq(id)).collect::<Vec<_>>().join(", ");
        let crows = query(&format!(
            "SELECT id, name, slug, description FROM category WHERE id IN [{}]",
            in_list
        ))
        .await
        .map_err(ServerFnError::new)?;
        for c in crows.iter().filter_map(category_from) {
            cats.insert(c.id.clone(), c);
        }
    }

    let items = item_rows
        .iter()
        .filter_map(|v| {
            let cat = v
                .get("category_id")
                .and_then(|x| x.as_str())
                .and_then(|id| cats.get(id).cloned());
            Product::from_value(v, cat)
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

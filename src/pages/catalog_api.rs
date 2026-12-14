use crate::models::{
    CatalogFacets, Category, FacetCount, Pagination, Product, ProductList, SearchSuggestion,
};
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
        query(&format!("SELECT * FROM ONLY type::record({})", sq(&id)))
            .await
            .map_err(ServerFnError::new)?
    } else {
        // Fallback към record id — само ако id е „чист“ ключ (без тирета и др.);
        // иначе type::record('product:MS-M1') не се парсва.
        let sql = if id.chars().all(|c| c.is_alphanumeric()) {
            format!(
                "SELECT * FROM product WHERE code = {} OR id = type::record({}) LIMIT 1",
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
                "SELECT id, name, slug, description FROM ONLY type::record({})",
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
        "SELECT * FROM variant WHERE product_id = type::record({}) ORDER BY name ASC",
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
    price_min: Option<i64>,
    price_max: Option<i64>,
    variant_name: Option<String>,
) -> Result<ProductList, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    // Публичната витрина показва само активни продукти.
    let mut clauses: Vec<String> = vec!["active = true".to_string()];
    let mut searching = false;
    if let Some(n) = name.as_deref().filter(|n| !n.trim().is_empty()) {
        // Full-text търсене (SurrealDB search analyzer, BM25): по-добро
        // ранжиране и частични съвпадения („тенис“ → „Тениска“).
        clauses.push(format!("name @1@ {}", sq(n.trim())));
        searching = true;
    }
    if let Some(c) = code.as_deref().filter(|c| !c.trim().is_empty()) {
        clauses.push(format!("code = {}", sq(c.trim())));
    }
    if let Some(cid) = category_id.as_deref().filter(|c| !c.trim().is_empty()) {
        // category_id се записва като record id — сравняваме чрез type::record,
        // иначе сравнението с обикновен низ върне 0 резултата.
        clauses.push(format!("category_id = type::record({})", sq(cid.trim())));
    }
    if let Some(min) = price_min.filter(|m| *m > 0) {
        clauses.push(format!("price_cents >= {}", min));
    }
    if let Some(max) = price_max.filter(|m| *m > 0) {
        clauses.push(format!("price_cents <= {}", max));
    }
    if let Some(v) = variant_name.as_deref().filter(|v| !v.trim().is_empty()) {
        // Филтър по име на вариант — само продукти с такъв вариант.
        let vrows = query(&format!(
            "SELECT product_id FROM variant WHERE name = {}",
            sq(v.trim())
        ))
        .await
        .map_err(ServerFnError::new)?;
        let ids: Vec<String> = vrows
            .iter()
            .filter_map(|r| r.get("product_id").and_then(|x| x.as_str()).map(String::from))
            .collect();
        if ids.is_empty() {
            return Ok(ProductList {
                items: Vec::new(),
                pagination: Pagination {
                    page: 1,
                    limit,
                    total: 0,
                    total_pages: 0,
                },
            });
        }
        let in_list = ids
            .iter()
            .map(|id| format!("type::record({})", sq(id)))
            .collect::<Vec<_>>()
            .join(", ");
        clauses.push(format!("id IN [{}]", in_list));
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

    // При търсене без изричен сортировка — по релевантност (BM25).
    let explicit_sort = order_by
        .as_deref()
        .map(|s| !s.trim().is_empty())
        .unwrap_or(false);
    let select_expr = if searching {
        "*, search::score(1) AS score"
    } else {
        "*"
    };
    let order_clause = if searching && !explicit_sort {
        "score DESC".to_string()
    } else {
        let (order_field, desc) = sanitize_order(order_by.as_deref(), order_desc.unwrap_or(false));
        format!("{} {}", order_field, if desc { "DESC" } else { "ASC" })
    };

    let item_rows = query(&format!(
        "SELECT {} FROM product {} ORDER BY {} LIMIT {} START {}",
        select_expr, where_sql, order_clause, limit, skip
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

// ---------- Фасетно търсене + autosuggest (ROADMAP 2.1) ----------

/// Фасети: брой продукти по категория/вариант и граници на цената.
/// Всеки фасет се смята БЕЗ собственото си избрано измерение (класически
/// faceted search) — така остава избираем, дори при текущия избор.
#[server]
pub async fn catalog_facets(
    name: Option<String>,
    code: Option<String>,
    category_id: Option<String>,
    price_min: Option<i64>,
    price_max: Option<i64>,
    variant_name: Option<String>,
) -> Result<CatalogFacets, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    struct FacetRow {
        id: String,
        category_id: Option<String>,
        price_cents: i64,
    }

    let mut text_clauses: Vec<String> = vec!["active = true".to_string()];
    if let Some(n) = name.as_deref().filter(|n| !n.trim().is_empty()) {
        text_clauses.push(format!("string::contains(name, {})", sq(n.trim())));
    }
    if let Some(c) = code.as_deref().filter(|c| !c.trim().is_empty()) {
        text_clauses.push(format!("code = {}", sq(c.trim())));
    }

    let rows = query(&format!(
        "SELECT id, category_id, price_cents FROM product WHERE {}",
        text_clauses.join(" AND ")
    ))
    .await
    .map_err(ServerFnError::new)?;
    let prods: Vec<FacetRow> = rows
        .iter()
        .filter_map(|v| {
            Some(FacetRow {
                id: v.get("id")?.as_str()?.to_string(),
                category_id: v
                    .get("category_id")
                    .and_then(|x| x.as_str())
                    .map(String::from),
                price_cents: v.get("price_cents").and_then(|x| x.as_i64()).unwrap_or(0),
            })
        })
        .collect();

    // Вариантите по продукт (1 ниво опции: размер/цвят).
    let vrows = query("SELECT product_id, name FROM variant")
        .await
        .map_err(ServerFnError::new)?;
    let mut variant_names: HashMap<String, Vec<String>> = HashMap::new();
    for r in vrows.iter() {
        let pid = r.get("product_id").and_then(|x| x.as_str()).unwrap_or("");
        let nm = r.get("name").and_then(|x| x.as_str()).unwrap_or("");
        if !pid.is_empty() && !nm.is_empty() {
            variant_names
                .entry(pid.to_string())
                .or_default()
                .push(nm.to_string());
        }
    }

    let cat_sel = category_id.as_deref().filter(|c| !c.trim().is_empty());
    let var_sel = variant_name.as_deref().filter(|v| !v.trim().is_empty());
    let price_ok = |p: &FacetRow| {
        price_min.filter(|m| *m > 0).map(|m| p.price_cents >= m).unwrap_or(true)
            && price_max.filter(|m| *m > 0).map(|m| p.price_cents <= m).unwrap_or(true)
    };
    let cat_ok = |p: &FacetRow| {
        cat_sel
            .map(|c| p.category_id.as_deref() == Some(c.trim()))
            .unwrap_or(true)
    };
    let var_ok = |p: &FacetRow| {
        var_sel
            .map(|v| {
                variant_names
                    .get(&p.id)
                    .map(|ns| ns.iter().any(|n| n == v.trim()))
                    .unwrap_or(false)
            })
            .unwrap_or(true)
    };

    // Категории (броят е без текущия избор на категория).
    let mut cat_counts: HashMap<String, i64> = HashMap::new();
    for p in prods.iter().filter(|p| price_ok(p) && var_ok(p)) {
        if let Some(cid) = &p.category_id {
            *cat_counts.entry(cid.clone()).or_default() += 1;
        }
    }
    let crows = query("SELECT id, name FROM category")
        .await
        .map_err(ServerFnError::new)?;
    let mut categories: Vec<FacetCount> = crows
        .iter()
        .filter_map(|v| {
            Some(FacetCount {
                key: v.get("id")?.as_str()?.to_string(),
                label: v.get("name").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                count: 0,
            })
        })
        .map(|mut f| {
            f.count = cat_counts.get(&f.key).copied().unwrap_or(0);
            f
        })
        .collect();
    categories.sort_by(|a, b| a.label.to_lowercase().cmp(&b.label.to_lowercase()));

    // Граници на цената (без текущия ценови филтър).
    let mut price_min_cents = 0i64;
    let mut price_max_cents = 0i64;
    let mut seen = false;
    for p in prods.iter().filter(|p| cat_ok(p) && var_ok(p)) {
        if !seen {
            price_min_cents = p.price_cents;
            price_max_cents = p.price_cents;
            seen = true;
        } else {
            price_min_cents = price_min_cents.min(p.price_cents);
            price_max_cents = price_max_cents.max(p.price_cents);
        }
    }

    // Варианти (броят е брой продукти с този вариант, без текущия избор).
    let mut var_counts: HashMap<String, i64> = HashMap::new();
    for p in prods.iter().filter(|p| cat_ok(p) && price_ok(p)) {
        if let Some(ns) = variant_names.get(&p.id) {
            let mut seen_names: Vec<&str> = Vec::new();
            for n in ns {
                if !seen_names.contains(&n.as_str()) {
                    seen_names.push(n.as_str());
                    *var_counts.entry(n.clone()).or_default() += 1;
                }
            }
        }
    }
    let mut variants: Vec<FacetCount> = var_counts
        .into_iter()
        .map(|(label, count)| FacetCount {
            key: label.clone(),
            label,
            count,
        })
        .collect();
    variants.sort_by(|a, b| a.label.to_lowercase().cmp(&b.label.to_lowercase()));
    // Избраният вариант остава видим, за да може да се махне.
    if let Some(v) = var_sel {
        if !variants.iter().any(|f| f.key == v.trim()) {
            variants.push(FacetCount {
                key: v.trim().to_string(),
                label: v.trim().to_string(),
                count: 0,
            });
        }
    }

    Ok(CatalogFacets {
        categories,
        variants,
        price_min_cents,
        price_max_cents,
    })
}

/// Подсказки при търсене: съвпаденията в началото на името/кода — първи.
#[server]
pub async fn search_suggest(q: String) -> Result<Vec<SearchSuggestion>, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let q = q.trim().to_string();
    if q.is_empty() {
        return Ok(Vec::new());
    }
    let rows = query(&format!(
        "SELECT name, code FROM product WHERE active = true AND \
         (string::starts_with(name, {}) OR string::starts_with(code, {}) OR \
         string::contains(name, {})) LIMIT 12",
        sq(&q),
        sq(&q),
        sq(&q)
    ))
    .await
    .map_err(ServerFnError::new)?;
    let ql = q.to_lowercase();
    let mut out: Vec<SearchSuggestion> = rows
        .iter()
        .filter_map(|v| {
            Some(SearchSuggestion {
                name: v.get("name")?.as_str()?.to_string(),
                code: v.get("code").and_then(|x| x.as_str()).unwrap_or("").to_string(),
            })
        })
        .collect();
    out.sort_by_key(|s| {
        !(s.name.to_lowercase().starts_with(&ql) || s.code.to_lowercase().starts_with(&ql))
    });
    out.truncate(6);
    Ok(out)
}

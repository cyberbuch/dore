#![cfg(feature = "server")]

//! Headless API v2 — GraphQL (ROADMAP Фаза 3).
//! Endpoint: `POST /api/v2/graphql`, автентикация с API ключ като REST v1
//! (`X-API-Key` или `Authorization: Bearer`). Само за четене — каталог,
//! категории и поръчки, за собствен storefront или външни интеграции.

use async_graphql::{
    http::{playground_source, GraphQLPlaygroundConfig},
    Context, EmptyMutation, EmptySubscription, Error, Object, Schema, SimpleObject,
};
use axum::http::HeaderMap;
use axum::response::IntoResponse;
use serde_json::Value;
use std::sync::OnceLock;

use crate::db::query;
use crate::db_helpers::sq;

type DoshopSchema = Schema<QueryRoot, EmptyMutation, EmptySubscription>;

fn schema() -> &'static DoshopSchema {
    static SCHEMA: OnceLock<DoshopSchema> = OnceLock::new();
    SCHEMA.get_or_init(|| Schema::build(QueryRoot, EmptyMutation, EmptySubscription).finish())
}

fn db_error(e: crate::error::AppError) -> Error {
    tracing::warn!("graphql: db error: {}", e);
    Error::new("database error")
}

fn text(v: &Value, key: &str) -> String {
    v.get(key)
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string()
}

fn opt_text(v: &Value, key: &str) -> Option<String> {
    v.get(key).and_then(|x| x.as_str()).map(|s| s.to_string())
}

#[derive(SimpleObject)]
struct ProductGql {
    id: String,
    code: String,
    name: String,
    description: String,
    price_cents: i64,
    price: f64,
    active: bool,
    stock_quantity: i64,
    reserved_quantity: i64,
    available_stock: i64,
    avg_rating: f64,
    review_count: i64,
    category_id: Option<String>,
    seller_id: Option<String>,
    created_at: String,
}

#[derive(SimpleObject)]
struct ProductList {
    total: i64,
    items: Vec<ProductGql>,
}

#[derive(SimpleObject)]
struct CategoryGql {
    id: String,
    name: String,
    slug: String,
    description: String,
}

#[derive(SimpleObject)]
struct OrderLineGql {
    product_id: String,
    variant_id: Option<String>,
    quantity: i64,
    unit_price_cents: i64,
    seller_id: Option<String>,
}

#[derive(SimpleObject)]
struct OrderGql {
    id: String,
    code: String,
    status: String,
    total_cents: i64,
    discount_cents: i64,
    shipping_cents: i64,
    final_cents: i64,
    created_at: String,
    lines: Vec<OrderLineGql>,
}

#[derive(SimpleObject)]
struct OrderList {
    total: i64,
    items: Vec<OrderGql>,
}

fn product_from_value(v: &Value) -> ProductGql {
    let price_cents = v.get("price_cents").and_then(|x| x.as_i64()).unwrap_or(0);
    let stock = v.get("stock_quantity").and_then(|x| x.as_i64()).unwrap_or(0);
    let reserved = v.get("reserved_quantity").and_then(|x| x.as_i64()).unwrap_or(0);
    ProductGql {
        id: text(v, "id"),
        code: text(v, "code"),
        name: text(v, "name"),
        description: text(v, "description"),
        price_cents,
        price: price_cents as f64 / 100.0,
        active: v.get("active").and_then(|x| x.as_bool()).unwrap_or(false),
        stock_quantity: stock,
        reserved_quantity: reserved,
        available_stock: (stock - reserved).max(0),
        avg_rating: v.get("avg_rating").and_then(|x| x.as_f64()).unwrap_or(0.0),
        review_count: v.get("review_count").and_then(|x| x.as_i64()).unwrap_or(0),
        category_id: opt_text(v, "category_id"),
        seller_id: opt_text(v, "seller_id"),
        created_at: text(v, "created_at"),
    }
}

fn line_from_value(v: &Value) -> OrderLineGql {
    OrderLineGql {
        product_id: text(v, "product_id"),
        variant_id: opt_text(v, "variant_id"),
        quantity: v.get("quantity").and_then(|x| x.as_i64()).unwrap_or(0),
        unit_price_cents: v.get("unit_price_cents").and_then(|x| x.as_i64()).unwrap_or(0),
        seller_id: opt_text(v, "seller_id"),
    }
}

fn order_from_value(v: &Value, lines: Vec<OrderLineGql>) -> OrderGql {
    OrderGql {
        id: text(v, "id"),
        code: text(v, "code"),
        status: text(v, "status"),
        total_cents: v.get("total_cents").and_then(|x| x.as_i64()).unwrap_or(0),
        discount_cents: v.get("discount_cents").and_then(|x| x.as_i64()).unwrap_or(0),
        shipping_cents: v.get("shipping_cents").and_then(|x| x.as_i64()).unwrap_or(0),
        final_cents: v.get("final_cents").and_then(|x| x.as_i64()).unwrap_or(0),
        created_at: text(v, "created_at"),
        lines,
    }
}

fn clamp_page(limit: Option<i64>, page: Option<i64>) -> (i64, i64) {
    let limit = limit.unwrap_or(50).clamp(1, 200);
    let page = page.unwrap_or(1).max(1);
    (limit, (page - 1) * limit)
}

struct QueryRoot;

#[Object]
impl QueryRoot {
    /// Активни продукти с търсене (пълнотекстово по име) и филтър по категория
    /// (slug или record id). Пагинация с `limit` (1..200) и `page` (от 1).
    async fn products(
        &self,
        _ctx: &Context<'_>,
        q: Option<String>,
        category: Option<String>,
        limit: Option<i64>,
        page: Option<i64>,
    ) -> Result<ProductList, Error> {
        let (limit, skip) = clamp_page(limit, page);
        let mut clauses = vec!["active = true".to_string()];
        if let Some(q) = q.as_deref().map(str::trim).filter(|q| !q.is_empty()) {
            clauses.push(format!("name @1@ {}", sq(q)));
        }
        if let Some(cat) = category.as_deref().map(str::trim).filter(|c| !c.is_empty()) {
            let cid = if cat.contains(':') {
                cat.to_string()
            } else {
                let rows = query(&format!(
                    "SELECT id FROM category WHERE slug = {} LIMIT 1",
                    sq(cat)
                ))
                .await
                .map_err(db_error)?;
                rows.first()
                    .and_then(|v| v.get("id"))
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string()
            };
            if cid.is_empty() {
                return Ok(ProductList { total: 0, items: Vec::new() });
            }
            clauses.push(format!("category_id = type::record({})", sq(&cid)));
        }
        let where_sql = format!("WHERE {}", clauses.join(" AND "));

        let count_rows = query(&format!(
            "SELECT count() FROM product {} GROUP ALL",
            where_sql
        ))
        .await
        .map_err(db_error)?;
        let total = count_rows
            .first()
            .and_then(|v| v.get("count"))
            .and_then(|c| c.as_i64())
            .unwrap_or(0);

        let rows = query(&format!(
            "SELECT * FROM product {} ORDER BY created_at DESC LIMIT {} START {}",
            where_sql, limit, skip
        ))
        .await
        .map_err(db_error)?;
        Ok(ProductList {
            total,
            items: rows.iter().map(product_from_value).collect(),
        })
    }

    /// Един активен продукт по код (slug).
    async fn product(&self, _ctx: &Context<'_>, code: String) -> Result<Option<ProductGql>, Error> {
        let rows = query(&format!(
            "SELECT * FROM product WHERE code = {} AND active = true LIMIT 1",
            sq(code.trim())
        ))
        .await
        .map_err(db_error)?;
        Ok(rows.first().map(product_from_value))
    }

    /// Всички категории по име.
    async fn categories(&self, _ctx: &Context<'_>) -> Result<Vec<CategoryGql>, Error> {
        let rows = query("SELECT id, name, slug, description FROM category ORDER BY name ASC")
            .await
            .map_err(db_error)?;
        Ok(rows
            .iter()
            .map(|v| CategoryGql {
                id: text(v, "id"),
                name: text(v, "name"),
                slug: text(v, "slug"),
                description: text(v, "description"),
            })
            .collect())
    }

    /// Поръчки (всички статуси), най-новите първи, с редовете.
    async fn orders(
        &self,
        _ctx: &Context<'_>,
        status: Option<String>,
        limit: Option<i64>,
        page: Option<i64>,
    ) -> Result<OrderList, Error> {
        let (limit, skip) = clamp_page(limit, page);
        let mut clauses: Vec<String> = Vec::new();
        if let Some(st) = status.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            clauses.push(format!("status = {}", sq(st)));
        }
        let where_sql = if clauses.is_empty() {
            String::new()
        } else {
            format!("WHERE {}", clauses.join(" AND "))
        };

        let count_rows = query(&format!(
            "SELECT count() FROM orders {} GROUP ALL",
            where_sql
        ))
        .await
        .map_err(db_error)?;
        let total = count_rows
            .first()
            .and_then(|v| v.get("count"))
            .and_then(|c| c.as_i64())
            .unwrap_or(0);

        let rows = query(&format!(
            "SELECT * FROM orders {} ORDER BY created_at DESC LIMIT {} START {}",
            where_sql, limit, skip
        ))
        .await
        .map_err(db_error)?;
        let ids: Vec<String> = rows
            .iter()
            .filter_map(|v| v.get("id").and_then(|x| x.as_str()).map(String::from))
            .collect();
        let mut lines_by_order: std::collections::HashMap<String, Vec<OrderLineGql>> =
            std::collections::HashMap::new();
        if !ids.is_empty() {
            let in_list = ids
                .iter()
                .map(|id| format!("type::record({})", sq(id)))
                .collect::<Vec<_>>()
                .join(", ");
            let lrows = query(&format!(
                "SELECT * FROM order_line WHERE order_id IN [{}]",
                in_list
            ))
            .await
            .map_err(db_error)?;
            for lv in &lrows {
                if let Some(oid) = lv.get("order_id").and_then(|x| x.as_str()) {
                    lines_by_order
                        .entry(oid.to_string())
                        .or_default()
                        .push(line_from_value(lv));
                }
            }
        }
        let items = rows
            .iter()
            .map(|v| {
                let id = text(v, "id");
                let lines = lines_by_order.remove(&id).unwrap_or_default();
                order_from_value(v, lines)
            })
            .collect();
        Ok(OrderList { total, items })
    }

    /// Една поръчка по id с редовете ѝ.
    async fn order(&self, _ctx: &Context<'_>, id: String) -> Result<Option<OrderGql>, Error> {
        let Some(order) = crate::pages::order_api::load_order(&id)
            .await
            .map_err(|e| {
                tracing::warn!("graphql: load_order error: {}", e);
                Error::new("database error")
            })?
        else {
            return Ok(None);
        };
        let lines = order
            .lines
            .iter()
            .map(|l| OrderLineGql {
                product_id: l.product_id.clone(),
                variant_id: l.variant_id.clone(),
                quantity: l.quantity,
                unit_price_cents: l.unit_price_cents,
                seller_id: l.seller_id.clone(),
            })
            .collect();
        Ok(Some(OrderGql {
            id: order.id,
            code: order.code,
            status: order.status,
            total_cents: order.total_cents,
            discount_cents: order.discount_cents,
            shipping_cents: order.shipping_cents,
            final_cents: order.final_cents,
            created_at: order.created_at.unwrap_or_default(),
            lines,
        }))
    }
}

/// POST /api/v2/graphql — изпълнява GraphQL заявка (JSON `{query, variables, operationName}`).
pub async fn graphql(
    headers: HeaderMap,
    req: async_graphql_axum::GraphQLRequest,
) -> axum::response::Response {
    if let Err(code) = crate::server::rest::authenticate(&headers).await {
        return (
            code,
            axum::Json(serde_json::json!({ "errors": [{ "message": "unauthorized" }] })),
        )
            .into_response();
    }
    let response = schema().execute(req.into_inner()).await;
    async_graphql_axum::GraphQLResponse(async_graphql::BatchResponse::from(response))
        .into_response()
}

/// GET /api/v2/graphql — GraphQL Playground (интерактивна конзола).
/// Заявките от него изискват API ключ в хедърите (може да се зададе в Playground).
pub async fn playground() -> impl IntoResponse {
    (
        [(axum::http::header::CONTENT_TYPE, "text/html; charset=utf-8")],
        playground_source(GraphQLPlaygroundConfig::new("/api/v2/graphql")),
    )
}

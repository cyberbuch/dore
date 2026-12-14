#![cfg(feature = "server")]

//! Публичен REST API (ROADMAP 2.2) за ERP/склад интеграции.
//! Автентикация: `X-API-Key: <key>` или `Authorization: Bearer <key>`.
//! Само за четене — записите минават през админката.

use axum::http::{HeaderMap, StatusCode};
use axum::response::IntoResponse;
use axum::Json;
use serde_json::json;

use crate::db::query;
use crate::db_helpers::sq;

/// SHA-256 хеш на API ключа — така ключът не се съхранява в явен вид.
pub fn hash_key(key: &str) -> String {
    use sha2::Digest;
    hex::encode(sha2::Sha256::digest(key.trim().as_bytes()))
}

pub(crate) async fn authenticate(headers: &HeaderMap) -> std::result::Result<String, StatusCode> {
    let key = headers
        .get("x-api-key")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string())
        .or_else(|| {
            headers
                .get(axum::http::header::AUTHORIZATION)
                .and_then(|v| v.to_str().ok())
                .and_then(|s| s.strip_prefix("Bearer ").map(|s| s.to_string()))
        })
        .ok_or(StatusCode::UNAUTHORIZED)?;
    let hash = hash_key(&key);
    let rows = query(&format!(
        "SELECT id FROM api_key WHERE key_hash = {} AND active = true LIMIT 1",
        sq(&hash)
    ))
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let id = rows
        .first()
        .and_then(|v| v.get("id"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .ok_or(StatusCode::UNAUTHORIZED)?;
    let _ = query(&format!(
        "UPDATE api_key SET last_used_at = time::now() WHERE id = type::record({})",
        sq(&id)
    ))
    .await;
    Ok(id)
}

fn error_response(code: StatusCode) -> axum::response::Response {
    (code, Json(json!({ "error": code.canonical_reason().unwrap_or("error") }))).into_response()
}

fn parse_limit(params: &std::collections::HashMap<String, String>) -> i64 {
    params
        .get("limit")
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(50)
        .clamp(1, 200)
}

fn parse_page(params: &std::collections::HashMap<String, String>) -> i64 {
    params
        .get("page")
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(1)
        .max(1)
}

/// GET /api/v1/products?q=&limit=&page= — активни продукти.
pub async fn products(
    headers: HeaderMap,
    axum::extract::Query(params): axum::extract::Query<std::collections::HashMap<String, String>>,
) -> axum::response::Response {
    if let Err(code) = authenticate(&headers).await {
        return error_response(code);
    }
    let limit = parse_limit(&params);
    let skip = (parse_page(&params) - 1) * limit;
    let mut clauses = vec!["active = true".to_string()];
    if let Some(q) = params.get("q").map(|q| q.trim()).filter(|q| !q.is_empty()) {
        clauses.push(format!("string::contains(name, {})", sq(q)));
    }
    let where_sql = format!("WHERE {}", clauses.join(" AND "));

    let count_rows = match query(&format!(
        "SELECT count() FROM product {} GROUP ALL",
        where_sql
    ))
    .await
    {
        Ok(r) => r,
        Err(_) => return error_response(StatusCode::INTERNAL_SERVER_ERROR),
    };
    let total = count_rows
        .first()
        .and_then(|v| v.get("count"))
        .and_then(|c| c.as_i64())
        .unwrap_or(0);

    let rows = match query(&format!(
        "SELECT id, code, name, price_cents, stock_quantity, reserved_quantity, category_id, created_at \
         FROM product {} ORDER BY created_at DESC LIMIT {} START {}",
        where_sql, limit, skip
    ))
    .await
    {
        Ok(r) => r,
        Err(_) => return error_response(StatusCode::INTERNAL_SERVER_ERROR),
    };
    let items: Vec<serde_json::Value> = rows
        .iter()
        .map(|v| {
            json!({
                "id": v.get("id").and_then(|x| x.as_str()).unwrap_or(""),
                "code": v.get("code").and_then(|x| x.as_str()).unwrap_or(""),
                "name": v.get("name").and_then(|x| x.as_str()).unwrap_or(""),
                "price_cents": v.get("price_cents").and_then(|x| x.as_i64()).unwrap_or(0),
                "stock_quantity": v.get("stock_quantity").and_then(|x| x.as_i64()).unwrap_or(0),
                "reserved_quantity": v.get("reserved_quantity").and_then(|x| x.as_i64()).unwrap_or(0),
                "category_id": v.get("category_id").and_then(|x| x.as_str()),
                "created_at": v.get("created_at").and_then(|x| x.as_str()).unwrap_or(""),
            })
        })
        .collect();
    Json(json!({ "total": total, "items": items })).into_response()
}

/// GET /api/v1/orders?status=&limit=&page= — поръчки (всички статуси).
pub async fn orders(
    headers: HeaderMap,
    axum::extract::Query(params): axum::extract::Query<std::collections::HashMap<String, String>>,
) -> axum::response::Response {
    if let Err(code) = authenticate(&headers).await {
        return error_response(code);
    }
    let limit = parse_limit(&params);
    let skip = (parse_page(&params) - 1) * limit;
    let mut clauses: Vec<String> = Vec::new();
    if let Some(st) = params.get("status").map(|s| s.trim()).filter(|s| !s.is_empty()) {
        clauses.push(format!("status = {}", sq(st)));
    }
    let where_sql = if clauses.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", clauses.join(" AND "))
    };

    let rows = match query(&format!(
        "SELECT id, code, status, total_cents, discount_cents, shipping_cents, final_cents, created_at \
         FROM orders {} ORDER BY created_at DESC LIMIT {} START {}",
        where_sql, limit, skip
    ))
    .await
    {
        Ok(r) => r,
        Err(_) => return error_response(StatusCode::INTERNAL_SERVER_ERROR),
    };
    let items: Vec<serde_json::Value> = rows
        .iter()
        .map(|v| {
            json!({
                "id": v.get("id").and_then(|x| x.as_str()).unwrap_or(""),
                "code": v.get("code").and_then(|x| x.as_str()).unwrap_or(""),
                "status": v.get("status").and_then(|x| x.as_str()).unwrap_or(""),
                "total_cents": v.get("total_cents").and_then(|x| x.as_i64()).unwrap_or(0),
                "discount_cents": v.get("discount_cents").and_then(|x| x.as_i64()).unwrap_or(0),
                "shipping_cents": v.get("shipping_cents").and_then(|x| x.as_i64()).unwrap_or(0),
                "final_cents": v.get("final_cents").and_then(|x| x.as_i64()).unwrap_or(0),
                "created_at": v.get("created_at").and_then(|x| x.as_str()).unwrap_or(""),
            })
        })
        .collect();
    Json(json!({ "items": items })).into_response()
}

/// GET /api/v1/orders/{id} — пълна поръчка с редове и адрес.
pub async fn order_detail(
    headers: HeaderMap,
    axum::extract::Path(id): axum::extract::Path<String>,
) -> axum::response::Response {
    if let Err(code) = authenticate(&headers).await {
        return error_response(code);
    }
    match crate::pages::order_api::load_order(&id).await {
        Ok(Some(order)) => Json(json!(order)).into_response(),
        Ok(None) => error_response(StatusCode::NOT_FOUND),
        Err(_) => error_response(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

use crate::models::{Pagination, Review, ReviewList};
use serde::{Deserialize, Serialize};
use dioxus::prelude::*;
use serde_json::Value;

fn review_from(v: &Value) -> Option<Review> {
    Some(Review {
        id: v.get("id")?.as_str()?.to_string(),
        user_id: v.get("user_id").and_then(|x| x.as_str()).unwrap_or("").to_string(),
        product_id: v
            .get("product_id")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string(),
        rating: v.get("rating").and_then(|x| x.as_i64()).unwrap_or(0),
        comment: v
            .get("comment")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string(),
        author: v
            .get("author")
            .and_then(|x| x.as_str())
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string()),
        // Стари записи без полето = одобрени.
        approved: v.get("approved").and_then(|x| x.as_bool()).unwrap_or(true),
        verified: v.get("verified").and_then(|x| x.as_bool()).unwrap_or(false),
    })
}

/// Има ли потребителят платена/изпълнена поръчка, съдържаща продукта.
#[cfg(feature = "server")]
async fn has_paid_order_with(product_id: &str, uid: &str) -> bool {
    use crate::db::query;
    use crate::db_helpers::sq;
    // Две стъпки: IN (subquery) с record-и не match-ва в SurrealDB.
    let orders = query(&format!(
        "SELECT id FROM orders WHERE user_id = type::record({}) AND status IN ['paid', 'in-progress', 'done']",
        sq(uid)
    ))
    .await
    .unwrap_or_default();
    if orders.is_empty() {
        return false;
    }
    let ids = orders
        .iter()
        .filter_map(|v| v.get("id").and_then(|x| x.as_str()))
        .map(|i| format!("type::record({})", sq(i)))
        .collect::<Vec<_>>()
        .join(", ");
    let rows = query(&format!(
        "SELECT count() FROM order_line WHERE product_id = type::record({}) AND order_id IN [{}] GROUP ALL",
        sq(product_id),
        ids
    ))
    .await
    .ok()
    .and_then(|r| r.first().and_then(|v| v.get("count")).and_then(|c| c.as_i64()))
    .unwrap_or(0);
    rows > 0
}

/// Пресмята средната оценка и броя рецензии на продукта.
#[cfg(feature = "server")]
async fn refresh_product_rating(product_id: &str) -> Result<(), String> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let rows = query(&format!(
        "SELECT count() AS cnt, math::mean(rating) AS avg FROM review \
         WHERE product_id = type::record({}) AND approved = true GROUP ALL",
        sq(product_id)
    ))
    .await
    .map_err(|e| e.to_string())?;
    let (count, avg) = rows
        .first()
        .map(|v| {
            (
                v.get("cnt").and_then(|c| c.as_f64()).unwrap_or(0.0) as i64,
                v.get("avg").and_then(|c| c.as_f64()).unwrap_or(0.0),
            )
        })
        .unwrap_or((0, 0.0));

    query(&format!(
        "UPDATE product SET avg_rating = {}, review_count = {} WHERE id = type::record({})",
        avg,
        count,
        sq(product_id)
    ))
    .await
    .map_err(|e| e.to_string())?;
    Ok(())
}

fn display_author(name: Option<&str>, email: &str) -> String {
    match name {
        Some(n) if !n.trim().is_empty() => n.trim().to_string(),
        _ => email.split('@').next().unwrap_or(email).to_string(),
    }
}

#[server]
pub async fn list_reviews(
    product_id: String,
    page: i64,
    limit: i64,
) -> Result<ReviewList, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let count_rows = query(&format!(
        "SELECT count() FROM review WHERE product_id = type::record({}) AND approved = true GROUP ALL",
        sq(&product_id)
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

    let rows = query(&format!(
        "SELECT * FROM review WHERE product_id = type::record({}) AND approved = true \
         ORDER BY created_at DESC LIMIT {} START {}",
        sq(&product_id),
        limit,
        skip
    ))
    .await
    .map_err(ServerFnError::new)?;

    Ok(ReviewList {
        items: rows.iter().filter_map(review_from).collect(),
        pagination: Pagination {
            page,
            limit,
            total,
            total_pages,
        },
    })
}

#[server]
pub async fn create_review(
    token: String,
    product_id: String,
    rating: i64,
    comment: String,
) -> Result<Review, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let user = crate::server::guard::require_user(&token).await?;
    if !(1..=5).contains(&rating) {
        return Err(ServerFnError::new("err.review_rating"));
    }
    let uid = user.id.clone().unwrap_or_default();
    let author = display_author(user.name.as_deref(), &user.email);

    // Една рецензия на потребител и продукт — повторен опит обновява.
    let existing = query(&format!(
        "SELECT id FROM review WHERE user_id = type::record({}) AND product_id = type::record({}) LIMIT 1",
        sq(&uid),
        sq(&product_id)
    ))
    .await
    .map_err(ServerFnError::new)?;

    let rows = if let Some(row) = existing.first() {
        let rid = row.get("id").and_then(|x| x.as_str()).unwrap_or("");
        query(&format!(
            "UPDATE review SET rating = {}, comment = {}, author = {}, approved = false WHERE id = type::record({})",
            rating,
            sq(comment.trim()),
            sq(&author),
            sq(rid)
        ))
        .await
        .map_err(ServerFnError::new)?
    } else {
        let verified = has_paid_order_with(&product_id, &uid).await;
        query(&format!(
            "CREATE review SET user_id = type::record({}), product_id = type::record({}), \
             rating = {}, comment = {}, author = {}, approved = false, verified = {}, created_at = time::now()",
            sq(&uid),
            sq(&product_id),
            rating,
            sq(comment.trim()),
            sq(&author),
            verified
        ))
        .await
        .map_err(ServerFnError::new)?
    };

    refresh_product_rating(&product_id)
        .await
        .map_err(ServerFnError::new)?;

    rows.first()
        .and_then(review_from)
        .ok_or_else(|| ServerFnError::new("err.generic"))
}

#[server]
pub async fn update_review(
    token: String,
    review_id: String,
    rating: i64,
    comment: String,
) -> Result<Review, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let user = crate::server::guard::require_user(&token).await?;
    let uid = user.id.clone().unwrap_or_default();
    if !(1..=5).contains(&rating) {
        return Err(ServerFnError::new("err.review_rating"));
    }

    let owned = query(&format!(
        "SELECT id FROM review WHERE id = type::record({}) AND user_id = type::record({}) LIMIT 1",
        sq(&review_id),
        sq(&uid)
    ))
    .await
    .map_err(ServerFnError::new)?;
    if owned.is_empty() {
        return Err(ServerFnError::new("err.forbidden"));
    }

    let rows = query(&format!(
        "UPDATE review SET rating = {}, comment = {}, approved = false WHERE id = type::record({})",
        rating,
        sq(comment.trim()),
        sq(&review_id)
    ))
    .await
    .map_err(ServerFnError::new)?;

    // Извличаме идентификатора на продукта — за преизчисление на оценката.
    let pid = rows
        .first()
        .and_then(|v| v.get("product_id"))
        .and_then(|x| x.as_str())
        .map(|s| s.to_string());
    if let Some(pid) = pid {
        refresh_product_rating(&pid)
            .await
            .map_err(ServerFnError::new)?;
    }

    rows.first()
        .and_then(review_from)
        .ok_or_else(|| ServerFnError::new("err.generic"))
}

#[server]
pub async fn delete_review(token: String, review_id: String) -> Result<(), ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let user = crate::server::guard::require_user(&token).await?;
    let uid = user.id.clone().unwrap_or_default();

    let is_admin = user.role == crate::models::ROLE_ADMIN;
    let rows = if is_admin {
        query(&format!(
            "SELECT product_id FROM review WHERE id = type::record({}) LIMIT 1",
            sq(&review_id)
        ))
        .await
        .map_err(ServerFnError::new)?
    } else {
        query(&format!(
            "SELECT product_id FROM review WHERE id = type::record({}) AND user_id = type::record({}) LIMIT 1",
            sq(&review_id),
            sq(&uid)
        ))
        .await
        .map_err(ServerFnError::new)?
    };
    let pid = rows
        .first()
        .and_then(|v| v.get("product_id"))
        .and_then(|x| x.as_str())
        .map(|s| s.to_string());
    if pid.is_none() {
        return Err(ServerFnError::new("err.forbidden"));
    }

    query(&format!("DELETE review WHERE id = type::record({})", sq(&review_id)))
        .await
        .map_err(ServerFnError::new)?;
    refresh_product_rating(&pid.unwrap())
        .await
        .map_err(ServerFnError::new)?;
    Ok(())
}

// ---------- Модерация на ревюта (админ) ----------

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct AdminReviewRow {
    #[serde(flatten)]
    pub review: Review,
    pub product_code: String,
    pub product_name: String,
    pub user_email: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct AdminReviewList {
    pub items: Vec<AdminReviewRow>,
    pub pagination: Pagination,
}

#[server]
pub async fn admin_list_reviews(
    token: String,
    filter: Option<String>,
    page: i64,
    limit: i64,
) -> Result<AdminReviewList, ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    crate::server::guard::require_perm(&token, "content").await?;

    let where_sql = match filter.as_deref() {
        Some("pending") => "WHERE approved = false".to_string(),
        Some("approved") => "WHERE approved = true".to_string(),
        _ => String::new(),
    };

    let count_rows = query(&format!(
        "SELECT count() FROM review {} GROUP ALL",
        where_sql
    ))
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
        "SELECT * FROM review {} ORDER BY created_at DESC LIMIT {} START {}",
        where_sql, limit, skip
    ))
    .await
    .map_err(ServerFnError::new)?;

    // Продукти и потребители за контекста.
    let pids: Vec<String> = rows
        .iter()
        .filter_map(|v| v.get("product_id").and_then(|x| x.as_str()).map(String::from))
        .collect();
    let uids: Vec<String> = rows
        .iter()
        .filter_map(|v| v.get("user_id").and_then(|x| x.as_str()).map(String::from))
        .collect();
    let mut prods: std::collections::HashMap<String, (String, String)> = Default::default();
    if !pids.is_empty() {
        let list = pids.iter().map(|i| format!("type::record({})", sq(i))).collect::<Vec<_>>().join(", ");
        if let Ok(pr) = query(&format!("SELECT id, code, name FROM product WHERE id IN [{}]", list)).await {
            for v in pr.iter() {
                if let Some(id) = v.get("id").and_then(|x| x.as_str()) {
                    prods.insert(
                        crate::models::record_key(id).to_string(),
                        (
                            v.get("code").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                            v.get("name").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                        ),
                    );
                }
            }
        }
    }
    let mut users: std::collections::HashMap<String, String> = Default::default();
    if !uids.is_empty() {
        let list = uids.iter().map(|i| format!("type::record({})", sq(i))).collect::<Vec<_>>().join(", ");
        if let Ok(ur) = query(&format!("SELECT id, email FROM user WHERE id IN [{}]", list)).await {
            for v in ur.iter() {
                if let Some(id) = v.get("id").and_then(|x| x.as_str()) {
                    users.insert(
                        crate::models::record_key(id).to_string(),
                        v.get("email").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                    );
                }
            }
        }
    }

    let items = rows
        .iter()
        .filter_map(|v| {
            let r = review_from(v)?;
            let (pcode, pname) = prods
                .get(crate::models::record_key(&r.product_id))
                .cloned()
                .unwrap_or_default();
            Some(AdminReviewRow {
                user_email: users
                    .get(crate::models::record_key(&r.user_id))
                    .cloned()
                    .unwrap_or_default(),
                product_code: pcode,
                product_name: pname,
                review: r,
            })
        })
        .collect();

    Ok(AdminReviewList {
        items,
        pagination: Pagination {
            page,
            limit,
            total,
            total_pages,
        },
    })
}

/// Одобряване/отхвърляне на ревю (при отхвърляне остава невидимо публично).
#[server]
pub async fn admin_set_review_approved(
    token: String,
    review_id: String,
    approved: bool,
) -> Result<(), ServerFnError> {
    use crate::db::query;
    use crate::db_helpers::sq;

    crate::server::guard::require_perm(&token, "content").await?;
    let rows = query(&format!(
        "UPDATE review SET approved = {} WHERE id = type::record({}) RETURN AFTER",
        approved,
        sq(&review_id)
    ))
    .await
    .map_err(ServerFnError::new)?;
    if let Some(v) = rows.first() {
        if let Some(pid) = v.get("product_id").and_then(|x| x.as_str()) {
            refresh_product_rating(pid)
                .await
                .map_err(ServerFnError::new)?;
        }
    }
    Ok(())
}

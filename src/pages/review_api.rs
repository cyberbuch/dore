use crate::models::{Pagination, Review, ReviewList};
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
    })
}

/// Пресмята средната оценка и броя рецензии на продукта.
#[cfg(feature = "server")]
async fn refresh_product_rating(product_id: &str) -> Result<(), String> {
    use crate::db::query;
    use crate::db_helpers::sq;

    let rows = query(&format!(
        "SELECT count() AS cnt, math::mean(rating) AS avg FROM review \
         WHERE product_id = type::thing({}) GROUP ALL",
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
        "UPDATE product SET avg_rating = {}, review_count = {} WHERE id = type::thing({})",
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
        "SELECT count() FROM review WHERE product_id = type::thing({}) GROUP ALL",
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
        "SELECT * FROM review WHERE product_id = type::thing({}) \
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
        "SELECT id FROM review WHERE user_id = type::thing({}) AND product_id = type::thing({}) LIMIT 1",
        sq(&uid),
        sq(&product_id)
    ))
    .await
    .map_err(ServerFnError::new)?;

    let rows = if let Some(row) = existing.first() {
        let rid = row.get("id").and_then(|x| x.as_str()).unwrap_or("");
        query(&format!(
            "UPDATE review SET rating = {}, comment = {}, author = {} WHERE id = type::thing({})",
            rating,
            sq(comment.trim()),
            sq(&author),
            sq(rid)
        ))
        .await
        .map_err(ServerFnError::new)?
    } else {
        query(&format!(
            "CREATE review SET user_id = type::thing({}), product_id = type::thing({}), \
             rating = {}, comment = {}, author = {}, created_at = time::now()",
            sq(&uid),
            sq(&product_id),
            rating,
            sq(comment.trim()),
            sq(&author)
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
        "SELECT id FROM review WHERE id = type::thing({}) AND user_id = type::thing({}) LIMIT 1",
        sq(&review_id),
        sq(&uid)
    ))
    .await
    .map_err(ServerFnError::new)?;
    if owned.is_empty() {
        return Err(ServerFnError::new("err.forbidden"));
    }

    let rows = query(&format!(
        "UPDATE review SET rating = {}, comment = {} WHERE id = type::thing({})",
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

    let rows = query(&format!(
        "SELECT product_id FROM review WHERE id = type::thing({}) AND user_id = type::thing({}) LIMIT 1",
        sq(&review_id),
        sq(&uid)
    ))
    .await
    .map_err(ServerFnError::new)?;
    let pid = rows
        .first()
        .and_then(|v| v.get("product_id"))
        .and_then(|x| x.as_str())
        .map(|s| s.to_string());
    if pid.is_none() {
        return Err(ServerFnError::new("err.forbidden"));
    }

    query(&format!("DELETE review WHERE id = type::thing({})", sq(&review_id)))
        .await
        .map_err(ServerFnError::new)?;
    refresh_product_rating(&pid.unwrap())
        .await
        .map_err(ServerFnError::new)?;
    Ok(())
}

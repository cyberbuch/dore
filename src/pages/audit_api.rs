use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

// Audit log на действията в админката (ROADMAP 2.5).

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct AdminActionRow {
    pub id: String,
    pub user_email: String,
    pub action: String,
    pub target: String,
    pub details: String,
    pub created_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct AdminActionList {
    pub items: Vec<AdminActionRow>,
    pub pagination: crate::models::Pagination,
}

/// Списък с действия — само за администратор.
#[server]
pub async fn admin_actions_list(
    token: String,
    page: i64,
) -> Result<AdminActionList, ServerFnError> {
    use crate::db::query;

    crate::server::guard::require_admin(&token).await?;
    let limit = 20i64;
    let count_rows = query("SELECT count() FROM admin_action GROUP ALL")
        .await
        .map_err(ServerFnError::new)?;
    let total = count_rows
        .first()
        .and_then(|v| v.get("count"))
        .and_then(|c| c.as_i64())
        .unwrap_or(0);
    let total_pages = ((total as f64) / (limit as f64)).ceil() as i64;
    let mut page = page.max(1);
    if total_pages > 0 && page > total_pages {
        page = total_pages;
    }
    let rows = query(&format!(
        "SELECT id, user_email, action, target, details, created_at FROM admin_action \
         ORDER BY created_at DESC LIMIT {} START {}",
        limit,
        (page - 1) * limit
    ))
    .await
    .map_err(ServerFnError::new)?;

    Ok(AdminActionList {
        items: rows
            .iter()
            .map(|v| AdminActionRow {
                id: v.get("id").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                user_email: v
                    .get("user_email")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string(),
                action: v.get("action").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                target: v.get("target").and_then(|x| x.as_str()).unwrap_or("").to_string(),
                details: v
                    .get("details")
                    .and_then(|x| x.as_str())
                    .unwrap_or("")
                    .to_string(),
                created_at: v
                    .get("created_at")
                    .and_then(|x| x.as_str())
                    .map(|s| s.to_string()),
            })
            .collect(),
        pagination: crate::models::Pagination {
            page,
            limit,
            total,
            total_pages,
        },
    })
}

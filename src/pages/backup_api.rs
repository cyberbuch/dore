use dioxus::prelude::*;

// Резервни копия (ROADMAP Фаза 3): backup в R2 + локални скриптове.

/// Прави пълен JSON backup и го качва в R2 (папка backups/). Връща URL.
#[server]
pub async fn backup_to_r2(token: String) -> Result<String, ServerFnError> {
    crate::server::guard::require_admin(&token).await?;
    let dump = crate::server::backup::dump_json()
        .await
        .map_err(ServerFnError::new)?;
    let name = format!(
        "doshop-{}.json",
        crate::models::unix_now()
    );
    let url = crate::server::r2::upload_backup(&name, dump.as_bytes())
        .await
        .map_err(ServerFnError::new)?;
    crate::server::guard::log_admin_action(&token, "backup.r2", &name, "").await;
    Ok(url)
}

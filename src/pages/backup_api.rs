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

// ---------- S3 архивиране на базата (таб „S3 архивиране“ в Настройки) ----------

/// Настройки на S3-съвместимо хранилище за backup на базата
/// (AWS S3, MinIO, Cloudflare R2 и др.). Пазят се в таблица `setting`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct BackupS3Settings {
    pub endpoint: String,
    pub region: String,
    pub bucket: String,
    pub access_key_id: String,
    pub secret_access_key: String,
    pub prefix: String,
}

#[cfg(feature = "server")]
pub async fn load_backup_s3_settings() -> BackupS3Settings {
    use crate::db::query;

    let rows = query("SELECT `key`, `value` FROM setting")
        .await
        .unwrap_or_default();
    let mut s = BackupS3Settings::default();
    for r in &rows {
        let key = r.get("key").and_then(|x| x.as_str()).unwrap_or("");
        let val = r
            .get("value")
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        match key {
            "backup_s3_endpoint" => s.endpoint = val,
            "backup_s3_region" => s.region = val,
            "backup_s3_bucket" => s.bucket = val,
            "backup_s3_access_key" => s.access_key_id = val,
            "backup_s3_secret_key" => s.secret_access_key = val,
            "backup_s3_prefix" => s.prefix = val,
            _ => {}
        }
    }
    if s.region.trim().is_empty() {
        s.region = "us-east-1".to_string();
    }
    if s.prefix.trim().is_empty() {
        s.prefix = "backups/".to_string();
    }
    s
}

#[server]
pub async fn get_backup_s3_settings(token: String) -> Result<BackupS3Settings, ServerFnError> {
    crate::server::guard::require_admin(&token).await?;
    Ok(load_backup_s3_settings().await)
}

#[server]
pub async fn save_backup_s3_settings(
    token: String,
    settings: BackupS3Settings,
) -> Result<(), ServerFnError> {
    use crate::db::query;

    crate::server::guard::require_admin(&token).await?;
    let endpoint = settings.endpoint.trim().trim_end_matches('/').to_string();
    if !endpoint.is_empty() && !(endpoint.starts_with("http://") || endpoint.starts_with("https://")) {
        return Err(ServerFnError::new("err.s3_endpoint_invalid"));
    }
    let region = settings.region.trim().to_string();
    let prefix = settings.prefix.trim().to_string();
    let statements = vec![
        crate::pages::invoice_api::upsert_setting("backup_s3_endpoint", &endpoint),
        crate::pages::invoice_api::upsert_setting(
            "backup_s3_region",
            if region.is_empty() { "us-east-1" } else { &region },
        ),
        crate::pages::invoice_api::upsert_setting("backup_s3_bucket", settings.bucket.trim()),
        crate::pages::invoice_api::upsert_setting(
            "backup_s3_access_key",
            settings.access_key_id.trim(),
        ),
        crate::pages::invoice_api::upsert_setting(
            "backup_s3_secret_key",
            settings.secret_access_key.trim(),
        ),
        crate::pages::invoice_api::upsert_setting(
            "backup_s3_prefix",
            if prefix.is_empty() { "backups/" } else { &prefix },
        ),
    ];
    for sql in statements {
        query(&sql).await.map_err(ServerFnError::new)?;
    }
    crate::server::guard::log_admin_action(&token, "settings.backup_s3", &endpoint, "").await;
    Ok(())
}

/// Прави пълен JSON backup и го качва в настроеното S3 хранилище.
/// Връща URL на обекта (по него може да се свали/провери).
#[server]
pub async fn backup_to_s3(token: String) -> Result<String, ServerFnError> {
    crate::server::guard::require_admin(&token).await?;
    let s = load_backup_s3_settings().await;
    if s.endpoint.trim().is_empty()
        || s.bucket.trim().is_empty()
        || s.access_key_id.trim().is_empty()
        || s.secret_access_key.trim().is_empty()
    {
        return Err(ServerFnError::new("err.s3_not_configured"));
    }
    let dump = crate::server::backup::dump_json()
        .await
        .map_err(ServerFnError::new)?;
    if dump.len() > crate::server::r2::MAX_BACKUP_BYTES {
        return Err(ServerFnError::new("err.backup_too_large"));
    }
    let name = format!("doshop-{}.json", crate::models::unix_now());
    let prefix = s.prefix.trim();
    let key = if prefix.is_empty() {
        name.clone()
    } else if prefix.ends_with('/') {
        format!("{}{}", prefix, name)
    } else {
        format!("{}/{}", prefix, name)
    };
    let target = crate::server::r2::S3Target::new(
        &s.endpoint,
        &s.bucket,
        &s.region,
        &s.access_key_id,
        &s.secret_access_key,
    );
    crate::server::r2::s3_put_object(&target, &key, "application/json", dump.as_bytes())
        .await
        .map_err(ServerFnError::new)?;
    crate::server::guard::log_admin_action(&token, "backup.s3", &key, "").await;
    Ok(format!("{}/{}/{}", target.endpoint, target.bucket, key))
}

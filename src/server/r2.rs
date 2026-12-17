//! Качване на продуктови изображения в Cloudflare R2 (S3 API, SigV4).
//!
//! Настройките (акаунт, ключове, bucket, публичен адрес) се редактират в
//! админ панела → Настройки и се пазят в таблица `setting`; тук само се
//! четат при всяко качване.

#![cfg(feature = "server")]

use crate::pages::admin_api::R2Settings;
use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};

pub const MAX_IMAGE_BYTES: usize = 5 * 1024 * 1024;

struct R2Config {
    endpoint: String,
    authority: String,
    bucket: String,
    access_key: String,
    secret_key: String,
    public_base: String,
}

impl R2Config {
    async fn load() -> Option<Self> {
        let settings = crate::pages::admin_api::load_r2_settings().await.ok()?;
        Self::from_settings(&settings)
    }

    fn from_settings(settings: &R2Settings) -> Option<Self> {
        let account = non_empty(&settings.account_id)?;
        let access_key = non_empty(&settings.access_key_id)?;
        let secret_key = non_empty(&settings.secret_access_key)?;
        let bucket = non_empty(&settings.bucket)?;
        let public_base = non_empty(&settings.public_base_url)?;
        let endpoint = non_empty(&settings.endpoint)
            .unwrap_or_else(|| format!("https://{}.r2.cloudflarestorage.com", account));
        let endpoint = endpoint.trim_end_matches('/').to_string();
        let authority = endpoint
            .split_once("://")
            .map(|(_, rest)| rest)
            .unwrap_or(&endpoint)
            .to_string();
        Some(Self {
            endpoint,
            authority,
            bucket,
            access_key,
            secret_key,
            public_base: public_base.trim_end_matches('/').to_string(),
        })
    }
}

fn non_empty(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// Качва изображение и връща публичния му URL. Грешките са ключове err.*.
/// Максимален размер на backup дъмп (100 MB).
pub const MAX_BACKUP_BYTES: usize = 100 * 1024 * 1024;

/// Качва JSON backup в R2 в папката `backups/` — същата кофа като снимките.
pub async fn upload_backup(file_name: &str, bytes: &[u8]) -> Result<String, &'static str> {
    let config = R2Config::load().await.ok_or("err.r2_not_configured")?;
    if bytes.is_empty() {
        return Err("err.backup_empty");
    }
    if bytes.len() > MAX_BACKUP_BYTES {
        return Err("err.backup_too_large");
    }
    let key = format!("backups/{}", file_name);
    put_object(&config, &key, "application/json", bytes).await?;
    Ok(format!("{}/{}", config.public_base, key))
}

pub async fn upload_product_image(
    file_name: &str,
    content_type: &str,
    bytes: &[u8],
) -> Result<String, &'static str> {
    let ext = extension_for(content_type, file_name).ok_or("err.image_type")?;
    if bytes.is_empty() {
        return Err("err.image_data");
    }
    if bytes.len() > MAX_IMAGE_BYTES {
        return Err("err.image_too_large");
    }
    let config = R2Config::load().await.ok_or("err.r2_not_configured")?;
    let key = format!(
        "products/{}-{}.{}",
        crate::models::unix_now(),
        crate::models::random_alnum(8).to_lowercase(),
        ext
    );
    put_object(&config, &key, content_type, bytes).await?;
    Ok(format!("{}/{}", config.public_base, key))
}

fn extension_for(content_type: &str, file_name: &str) -> Option<&'static str> {
    let mime = content_type
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    match mime.as_str() {
        "image/jpeg" | "image/jpg" => Some("jpg"),
        "image/png" => Some("png"),
        "image/webp" => Some("webp"),
        "image/avif" => Some("avif"),
        "image/gif" => Some("gif"),
        _ => match file_name
            .rsplit('.')
            .next()
            .map(|e| e.to_ascii_lowercase())
            .as_deref()
        {
            Some("jpg") | Some("jpeg") => Some("jpg"),
            Some("png") => Some("png"),
            Some("webp") => Some("webp"),
            Some("avif") => Some("avif"),
            Some("gif") => Some("gif"),
            _ => None,
        },
    }
}

/// Цел за S3 PUT (SigV4, path-style) — обща за Cloudflare R2 и за backup S3.
pub struct S3Target {
    pub endpoint: String,
    pub authority: String,
    pub bucket: String,
    pub region: String,
    pub access_key: String,
    pub secret_key: String,
}

impl S3Target {
    pub fn new(
        endpoint: &str,
        bucket: &str,
        region: &str,
        access_key: &str,
        secret_key: &str,
    ) -> Self {
        let endpoint = endpoint.trim().trim_end_matches('/').to_string();
        let authority = endpoint
            .split_once("://")
            .map(|(_, rest)| rest)
            .unwrap_or(&endpoint)
            .to_string();
        Self {
            endpoint,
            authority,
            bucket: bucket.trim().to_string(),
            region: if region.trim().is_empty() {
                "us-east-1".to_string()
            } else {
                region.trim().to_string()
            },
            access_key: access_key.trim().to_string(),
            secret_key: secret_key.trim().to_string(),
        }
    }
}

async fn put_object(
    config: &R2Config,
    key: &str,
    content_type: &str,
    bytes: &[u8],
) -> Result<(), &'static str> {
    let target = S3Target::new(
        &config.endpoint,
        &config.bucket,
        "auto",
        &config.access_key,
        &config.secret_key,
    );
    s3_put_object(&target, key, content_type, bytes)
        .await
        .map_err(|_| "err.image_upload")
}

/// PUT обект в S3-съвместимо хранилище (AWS SigV4, path-style).
pub async fn s3_put_object(
    target: &S3Target,
    key: &str,
    content_type: &str,
    bytes: &[u8],
) -> Result<(), &'static str> {
    let url = format!("{}/{}/{}", target.endpoint, target.bucket, key);
    let payload_hash = sha256_hex(bytes);
    let amz_date = amz_date_now();
    let date = &amz_date[..8];
    let path = format!("/{}/{}", target.bucket, key);

    let headers = [
        ("host", target.authority.as_str()),
        ("x-amz-content-sha256", payload_hash.as_str()),
        ("x-amz-date", amz_date.as_str()),
    ];
    let signed_headers = "host;x-amz-content-sha256;x-amz-date";
    let canonical = canonical_request("PUT", &path, &headers, signed_headers, &payload_hash);
    let scope = format!("{}/{}/s3/aws4_request", date, target.region);
    let string_to_sign = format!(
        "AWS4-HMAC-SHA256\n{}\n{}\n{}",
        amz_date,
        scope,
        sha256_hex(canonical.as_bytes())
    );
    let key_bytes = signing_key(&target.secret_key, date, &target.region, "s3");
    let signature = hex::encode(hmac_sha256(&key_bytes, string_to_sign.as_bytes()));
    let authorization = format!(
        "AWS4-HMAC-SHA256 Credential={}/{}, SignedHeaders={}, Signature={}",
        target.access_key, scope, signed_headers, signature
    );

    let response = reqwest::Client::new()
        .put(&url)
        .header("x-amz-date", &amz_date)
        .header("x-amz-content-sha256", &payload_hash)
        .header("content-type", content_type)
        .header("authorization", authorization)
        .body(bytes.to_vec())
        .send()
        .await
        .map_err(|e| {
            tracing::warn!("S3 upload failed: {}", e);
            "err.s3_upload_failed"
        })?;

    let status = response.status();
    if !status.is_success() {
        let body: String = response.text().await.unwrap_or_default();
        tracing::warn!(
            "S3 upload rejected: {} {}",
            status,
            body.chars().take(300).collect::<String>()
        );
        return Err("err.s3_upload_failed");
    }
    Ok(())
}

fn amz_date_now() -> String {
    let secs = crate::models::unix_now();
    let days = secs.div_euclid(86400);
    let rem = secs.rem_euclid(86400);
    let (y, m, d) = crate::models::civil_from_days(days);
    format!(
        "{:04}{:02}{:02}T{:02}{:02}{:02}Z",
        y,
        m,
        d,
        rem / 3600,
        (rem % 3600) / 60,
        rem % 60
    )
}

fn sha256_hex(data: &[u8]) -> String {
    hex::encode(Sha256::digest(data))
}

fn hmac_sha256(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut mac =
        Hmac::<Sha256>::new_from_slice(key).expect("HMAC приема ключ с произволна дължина");
    mac.update(data);
    mac.finalize().into_bytes().to_vec()
}

fn signing_key(secret: &str, date: &str, region: &str, service: &str) -> Vec<u8> {
    let k_date = hmac_sha256(format!("AWS4{}", secret).as_bytes(), date.as_bytes());
    let k_region = hmac_sha256(&k_date, region.as_bytes());
    let k_service = hmac_sha256(&k_region, service.as_bytes());
    hmac_sha256(&k_service, b"aws4_request")
}

fn canonical_request(
    method: &str,
    uri: &str,
    headers: &[(&str, &str)],
    signed: &str,
    payload_hash: &str,
) -> String {
    let mut canonical_headers = String::new();
    for (name, value) in headers {
        canonical_headers.push_str(name);
        canonical_headers.push(':');
        canonical_headers.push_str(value);
        canonical_headers.push('\n');
    }
    format!(
        "{}\n{}\n\n{}\n{}\n{}",
        method, uri, canonical_headers, signed, payload_hash
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn s3_target_parses_authority_and_defaults_region() {
        let t = S3Target::new("https://s3.eu-central-1.amazonaws.com/", "bkt", "", "AK", "SK");
        assert_eq!(t.endpoint, "https://s3.eu-central-1.amazonaws.com");
        assert_eq!(t.authority, "s3.eu-central-1.amazonaws.com");
        assert_eq!(t.region, "us-east-1");
        assert_eq!(t.bucket, "bkt");
        let t2 = S3Target::new("http://minio:9000", "b", "auto", " a ", " s ");
        assert_eq!(t2.authority, "minio:9000");
        assert_eq!(t2.region, "auto");
        assert_eq!(t2.access_key, "a");
    }

    #[test]
    fn sigv4_matches_aws_documented_example() {
        // AWS SigV4 пример за GET Object (docs: sigv4-create-canonical-request).
        let payload_hash = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
        let headers = [
            ("host", "examplebucket.s3.amazonaws.com"),
            ("range", "bytes=0-9"),
            ("x-amz-content-sha256", payload_hash),
            ("x-amz-date", "20130524T000000Z"),
        ];
        let signed = "host;range;x-amz-content-sha256;x-amz-date";
        let canonical = canonical_request("GET", "/test.txt", &headers, signed, payload_hash);
        let canonical_hash = sha256_hex(canonical.as_bytes());
        assert_eq!(
            canonical_hash,
            "7344ae5b7ee6c3e7e6b0fe0640412a37625d1fbfff95c48bbb2dc43964946972"
        );
        let string_to_sign = format!(
            "AWS4-HMAC-SHA256\n20130524T000000Z\n20130524/us-east-1/s3/aws4_request\n{}",
            canonical_hash
        );
        let key = signing_key(
            "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY",
            "20130524",
            "us-east-1",
            "s3",
        );
        assert_eq!(
            hex::encode(hmac_sha256(&key, string_to_sign.as_bytes())),
            "f0e8bdb87c964420e857bd35b5d6ed310bd44f0170aba48dd91039c6036bdb41"
        );
    }

    #[test]
    fn config_requires_all_fields_and_defaults_endpoint() {
        let settings = R2Settings {
            account_id: "acc".into(),
            access_key_id: "key".into(),
            secret_access_key: "secret".into(),
            bucket: "bucket".into(),
            public_base_url: "https://cdn.example.com/".into(),
            endpoint: String::new(),
        };
        let config = R2Config::from_settings(&settings).expect("конфигурация");
        assert_eq!(config.endpoint, "https://acc.r2.cloudflarestorage.com");
        assert_eq!(config.authority, "acc.r2.cloudflarestorage.com");
        assert_eq!(config.public_base, "https://cdn.example.com");

        let mut incomplete = settings;
        incomplete.bucket = "  ".into();
        assert!(R2Config::from_settings(&incomplete).is_none());
    }

    #[test]
    fn extension_by_mime_and_name() {
        assert_eq!(extension_for("image/jpeg", "x.bin"), Some("jpg"));
        assert_eq!(extension_for("image/png; charset=binary", "x"), Some("png"));
        assert_eq!(extension_for("application/octet-stream", "photo.JPEG"), Some("jpg"));
        assert_eq!(extension_for("application/octet-stream", "photo.webp"), Some("webp"));
        assert_eq!(extension_for("text/plain", "notes.txt"), None);
        assert_eq!(extension_for("", "noext"), None);
    }
}

#![cfg(feature = "server")]

pub mod backup;
pub mod fx;
pub mod guard;
pub mod marketing;
pub mod notifier;
pub mod pdf;
pub mod r2;
pub mod ratelimit;
pub mod rest;
pub mod session;
pub mod stock;
pub mod stripe;
pub mod totp;
pub mod webhooks;

/// robots.txt за приложението (лендингът в site/ има свой).
pub async fn robots_txt() -> impl axum::response::IntoResponse {
    dotenvy::dotenv().ok();
    let base = std::env::var("PUBLIC_BASE_URL")
        .unwrap_or_else(|_| "http://127.0.0.1:8091".to_string());
    let body = format!("User-agent: *\nAllow: /\n\nSitemap: {}/sitemap.xml\n", base.trim_end_matches('/'));
    (
        [(axum::http::header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        body,
    )
}

/// sitemap.xml — корен + всички активни продукти по slug (code).
pub async fn sitemap_xml() -> impl axum::response::IntoResponse {
    dotenvy::dotenv().ok();
    let base = std::env::var("PUBLIC_BASE_URL")
        .unwrap_or_else(|_| "http://127.0.0.1:8091".to_string());
    let base = base.trim_end_matches('/').to_string();
    let mut xml = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n");
    xml.push_str(&format!("  <url><loc>{}/</loc></url>\n", base));
    if let Ok(rows) = crate::db::query("SELECT code FROM product WHERE active = true").await {
        let mut codes: Vec<&str> = rows
            .iter()
            .filter_map(|r| r.get("code").and_then(|c| c.as_str()))
            .collect();
        codes.sort_unstable();
        for code in codes {
            xml.push_str(&format!("  <url><loc>{}/products/{}</loc></url>\n", base, code));
        }
    }
    xml.push_str("</urlset>\n");
    (
        [(axum::http::header::CONTENT_TYPE, "application/xml; charset=utf-8")],
        xml,
    )
}

use dioxus::prelude::*;

mod auth;
mod cart;
mod components;
mod i18n;
mod models;
mod pages;
mod server;
mod download;
mod theme;
mod validate;

#[cfg(feature = "server")]
mod db;
#[cfg(feature = "server")]
mod db_helpers;
#[cfg(feature = "server")]
mod error;
#[cfg(feature = "server")]
mod ai;
#[cfg(feature = "server")]
mod plugins;
#[cfg(feature = "server")]
mod payments;

use pages::cart_page::CartPage;
use pages::checkout::Checkout;
use pages::admin::categories::AdminCategories;
use pages::admin::audit::AdminAudit;
use pages::admin::coupons::AdminCoupons;
use pages::admin::customers::AdminCustomers;
use pages::admin::dashboard::AdminDashboard;
use pages::admin::orders::AdminOrders;
use pages::admin::reviews::AdminReviews;
use pages::admin::rmas::AdminRmas;
use pages::admin::products::AdminProducts;
use pages::admin::nap::AdminNap;
use pages::admin::sellers::AdminSellers;
use pages::admin::settings::AdminSettings;
use pages::admin::warehouses::AdminWarehouses;
use pages::home::Home;
use pages::invoice_preview::InvoicePreview;
use pages::legal::{Privacy, Terms};
use pages::login::{Login, Register};
use pages::forgot_password::ForgotPassword;
use pages::reset_password::ResetPassword;
use pages::not_found::NotFound;
use pages::order_detail::OrderDetail;
use pages::orders::Orders;
use pages::payment::Payment;
use pages::product_detail::ProductDetail;
use pages::profile::Profile;
use pages::settings_notifications::NotificationSettings;
use pages::products::Products;
use pages::seller::SellerPortal;

#[derive(Clone, Routable, Debug, PartialEq)]
pub enum Route {
    #[layout(components::layout::AppLayout)]
    #[route("/")]
    Home {},
    #[route("/products")]
    Products {},
    #[route("/products/:id")]
    ProductDetail { id: String },
    #[route("/cart")]
    CartPage {},
    #[route("/checkout")]
    Checkout {},
    #[route("/checkout/payment/:order_id")]
    Payment { order_id: String },
    #[route("/orders")]
    Orders {},
    #[route("/orders/:id")]
    OrderDetail { id: String },
    #[route("/orders/:id/invoice")]
    InvoicePreview { id: String },
    #[route("/profile")]
    Profile {},
    #[route("/seller")]
    SellerPortal {},
    #[route("/terms")]
    Terms {},
    #[route("/privacy")]
    Privacy {},
    #[route("/settings/notifications")]
    NotificationSettings {},
    #[route("/admin")]
    AdminDashboard {},
    #[route("/admin/products")]
    AdminProducts {},
    #[route("/admin/categories")]
    AdminCategories {},
    #[route("/admin/coupons")]
    AdminCoupons {},
    #[route("/admin/customers")]
    AdminCustomers {},
    #[route("/admin/orders")]
    AdminOrders {},
    #[route("/admin/reviews")]
    AdminReviews {},
    #[route("/admin/rmas")]
    AdminRmas {},
    #[route("/admin/settings")]
    AdminSettings {},
    #[route("/admin/nap")]
    AdminNap {},
    #[route("/admin/audit")]
    AdminAudit {},
    #[route("/admin/warehouses")]
    AdminWarehouses {},
    #[route("/admin/sellers")]
    AdminSellers {},
    // Английска версия на витрината — същите страници под `/en/...`,
    // за да има отделни, индексируеми URL-и с hreflang alternates.
    #[route("/en")]
    HomeEn {},
    #[route("/en/products")]
    ProductsEn {},
    #[route("/en/products/:id")]
    ProductDetailEn { id: String },
    #[route("/en/cart")]
    CartEn {},
    #[route("/en/checkout")]
    CheckoutEn {},
    #[route("/en/checkout/payment/:order_id")]
    PaymentEn { order_id: String },
    #[route("/en/orders")]
    OrdersEn {},
    #[route("/en/orders/:id")]
    OrderDetailEn { id: String },
    #[route("/en/orders/:id/invoice")]
    InvoicePreviewEn { id: String },
    #[route("/en/profile")]
    ProfileEn {},
    #[route("/en/terms")]
    TermsEn {},
    #[route("/en/privacy")]
    PrivacyEn {},
    #[route("/en/settings/notifications")]
    NotificationSettingsEn {},
    #[end_layout]
    #[layout(LocaleLayout)]
    #[route("/login")]
    Login {},
    #[route("/register")]
    Register {},
    #[route("/en/login")]
    LoginEn {},
    #[route("/en/register")]
    RegisterEn {},
    #[route("/forgot-password")]
    ForgotPassword {},
    #[route("/reset-password")]
    ResetPassword {},
    #[route("/en/forgot-password")]
    ForgotPasswordEn {},
    #[route("/en/reset-password")]
    ResetPasswordEn {},
    #[end_layout]
    #[route("/:..segments")]
    NotFound { segments: Vec<String> },
}

// Обвивки на английските страници — същата страница, друг локал от URL.

#[component]
fn HomeEn() -> Element {
    rsx! { Home {} }
}

#[component]
fn ProductsEn() -> Element {
    rsx! { Products {} }
}

#[component]
fn ProductDetailEn(id: String) -> Element {
    rsx! { ProductDetail { id: id } }
}

#[component]
fn CartEn() -> Element {
    rsx! { CartPage {} }
}

#[component]
fn CheckoutEn() -> Element {
    rsx! { Checkout {} }
}

#[component]
fn PaymentEn(order_id: String) -> Element {
    rsx! { Payment { order_id: order_id } }
}

#[component]
fn OrdersEn() -> Element {
    rsx! { Orders {} }
}

#[component]
fn OrderDetailEn(id: String) -> Element {
    rsx! { OrderDetail { id: id } }
}

#[component]
fn InvoicePreviewEn(id: String) -> Element {
    rsx! { InvoicePreview { id: id } }
}

#[component]
fn ProfileEn() -> Element {
    rsx! { Profile {} }
}

#[component]
fn TermsEn() -> Element {
    rsx! { Terms {} }
}

#[component]
fn PrivacyEn() -> Element {
    rsx! { Privacy {} }
}

#[component]
fn NotificationSettingsEn() -> Element {
    rsx! { NotificationSettings {} }
}

#[component]
fn LoginEn() -> Element {
    rsx! { Login {} }
}

#[component]
fn RegisterEn() -> Element {
    rsx! { Register {} }
}

#[component]
fn ForgotPasswordEn() -> Element {
    rsx! { ForgotPassword {} }
}

#[component]
fn ResetPasswordEn() -> Element {
    rsx! { ResetPassword {} }
}

/// Страници без обвивка (вход/регистрация) — локала се прилага от пътя.
#[component]
fn LocaleLayout() -> Element {
    let route = use_route::<Route>();
    i18n::apply_path(&route.to_string());
    rsx! { Outlet::<Route> {} }
}

#[component]
fn App() -> Element {
    let mut initialized = use_signal(|| false);

    use_effect(move || {
        if initialized.peek().clone() {
            return;
        }

        #[cfg(feature = "web")]
        {
            theme::init_from_storage();
            cart::init_from_storage();

            // Валута на продажбата и дневен ЕЦБ курс (ROADMAP 2.8).
            spawn(async move {
                if let Ok(fx) = crate::pages::fx_api::get_shop_fx().await {
                    i18n::set_shop_fx(fx);
                }
            });

            // PWA: регистрира service worker-а (офлайн обвивка).
            if let Some(window) = web_sys::window() {
                let _ = window
                    .navigator()
                    .service_worker()
                    .register("/sw.js");
            }

            if let Some(window) = web_sys::window() {
                if let Ok(Some(storage)) = window.local_storage() {
                    if let Ok(Some(token)) = storage.get_item("doshop_token") {
                        *auth::SESSION_TOKEN.write() = Some(token.clone());
                        spawn(async move {
                            match pages::login::resume_session(token.clone()).await {
                                Ok(user) => {
                                    let is_guest = user.role == models::ROLE_GUEST;
                                    *auth::CURRENT_USER.write() = Some(user);
                                    if let Ok(ids) =
                                        pages::account_api::wishlist_product_ids(token).await
                                    {
                                        *pages::account_api::WISHLIST_IDS.write() = ids;
                                    }
                                    if !is_guest {
                                        cart::load_server_cart().await;
                                    }
                                }
                                Err(_) => {
                                    *auth::SESSION_TOKEN.write() = None;
                                    *auth::CURRENT_USER.write() = None;
                                    if let Some(w) = web_sys::window() {
                                        if let Ok(Some(s)) = w.local_storage() {
                                            let _ = s.remove_item("doshop_token");
                                        }
                                    }
                                }
                            }
                        });
                    }
                }
            }
        }
        initialized.set(true);
    });

    use_effect(move || {
        if !initialized() {
            return;
        }

        #[cfg(feature = "web")]
        {
            // .read() (не .peek()) регистрира абонамент към сигнала — иначе
            // ефектът не се повтаря при смяна на токена и той никога не се
            // записва в localStorage.
            let token = auth::SESSION_TOKEN.read();
            if let Some(window) = web_sys::window() {
                if let Ok(Some(storage)) = window.local_storage() {
                    match token.as_ref() {
                        Some(t) => { let _ = storage.set_item("doshop_token", t); }
                        None => { let _ = storage.remove_item("doshop_token"); }
                    }
                }
            }
        }
    });

    rsx! {
        document::Stylesheet { href: asset!("/assets/main.css") }
        document::Link { rel: "manifest", href: "/assets/manifest.webmanifest" }
        document::Meta { name: "theme-color", content: "#4f46e5" }
        Router::<Route> {}
    }
}

#[cfg(feature = "server")]
static SERVER_INIT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Слага `lang` на `<html>` според локала в URL-а (`/en/...` → en, иначе bg).
/// Dioxus рендира само `<div id="main">`, поэтому атрибутът се поставя тук.
#[cfg(feature = "server")]
fn patch_html_lang(html: &str, lang: &str) -> String {
    let Some(pos) = html.find("<html") else {
        return html.to_string();
    };
    let Some(rel) = html[pos..].find('>') else {
        return html.to_string();
    };
    let end = pos + rel;
    let tag = &html[pos..end];
    let new_tag = if let Some(l) = tag.find("lang=\"") {
        let start = l + 6;
        match tag[start..].find('"') {
            Some(close) => format!("{}{}{}", &tag[..start], lang, &tag[start + close..]),
            None => tag.to_string(),
        }
    } else {
        format!("{} lang=\"{}\"", tag, lang)
    };
    format!("{}{}{}", &html[..pos], new_tag, &html[end..])
}

/// Middleware: за HTML отговорите поставя `lang` на `<html>` според пътя.
#[cfg(feature = "server")]
/// Security headers за всеки отговор (CSP е нарочен permissive заради inline
/// стилове/скриптове на dioxus SSR; X-Frame-Options и останалите са строги).
#[cfg(feature = "server")]
async fn security_headers(req: axum::extract::Request, next: axum::middleware::Next) -> axum::response::Response {
    use axum::http::header::*;
    let mut res = next.run(req).await;
    let h = res.headers_mut();
    h.insert(X_FRAME_OPTIONS, axum::http::HeaderValue::from_static("DENY"));
    h.insert(X_CONTENT_TYPE_OPTIONS, axum::http::HeaderValue::from_static("nosniff"));
    h.insert(REFERRER_POLICY, axum::http::HeaderValue::from_static("strict-origin-when-cross-origin"));
    h.insert(
        axum::http::header::HeaderName::from_static("permissions-policy"),
        axum::http::HeaderValue::from_static("camera=(), microphone=(), geolocation=()"),
    );
    h.insert(
        CONTENT_SECURITY_POLICY,
        axum::http::HeaderValue::from_static(
            "default-src 'self'; img-src 'self' data: https:; style-src 'self' 'unsafe-inline'; script-src 'self' 'unsafe-inline'; connect-src 'self' https:; frame-ancestors 'none'; base-uri 'self'; form-action 'self'",
        ),
    );
    res
}

/// Rate limit за публичните REST/GraphQL маршрути — 120 заявки/мин на IP.
/// (Сървърните функции на приложението имат отделен лимит при login/checkout.)
#[cfg(feature = "server")]
async fn api_rate_limit(req: axum::extract::Request, next: axum::middleware::Next) -> axum::response::Response {
    let path = req.uri().path().to_string();
    if path.starts_with("/api/v1/") || path.starts_with("/api/v2/") {
        let ip = req
            .headers()
            .get("x-forwarded-for")
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.split(',').next())
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|| "unknown".to_string());
        if !crate::server::ratelimit::hit(
            &format!("api:{}", ip),
            120,
            std::time::Duration::from_secs(60),
        ) {
            return axum::response::Response::builder()
                .status(axum::http::StatusCode::TOO_MANY_REQUESTS)
                .header(axum::http::header::RETRY_AFTER, "60")
                .body(axum::body::Body::from("rate limit exceeded"))
                .unwrap_or_else(|_| axum::response::Response::new(axum::body::Body::from("rate limit exceeded")));
        }
    }
    next.run(req).await
}

#[cfg(feature = "server")]
async fn html_lang(req: axum::extract::Request, next: axum::middleware::Next) -> axum::response::Response {
    let lang = if req.uri().path().starts_with("/en") { "en" } else { "bg" };
    let res = next.run(req).await;
    let is_html = res
        .headers()
        .get(axum::http::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(|v| v.contains("text/html"))
        .unwrap_or(false);
    if !is_html {
        return res;
    }
    let (mut parts, body) = res.into_parts();
    let bytes = match axum::body::to_bytes(body, 8 * 1024 * 1024).await {
        Ok(b) => b,
        Err(_) => {
            parts.status = axum::http::StatusCode::INTERNAL_SERVER_ERROR;
            return axum::response::Response::from_parts(parts, axum::body::Body::empty());
        }
    };
    let patched = patch_html_lang(&String::from_utf8_lossy(&bytes), lang);
    axum::response::Response::from_parts(parts, axum::body::Body::from(patched))
}

/// Витринни страници, които се броят като посещение (за конверсията на таблото).
#[cfg(feature = "server")]
fn is_storefront_page(path: &str) -> bool {
    let p = path.strip_prefix("/en").unwrap_or(path);
    p.is_empty() || p == "/" || p == "/products" || p.starts_with("/products/")
}

/// Брои посещенията на витрината по дни (таблица `visit_day`) — за метриката
/// „Конверсия“ на таблото. Пише се асинхронно, без да бави отговора.
#[cfg(feature = "server")]
async fn count_visit(
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    let count = req.method() == axum::http::Method::GET && is_storefront_page(req.uri().path());
    let res = next.run(req).await;
    if count && res.status().is_success() {
        tokio::spawn(async {
            let _ = crate::db::query(
                "UPSERT type::record('visit_day', time::format(time::now(), '%Y-%m-%d')) \
                 SET date = time::format(time::now(), '%Y-%m-%d'), visits = (visits ?? 0) + 1",
            )
            .await;
        });
    }
    res
}

/// 301 от стария URL с record id (`/products/product:xxx`) към slug URL-а
/// (`/products/CODE`), за да не се дублира съдържание в търсачките.
#[cfg(feature = "server")]
async fn legacy_product_redirect(
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    use axum::response::IntoResponse;
    if req.method() == axum::http::Method::GET || req.method() == axum::http::Method::HEAD {
        let path = req.uri().path().to_string();
        let parsed = if let Some(rest) = path.strip_prefix("/en/products/") {
            Some(("/en", rest))
        } else {
            path.strip_prefix("/products/").map(|rest| ("", rest))
        };
        if let Some((prefix, id)) = parsed {
            if id.starts_with("product:") && !id.contains('/') {
                if let Ok(rows) = crate::db::query(&format!(
                    "SELECT code FROM ONLY type::record({})",
                    crate::db_helpers::sq(id)
                ))
                .await
                {
                    if let Some(code) = rows
                        .first()
                        .and_then(|v| v.get("code"))
                        .and_then(|x| x.as_str())
                        .filter(|c| !c.is_empty())
                    {
                        let target = format!("{}/products/{}", prefix, code);
                        return (
                            axum::http::StatusCode::MOVED_PERMANENTLY,
                            [(axum::http::header::LOCATION, target)],
                        )
                            .into_response();
                    }
                }
            }
        }
    }
    next.run(req).await
}

#[cfg(all(test, feature = "server"))]
mod tests {
    use super::{is_storefront_page, patch_html_lang};

    #[test]
    fn storefront_pages_are_counted_for_visits() {
        for p in ["/", "/products", "/products/MS-M1", "/en", "/en/products", "/en/products/MS-M1"] {
            assert!(is_storefront_page(p), "{p} трябва да се брои");
        }
        for p in ["/cart", "/checkout", "/admin", "/admin/products", "/api/v1/products", "/en/cart", "/terms"] {
            assert!(!is_storefront_page(p), "{p} не трябва да се брои");
        }
    }

    #[test]
    fn html_lang_is_added_or_replaced() {
        let default = "<!DOCTYPE html>\n<html>\n<head></head>\n</html>";
        assert!(patch_html_lang(default, "bg").contains("<html lang=\"bg\">"));
        assert!(patch_html_lang(default, "en").contains("<html lang=\"en\">"));
        let existing = "<html lang=\"bg\"><body></body></html>";
        assert!(patch_html_lang(existing, "en").contains("<html lang=\"en\">"));
        assert!(!patch_html_lang(existing, "en").contains("lang=\"bg\""));
    }
}

/// PWA файлове (manifest, service worker, икони) — вградени в бинарника,
/// за да не разчитаме на asset pipeline-а за тях.
#[cfg(feature = "server")]
async fn pwa_file(file: &str) -> axum::response::Response {    use axum::response::IntoResponse;
    let (ct, body): (&'static str, axum::body::Body) = match file {
        "sw.js" => (
            "application/javascript; charset=utf-8",
            axum::body::Body::from(include_str!("../assets/sw.js")),
        ),
        "manifest.webmanifest" => (
            "application/manifest+json; charset=utf-8",
            axum::body::Body::from(include_str!("../assets/manifest.webmanifest")),
        ),
        "icon-192.png" => (
            "image/png",
            axum::body::Body::from(include_bytes!("../assets/icon-192.png").to_vec()),
        ),
        "icon-512.png" => (
            "image/png",
            axum::body::Body::from(include_bytes!("../assets/icon-512.png").to_vec()),
        ),
        _ => return axum::http::StatusCode::NOT_FOUND.into_response(),
    };
    ([(axum::http::header::CONTENT_TYPE, ct)], body).into_response()
}

/// Иницциализация на базата и фоновите задачи — веднъж за живот на
/// процеса (хот-релоадът на dx извиква сервирането повторно).
#[cfg(feature = "server")]
async fn ensure_server_init() {
    use std::sync::atomic::Ordering;

    if SERVER_INIT.swap(true, Ordering::SeqCst) {
        return;
    }

    if let Err(e) = db::init().await {
        eprintln!("CRITICAL: Database initialization failed: {}", e);
        std::process::exit(1);
    }

    // VAPID ключове за web push — създават се веднъж при първия старт.
    let _ = crate::server::push::vapid_public_key().await;

    // Фонова почистваща задача: на всеки 60 s освобождава изтекли
    // резервации и отменя поръчки, които все още чакат плащане.
    tokio::spawn(async {
        let mut tick = tokio::time::interval(std::time::Duration::from_secs(60));
        loop {
            tick.tick().await;
            match pages::order_api::sweep_expired_reservations(100).await {
                Ok(n) if n > 0 => {
                    tracing::info!("reservation sweeper cancelled {} expired order(s)", n)
                }
                Ok(_) => {}
                Err(e) => tracing::warn!("sweeper error: {}", e),
            }
        }
    });

    // Фонов worker за известия: изпраща чакащите писма от опашката.
    tokio::spawn(async {
        let mut tick = tokio::time::interval(std::time::Duration::from_secs(30));
        loop {
            tick.tick().await;
            match server::notifier::process_pending_notifications(50).await {
                Ok(n) if n > 0 => tracing::info!("notifier sent {} message(s)", n),
                Ok(_) => {}
                Err(e) => tracing::warn!("notifier error: {}", e),
            }
        }
    });

    // Фонов worker за изходящи webhooks: доставя опашката с HMAC подпис.
    tokio::spawn(async {
        let mut tick = tokio::time::interval(std::time::Duration::from_secs(30));
        loop {
            tick.tick().await;
            match server::webhooks::process_pending_deliveries(10).await {
                Ok(n) if n > 0 => tracing::info!("webhooks delivered {} message(s)", n),
                Ok(_) => {}
                Err(e) => tracing::warn!("webhook worker error: {}", e),
            }
        }
    });

    // Email маркетинг (ROADMAP 2.3): напомняне за изоставени колички.
    tokio::spawn(async {
        let mut tick = tokio::time::interval(std::time::Duration::from_secs(600));
        loop {
            tick.tick().await;
            match server::marketing::check_abandoned_carts().await {
                Ok(n) if n > 0 => tracing::info!("marketing: queued {} cart reminder(s)", n),
                Ok(_) => {}
                Err(e) => tracing::warn!("marketing cart reminder error: {}", e),
            }
        }
    });

    // Рождени дни — проверка на всеки час (дедупликация чрез опашката).
    tokio::spawn(async {
        let mut tick = tokio::time::interval(std::time::Duration::from_secs(3600));
        loop {
            tick.tick().await;
            match server::marketing::check_birthdays().await {
                Ok(n) if n > 0 => tracing::info!("marketing: queued {} birthday greeting(s)", n),
                Ok(_) => {}
                Err(e) => tracing::warn!("marketing birthday error: {}", e),
            }
        }
    });

    // Валутни курсове — дневен импорт от ЕЦБ, ако свеж.
    tokio::spawn(async {
        let mut tick = tokio::time::interval(std::time::Duration::from_secs(3600));
        loop {
            tick.tick().await;
            match server::fx::ensure_daily_rates().await {
                Ok(()) => {}
                Err(e) => tracing::warn!("fx: daily rates error: {}", e),
            }
        }
    });
}

fn main() {
    #[cfg(feature = "server")]
    {
        tracing_subscriber::fmt()
            .with_env_filter(
                tracing_subscriber::EnvFilter::from_default_env()
                    .add_directive(tracing::Level::INFO.into()),
            )
            .init();

        // Собственият axum рутер — добавя `/webhook/stripe` към
        // диоксусовата апликация (server functions, SSR, статични активи).
        use dioxus::prelude::DioxusRouterExt;

        dioxus::prelude::serve(|| async {
            ensure_server_init().await;
            let router = axum::Router::new()
                .route(
                    "/webhook/stripe",
                    axum::routing::post(crate::server::stripe::webhook),
                )
                .route(
                    "/webhook/paysera",
                    axum::routing::get(crate::payments::paysera::webhook_get)
                        .post(crate::payments::paysera::webhook_post),
                )
                .route("/robots.txt", axum::routing::get(crate::server::robots_txt))
                .route("/sitemap.xml", axum::routing::get(crate::server::sitemap_xml))
                // PWA — вградени в бинарника файлове (sw.js в корена за scope '/').
                .route("/sw.js", axum::routing::get(|| pwa_file("sw.js")))
                .route(
                    "/assets/manifest.webmanifest",
                    axum::routing::get(|| pwa_file("manifest.webmanifest")),
                )
                .route(
                    "/assets/icon-192.png",
                    axum::routing::get(|| pwa_file("icon-192.png")),
                )
                .route(
                    "/assets/icon-512.png",
                    axum::routing::get(|| pwa_file("icon-512.png")),
                )
                // Публичен REST API с API ключове (ROADMAP 2.2) — за ERP/склад.
                .route("/api/v1/products", axum::routing::get(crate::server::rest::products))
                .route("/api/v1/orders", axum::routing::get(crate::server::rest::orders))
                .route(
                    "/api/v1/orders/{id}",
                    axum::routing::get(crate::server::rest::order_detail),
                )
                // Headless API v2 — GraphQL (ROADMAP Фаза 3).
                .route(
                    "/api/v2/graphql",
                    axum::routing::get(crate::server::graphql_api::playground)
                        .post(crate::server::graphql_api::graphql),
                )
                .serve_dioxus_application(dioxus::prelude::ServeConfig::new(), App)
                // Снимките пътуват base64 в JSON — вдигаме лимита над 5 MB файл.
                .layer(axum::extract::DefaultBodyLimit::max(12 * 1024 * 1024))
                // 301 от старите record-id URL-и на продуктите към slug URL.
                .layer(axum::middleware::from_fn(legacy_product_redirect))
                // Брояч на посещенията на витрината (конверсия на таблото).
                .layer(axum::middleware::from_fn(count_visit))
                // Rate limit за публичните API маршрути (/api/v1, /api/v2).
                .layer(axum::middleware::from_fn(api_rate_limit))
                // Security headers (CSP, X-Frame-Options и др.).
                .layer(axum::middleware::from_fn(security_headers))
                // `<html lang>` според локала в URL-а.
                .layer(axum::middleware::from_fn(html_lang));
            Ok::<_, anyhow::Error>(router)
        });
    }

    #[cfg(not(feature = "server"))]
    dioxus::launch(App);
}

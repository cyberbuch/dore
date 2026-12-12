use dioxus::prelude::*;

mod auth;
mod cart;
mod components;
mod i18n;
mod models;
mod pages;
mod server;
mod theme;

#[cfg(feature = "server")]
mod db;
#[cfg(feature = "server")]
mod db_helpers;
#[cfg(feature = "server")]
mod error;

use pages::cart_page::CartPage;
use pages::checkout::Checkout;
use pages::home::Home;
use pages::login::{Login, Register};
use pages::not_found::NotFound;
use pages::order_detail::OrderDetail;
use pages::product_detail::ProductDetail;
use pages::products::Products;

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
    #[route("/orders/:id")]
    OrderDetail { id: String },
    #[end_layout]
    #[route("/login")]
    Login {},
    #[route("/register")]
    Register {},
    #[route("/:..segments")]
    NotFound { segments: Vec<String> },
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
            i18n::init_from_storage();
            cart::init_from_storage();

            if let Some(window) = web_sys::window() {
                if let Ok(Some(storage)) = window.local_storage() {
                    if let Ok(Some(token)) = storage.get_item("doshop_token") {
                        *auth::SESSION_TOKEN.write() = Some(token.clone());
                        spawn(async move {
                            match pages::login::resume_session(token).await {
                                Ok(user) => {
                                    *auth::CURRENT_USER.write() = Some(user);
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
        Router::<Route> {}
    }
}

fn main() {
    // Runtime-то трябва да живее през цялото време на процеса — иначе
    // фоновите задачи (sweeper) биват отменяни при drop.
    #[cfg(feature = "server")]
    let _runtime = tokio::runtime::Runtime::new().expect("Failed to create tokio runtime");

    #[cfg(feature = "server")]
    {
        tracing_subscriber::fmt()
            .with_env_filter(
                tracing_subscriber::EnvFilter::from_default_env()
                    .add_directive(tracing::Level::INFO.into()),
            )
            .init();

        if let Err(e) = _runtime.block_on(db::init()) {
            eprintln!("CRITICAL: Database initialization failed: {}", e);
            std::process::exit(1);
        }

        // Фонова почистваща задача: на всеки 60 s освобождава изтекли
        // резервации и отменя поръчки, които все още чакат плащане.
        _runtime.spawn(async {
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
    }

    dioxus::launch(App);
}

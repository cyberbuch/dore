use dioxus::prelude::*;

mod auth;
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

use pages::home::Home;
use pages::login::{Login, Register};
use pages::not_found::NotFound;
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
    #[cfg(feature = "server")]
    {
        tracing_subscriber::fmt()
            .with_env_filter(
                tracing_subscriber::EnvFilter::from_default_env()
                    .add_directive(tracing::Level::INFO.into()),
            )
            .init();

        let runtime = tokio::runtime::Runtime::new().expect("Failed to create tokio runtime");
        if let Err(e) = runtime.block_on(db::init()) {
            eprintln!("CRITICAL: Database initialization failed: {}", e);
            std::process::exit(1);
        }
    }

    dioxus::launch(App);
}

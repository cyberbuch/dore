use crate::auth::{CURRENT_USER, SESSION_TOKEN};
use crate::components::switchers::{LanguageSwitcher, ThemeToggle};
use crate::i18n;
use crate::theme;
use crate::Route;
use dioxus::prelude::*;

#[component]
pub fn Header() -> Element {
    i18n::subscribe();
    theme::subscribe();
    crate::auth::subscribe_user();
    let user = CURRENT_USER.peek().clone();

    rsx! {
        header { class: "site-header",
            div { class: "bar",
                Link { to: "/", class: "brand",
                    span { class: "brand-mark", "D" }
                    "DoShop"
                }
                nav { class: "nav-links",
                    NavItem { to: "/", label: i18n::t("nav.home") }
                    NavItem { to: "/products", label: i18n::t("nav.catalog") }
                    if user.as_ref().map(|u| u.role == crate::models::ROLE_ADMIN).unwrap_or(false) {
                        NavItem { to: "/admin/products", label: i18n::t("admin.nav.title") }
                    }
                }
                div { class: "header-actions",
                    LanguageSwitcher {}
                    ThemeToggle {}
                    if user.is_some() {
                        {
                            let count = crate::cart::item_count();
                            rsx! {
                                Link { to: "/cart", class: "icon-btn cart-link", title: i18n::t("nav.cart"),
                                    svg { width: "18", height: "18", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                                        circle { cx: "9", cy: "21", r: "1" }
                                        circle { cx: "20", cy: "21", r: "1" }
                                        path { d: "M1 1h4l2.68 13.39a2 2 0 0 0 2 1.61h9.72a2 2 0 0 0 2-1.61L23 6H6" }
                                    }
                                    if count > 0 {
                                        span { class: "cart-badge", "{count}" }
                                    }
                                }
                            }
                        }
                    }
                    match user.as_ref() {
                        Some(u) => rsx! {
                            Link { to: "/profile", class: "header-user",
                                span { class: "avatar", "{initial(&u.email)}" }
                                span { "{display_name(u.name.as_deref(), &u.email)}" }
                            }
                            button {
                                class: "btn btn-ghost btn-sm",
                                onclick: move |_| {
                                    let token = crate::auth::sess_token();
                                    spawn(async move { let _ = crate::pages::login::logout_user(token).await; });
                                    *CURRENT_USER.write() = None;
                                    *SESSION_TOKEN.write() = None;
                                },
                                {i18n::t("nav.logout")}
                            }
                        },
                        None => rsx! {
                            Link { to: "/login", class: "btn btn-secondary btn-sm", {i18n::t("nav.login")} }
                            Link { to: "/register", class: "btn btn-primary btn-sm", {i18n::t("nav.register")} }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn NavItem(to: &'static str, label: String) -> Element {
    let route = use_route::<Route>();
    let active = route.to_string() == to || (to == "/" && route.to_string().is_empty());
    rsx! {
        Link {
            to,
            class: if active { "active" } else { "" },
            "{label}"
        }
    }
}

#[component]
pub fn Footer() -> Element {
    i18n::subscribe();
    rsx! {
        footer { class: "site-footer",
            div { class: "cols container",
                span { {i18n::t("footer.tagline")} }
                div { class: "panel", style: "padding: 10px 14px;",
                    span { class: "muted small", {i18n::t("footer.navigation")} ": " }
                    Link { to: "/", class: "small", {i18n::t("nav.home")} }
                    " · "
                    Link { to: "/terms", class: "small", {i18n::t("footer.terms")} }
                    " · "
                    Link { to: "/privacy", class: "small", {i18n::t("footer.privacy")} }
                }
            }
        }
    }
}

#[component]
pub fn AppLayout() -> Element {
    crate::auth::subscribe_user();
    let must_change = CURRENT_USER
        .peek()
        .as_ref()
        .map(|u| u.must_change_password)
        .unwrap_or(false);
    rsx! {
        Header {}
        main { class: "container",
            if must_change {
                // Задължителна смяна на паролата (напр. seed-нат админ с
                // произволна парола) — показваме само формата, без навигация.
                crate::pages::profile::MustChangePassword {}
            } else {
                Outlet::<Route> {}
            }
        }
        Footer {}
        crate::components::consent::ConsentBanner {}
    }
}

fn initial(email: &str) -> String {
    email.chars().next().unwrap_or('?').to_uppercase().collect()
}

fn display_name(name: Option<&str>, email: &str) -> String {
    match name {
        Some(n) if !n.trim().is_empty() => n.to_string(),
        _ => email
            .split('@')
            .next()
            .unwrap_or(email)
            .to_string(),
    }
}

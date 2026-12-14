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
    let is_admin = use_route::<Route>().to_string().starts_with("/admin");

    rsx! {
        header { class: "site-header",
            div { class: "bar",
                Link { to: i18n::url("/"), class: "brand",
                    span { class: "brand-mark", "D" }
                    "DoShop"
                }
                nav { class: "nav-links",
                    NavItem { to: i18n::url("/"), label: i18n::t("nav.home") }
                    NavItem { to: i18n::url("/products"), label: i18n::t("nav.catalog") }
                    if user.as_ref().map(|u| u.role == crate::models::ROLE_ADMIN).unwrap_or(false) {
                        NavItem { to: "/admin/products", label: i18n::t("admin.nav.title") }
                    }
                }
                div { class: "header-actions",
                    // В админката няма английска версия — без превключвател.
                    if !is_admin {
                        LanguageSwitcher {}
                    }
                    ThemeToggle {}
                    if user.is_some() {
                        crate::components::push_bell::PushBell {}
                    }
                    {
                        // Кошницата се вижда и от анонимни посетители (гост
                        // количката е локална) — иначе добавеното „изчезва“.
                        let count = crate::cart::item_count();
                        rsx! {
                            Link { to: i18n::url("/cart"), class: "icon-btn cart-link", title: i18n::t("nav.cart"),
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
                    match user.as_ref() {
                        Some(u) => rsx! {
                            Link { to: i18n::url("/profile"), class: "header-user",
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
                                    // Локалното копие на количката не бива да остава
                                    // за следващия акаунт в браузъра (сървърната е в базата).
                                    crate::cart::clear_cart();
                                },
                                {i18n::t("nav.logout")}
                            }
                        },
                        None => rsx! {
                            Link { to: i18n::url("/login"), class: "btn btn-secondary btn-sm", {i18n::t("nav.login")} }
                            Link { to: i18n::url("/register"), class: "btn btn-primary btn-sm", {i18n::t("nav.register")} }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn NavItem(to: String, label: String) -> Element {
    let route = use_route::<Route>();
    let current = route.to_string();
    // Началната страница се показва като "" в някои рендерита.
    let active = current == to || (current.is_empty() && to == i18n::url("/"));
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
                    Link { to: i18n::url("/"), class: "small", {i18n::t("nav.home")} }
                    " · "
                    Link { to: i18n::url("/terms"), class: "small", {i18n::t("footer.terms")} }
                    " · "
                    Link { to: i18n::url("/privacy"), class: "small", {i18n::t("footer.privacy")} }
                }
            }
        }
    }
}

#[component]
pub fn AppLayout() -> Element {
    crate::auth::subscribe_user();
    // Локалът идва от URL-а (`/en/...`) — преди хедъра и страницата.
    let route = use_route::<Route>();
    let path = route.to_string();
    i18n::apply_path(&path);
    let is_admin = path.starts_with("/admin");
    let (bg_path, en_path) = match path.strip_prefix("/en") {
        Some(rest) => (
            if rest.is_empty() { "/".to_string() } else { rest.to_string() },
            path.clone(),
        ),
        None => {
            let en = if path == "/" { "/en".to_string() } else { format!("/en{}", path) };
            (path.clone(), en)
        }
    };
    let base = i18n::site_base();
    let canonical = format!(
        "{}{}",
        base,
        if i18n::locale() == crate::i18n::Locale::En {
            &en_path
        } else {
            &bg_path
        }
    );
    let must_change = CURRENT_USER
        .peek()
        .as_ref()
        .map(|u| u.must_change_password)
        .unwrap_or(false);
    rsx! {
        if !is_admin {
            document::Link { rel: "canonical", href: canonical }
            document::Link { rel: "alternate", hreflang: "bg", href: format!("{}{}", base, bg_path) }
            document::Link { rel: "alternate", hreflang: "en", href: format!("{}{}", base, en_path) }
        }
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
        crate::components::push_toasts::PushToasts {}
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

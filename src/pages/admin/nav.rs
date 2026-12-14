use crate::i18n;
use crate::Route;
use dioxus::prelude::*;

#[component]
pub fn AdminNav() -> Element {
    i18n::subscribe();
    let route = use_route::<Route>();
    let current = route.to_string();
    let role = crate::auth::CURRENT_USER
        .peek()
        .as_ref()
        .map(|u| u.role.clone())
        .unwrap_or_default();
    let perm = |p: &str| crate::models::has_perm(&role, p);

    rsx! {
        nav { class: "admin-nav",
            if perm("dashboard") {
                AdminLink { to: "/admin", label: i18n::t("admin.nav.dashboard"), current: current.clone() }
            }
            if perm("catalog") {
                AdminLink { to: "/admin/products", label: i18n::t("admin.nav.products"), current: current.clone() }
                AdminLink { to: "/admin/categories", label: i18n::t("admin.nav.categories"), current: current.clone() }
                AdminLink { to: "/admin/coupons", label: i18n::t("admin.nav.coupons"), current: current.clone() }
            }
            if perm("orders") {
                AdminLink { to: "/admin/orders", label: i18n::t("admin.nav.orders"), current: current.clone() }
                AdminLink { to: "/admin/rmas", label: i18n::t("admin.nav.rmas"), current: current.clone() }
                AdminLink { to: "/admin/warehouses", label: i18n::t("admin.nav.warehouses"), current: current.clone() }
            }
            if perm("customers") {
                AdminLink { to: "/admin/customers", label: i18n::t("admin.nav.customers"), current: current.clone() }
            }
            if perm("content") {
                AdminLink { to: "/admin/reviews", label: i18n::t("admin.nav.reviews"), current: current.clone() }
            }
            if perm("settings") {
                AdminLink { to: "/admin/settings", label: i18n::t("admin.nav.settings"), current: current.clone() }
                AdminLink { to: "/admin/nap", label: i18n::t("admin.nav.nap"), current: current.clone() }
            }
            if role == crate::models::ROLE_ADMIN {
                AdminLink { to: "/admin/sellers", label: i18n::t("admin.nav.sellers"), current: current.clone() }
                AdminLink { to: "/admin/audit", label: i18n::t("admin.nav.audit"), current: current.clone() }
            }
        }
    }
}

#[component]
fn AdminLink(to: &'static str, label: String, current: String) -> Element {
    let active = if to == "/admin" {
        current == to
    } else {
        current.starts_with(to)
    };
    rsx! {
        Link {
            to,
            class: if active { "active" } else { "" },
            "{label}"
        }
    }
}

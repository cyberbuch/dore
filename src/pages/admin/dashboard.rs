use crate::components::common::{Alert, LoadingSpinner};
use crate::i18n::{self, tr};
use crate::models::ROLE_ADMIN;
use crate::pages::admin::nav::AdminNav;
use crate::pages::admin_api::{admin_dashboard, DashboardStats};
use dioxus::prelude::*;

#[component]
pub fn AdminDashboard() -> Element {
    i18n::subscribe();
    crate::auth::subscribe_user();

    let user = crate::auth::CURRENT_USER.peek().clone();
    if user.as_ref().map(|u| u.role.as_str()) != Some(crate::models::ROLE_ADMIN) {
        return rsx! { div { class: "empty-state", h2 { {i18n::t("err.forbidden")} } } };
    }

    let mut tick = use_signal(|| 0i32);
    let stats = use_server_future(move || {
        let token = crate::auth::sess_token();
        let _ = tick();
        async move { admin_dashboard(token).await }
    })?;

    rsx! {
        AdminNav {}
        div { class: "page-head", h1 { {i18n::t("admin.dashboard.title")} } }

        match &*stats.read() {
            None => rsx! { LoadingSpinner {} },
            Some(Err(e)) => rsx! {
                Alert { message: tr(&e.to_string()), alert_type: Some("danger".to_string()) }
            },
            Some(Ok(s)) => {
                let view: DashboardStats = s.clone();
                rsx! {
                    div { class: "stats-grid",
                        StatCard { label: i18n::t("admin.dashboard.orders_total"), value: view.orders_total.to_string() }
                        StatCard { label: i18n::t("admin.dashboard.orders_today"), value: view.orders_today.to_string() }
                        StatCard { label: i18n::t("admin.dashboard.orders_pending"), value: view.orders_pending.to_string() }
                        StatCard { label: i18n::t("admin.dashboard.revenue"), value: i18n::money(crate::models::from_cents(view.revenue_cents)) }
                        StatCard { label: i18n::t("admin.dashboard.products"), value: view.products_count.to_string() }
                        StatCard {
                            label: i18n::t("admin.dashboard.low_stock"),
                            value: view.low_stock.len().to_string()
                        }
                    }

                    div { class: "dash-columns",
                        div { class: "card",
                            h2 { class: "card-title", {i18n::t("admin.dashboard.recent_orders")} }
                            if view.recent_orders.is_empty() {
                                p { class: "muted", {i18n::t("admin.dashboard.no_orders")} }
                            } else {
                                div { class: "table-wrap",
                                    table { class: "table",
                                        thead { tr {
                                            th { {i18n::t("orders.code")} }
                                            th { {i18n::t("orders.status")} }
                                            th { {i18n::t("orders.total")} }
                                            th { "" }
                                        } }
                                        tbody {
                                            for o in view.recent_orders.iter() {
                                                tr {
                                                    td { "{o.code}" }
                                                    td {
                                                        span { class: "badge badge-info", {i18n::t(o.status_key())} }
                                                    }
                                                    td { "{i18n::money(crate::models::from_cents(o.final_cents))}" }
                                                    td {
                                                        Link { to: "/orders/{o.id}", class: "btn btn-ghost btn-sm", {i18n::t("common.view")} }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        div { class: "card",
                            h2 { class: "card-title", {i18n::t("admin.dashboard.low_stock")} }
                            if view.low_stock.is_empty() {
                                p { class: "muted", {i18n::t("admin.dashboard.no_low_stock")} }
                            } else {
                                div { class: "table-wrap",
                                    table { class: "table",
                                        thead { tr {
                                            th { {i18n::t("admin.products.name")} }
                                            th { {i18n::t("admin.products.stock")} }
                                            th { "" }
                                        } }
                                        tbody {
                                            for p in view.low_stock.iter() {
                                                tr {
                                                    td { "{p.name}" }
                                                    td {
                                                        span { class: "badge badge-warning",
                                                            "{p.stock_quantity - p.reserved_quantity}"
                                                        }
                                                    }
                                                    td {
                                                        Link { to: "/admin/products", class: "btn btn-ghost btn-sm", {i18n::t("common.edit")} }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn StatCard(label: String, value: String) -> Element {
    rsx! {
        div { class: "stat-card",
            span { class: "stat-value", "{value}" }
            span { class: "stat-label", "{label}" }
        }
    }
}

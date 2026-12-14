use crate::components::common::{Alert, LoadingSpinner};
use crate::i18n::{self, tr};
use crate::models::ROLE_ADMIN;
use crate::pages::admin::nav::AdminNav;
use crate::pages::admin_api::{admin_dashboard, dashboard_charts, ChartData, DashboardStats};
use dioxus::prelude::*;

#[component]
pub fn AdminDashboard() -> Element {
    i18n::subscribe();
    crate::auth::subscribe_user();

    let user = crate::auth::CURRENT_USER.peek().clone();
    if !user.as_ref().map(|u| crate::models::has_perm(&u.role, "dashboard")).unwrap_or(false) {
        return rsx! { div { class: "empty-state", h2 { {i18n::t("err.forbidden")} } } };
    }

    let mut tick = use_signal(|| 0i32);
    let stats = use_server_future(move || {
        let token = crate::auth::sess_token();
        let _ = tick();
        async move { admin_dashboard(token).await }
    })?;

    let charts = use_server_future(move || {
        let token = crate::auth::sess_token();
        let _ = tick();
        async move { dashboard_charts(token, 30).await }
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
                        StatCard {
                            label: format!(
                                "{} ({}/{})",
                                i18n::t("admin.dashboard.conversion"),
                                view.orders_30d,
                                view.visits_30d
                            ),
                            value: format!("{:.1}%", view.conversion_percent)
                        }
                    }

                    div { class: "card",
                        h2 { class: "card-title", {i18n::t("admin.dashboard.charts_title")} }
                        match &*charts.read() {
                            None => rsx! { LoadingSpinner {} },
                            Some(Err(e)) => rsx! {
                                Alert { message: tr(&e.to_string()), alert_type: Some("danger".to_string()) }
                            },
                            Some(Ok(data)) => {
                                let chart: ChartData = data.clone();
                                rsx! {
                                    if chart.days.is_empty() {
                                        p { class: "muted", {i18n::t("admin.dashboard.no_orders")} }
                                    } else {
                                        h3 { class: "chart-caption", {i18n::t("admin.dashboard.chart_orders")} }
                                        BarChart {
                                            values: chart.days.iter().map(|d| d.orders).collect(),
                                            labels: chart.days.iter().map(|d| d.date.clone()).collect(),
                                        }
                                        h3 { class: "chart-caption", {i18n::t("admin.dashboard.chart_revenue")} }
                                        BarChart {
                                            values: chart.days.iter().map(|d| d.revenue_cents).collect(),
                                            labels: chart.days.iter().map(|d| d.date.clone()).collect(),
                                        }
                                        h3 { class: "chart-caption", {i18n::t("admin.dashboard.top_products")} }
                                        if chart.top_products.is_empty() {
                                            p { class: "muted", {i18n::t("admin.dashboard.no_orders")} }
                                        } else {
                                            div { class: "table-wrap",
                                                table { class: "table",
                                                    thead { tr {
                                                        th { {i18n::t("admin.dashboard.top_product")} }
                                                        th { {i18n::t("admin.dashboard.top_qty")} }
                                                        th { {i18n::t("admin.dashboard.top_revenue")} }
                                                    } }
                                                    tbody {
                                                        for p in chart.top_products.iter() {
                                                            tr {
                                                                td { "{p.name}" }
                                                                td { "{p.quantity}" }
                                                                td { {i18n::money(crate::models::from_cents(p.revenue_cents))} }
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

/// Проста SVG диаграма — ленти по дни (без външна chart библиотека).
#[component]
fn BarChart(values: Vec<i64>, labels: Vec<String>) -> Element {
    let max = values.iter().copied().max().unwrap_or(0).max(1);
    let count = values.len().max(1);
    let bar_w = 600.0 / count as f64;

    rsx! {
        div { class: "chart-wrap",
            svg {
                view_box: "0 0 600 160",
                width: "100%",
                height: "160",
                for (idx, value) in values.iter().enumerate() {
                    {
                        let h = (*value as f64 / max as f64) * 140.0;
                        let x = idx as f64 * bar_w;
                        let y = 150.0 - h;
                        rsx! {
                            rect {
                                x: format!("{:.1}", x + 1.0),
                                y: format!("{:.1}", y),
                                width: format!("{:.1}", (bar_w - 2.0).max(1.0)),
                                height: format!("{:.1}", h.max(if *value > 0 { 2.0 } else { 0.0 })),
                                fill: "var(--primary)",
                                rx: "2",
                            }
                        }
                    }
                }
            }
            div { class: "chart-labels",
                for (idx, label) in labels.iter().enumerate() {
                    if idx % 5 == 0 {
                        span { class: "muted small", "{label}" }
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

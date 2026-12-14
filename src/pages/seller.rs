use crate::components::common::{Alert, LoadingSpinner};
use crate::i18n;
use crate::pages::seller_api::seller_portal;
use dioxus::prelude::*;

/// Портален изглед за продавач (marketplace, ROADMAP Фаза 3): собствен
/// оборот, комисиона на платформата, изплащания и наличности.
#[component]
pub fn SellerPortal() -> Element {
    i18n::subscribe();
    crate::auth::subscribe_user();
    let locale = i18n::locale();

    let portal = use_resource(move || {
        let token = crate::auth::sess_token();
        // .read() — абонамент към възстановяването на сесията.
        let user = crate::auth::CURRENT_USER.read().clone();
        async move {
            if user.is_none() {
                return Err("err.not_authenticated".to_string());
            }
            seller_portal(token).await.map_err(|e| e.to_string())
        }
    });

    let money = move |cents: i64| {
        crate::models::format_money(crate::models::from_cents(cents), locale)
    };

    rsx! {
        div { class: "page-head",
            h1 { {i18n::t("seller.title")} }
        }
        match portal.read().as_ref() {
            None => rsx! { LoadingSpinner {} },
            Some(Err(e)) => {
                let msg = i18n::tr(e);
                let logged_in = crate::auth::CURRENT_USER.peek().is_some();
                rsx! {
                    div { class: "card",
                        Alert { message: msg, alert_type: Some("warning".to_string()) }
                        if !logged_in {
                            Link { to: i18n::url("/login"), class: "btn btn-primary", {i18n::t("seller.login")} }
                        }
                    }
                }
            }
            Some(Ok(p)) => {
                let stats = &p.stats;
                let commission_text = format!("{:.1}", stats.seller.commission_percent);
                rsx! {
                    div { class: "card", style: "margin-bottom: 16px;",
                        h2 { style: "margin-top: 0;", "{p.seller.name}" }
                        p { class: "muted small",
                            {i18n::t("seller.commission")} ": {commission_text}%"
                            " · "
                            {i18n::t("seller.slug")} ": "
                            code { "{p.seller.slug}" }
                        }
                    }

                    div { class: "stats-grid",
                        div { class: "stat-card",
                            div { class: "stat-value", {money(stats.gross_cents)} }
                            div { class: "stat-label", {i18n::t("seller.gross")} }
                        }
                        div { class: "stat-card",
                            div { class: "stat-value", {money(stats.commission_cents)} }
                            div { class: "stat-label", {i18n::t("seller.commission_amount")} }
                        }
                        div { class: "stat-card",
                            div { class: "stat-value", {money(stats.net_cents)} }
                            div { class: "stat-label", {i18n::t("seller.net")} }
                        }
                        div { class: "stat-card",
                            div { class: "stat-value", {money(stats.pending_net_cents)} }
                            div { class: "stat-label", {i18n::t("seller.pending")} }
                        }
                        div { class: "stat-card",
                            div { class: "stat-value", {money(stats.paid_net_cents)} }
                            div { class: "stat-label", {i18n::t("seller.paid")} }
                        }
                    }

                    h2 { class: "section-title", {i18n::t("seller.sales_title")} }
                    if p.sales.is_empty() {
                        div { class: "empty-state",
                            p { {i18n::t("seller.no_sales")} }
                        }
                    } else {
                        div { class: "table-wrap card",
                            table {
                                thead { tr {
                                    th { {i18n::t("seller.col_order")} }
                                    th { {i18n::t("seller.col_date")} }
                                    th { {i18n::t("seller.col_product")} }
                                    th { {i18n::t("seller.col_qty")} }
                                    th { {i18n::t("seller.col_unit")} }
                                    th { {i18n::t("seller.col_gross")} }
                                    th { {i18n::t("seller.col_net")} }
                                    th { {i18n::t("seller.col_payout")} }
                                }}
                                tbody {
                                    for s in p.sales.iter() {
                                        tr {
                                            td { "{s.order_code}" }
                                            td { class: "muted small", "{s.created_at.get(..10).unwrap_or(&s.created_at)}" }
                                            td { "{s.product_name}" }
                                            td { "{s.quantity}" }
                                            td { {money(s.unit_price_cents)} }
                                            td { {money(s.gross_cents)} }
                                            td { {money(s.net_cents)} }
                                            td {
                                                span {
                                                    class: if s.payout_status == crate::models::PAYOUT_PAID { "badge badge-success" } else { "badge badge-warning" },
                                                    if s.payout_status == crate::models::PAYOUT_PAID {
                                                        {i18n::t("seller.payout_paid")}
                                                    } else {
                                                        {i18n::t("seller.payout_pending")}
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    h2 { class: "section-title", {i18n::t("seller.products_title")} }
                    if p.products.is_empty() {
                        div { class: "empty-state",
                            p { {i18n::t("seller.no_products")} }
                        }
                    } else {
                        div { class: "table-wrap card",
                            table {
                                thead { tr {
                                    th { {i18n::t("seller.col_code")} }
                                    th { {i18n::t("seller.col_name")} }
                                    th { {i18n::t("seller.col_price")} }
                                    th { {i18n::t("seller.col_stock")} }
                                    th { {i18n::t("seller.col_active")} }
                                }}
                                tbody {
                                    for prod in p.products.iter() {
                                        tr {
                                            td { "{prod.code}" }
                                            td { "{prod.name}" }
                                            td { {money(prod.price_cents)} }
                                            td { "{prod.stock_quantity}" }
                                            td {
                                                span {
                                                    class: if prod.active { "badge badge-success" } else { "badge badge-danger" },
                                                    if prod.active { {i18n::t("common.yes")} } else { {i18n::t("common.no")} }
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

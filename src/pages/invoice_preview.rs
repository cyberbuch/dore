use crate::components::common::{Alert, LoadingSpinner};
use crate::i18n::{self, tr};
use crate::pages::invoice_api::get_invoice;
use dioxus::prelude::*;

/// Данни за валутния блок на фактурата: (валута, курс, дата, сума в евро).
fn fx_block(inv: &crate::models::Invoice) -> Option<(String, String, String, String)> {
    let ccy = inv.currency_code.as_deref().unwrap_or("EUR");
    if ccy == "EUR" {
        return None;
    }
    let ecb = inv.fx_rate_ecb.or(inv.fx_rate).unwrap_or(1.0);
    let date = inv.fx_date.clone().unwrap_or_default();
    let eur = crate::models::format_money(
        crate::models::from_cents(inv.total_gross_cents),
        crate::i18n::locale(),
    );
    let rate_str = format!("{:.4}", ecb);
    Some((ccy.to_string(), rate_str, date, eur))
}

#[component]
pub fn InvoicePreview(id: String) -> Element {
    i18n::subscribe();
    crate::auth::subscribe_user();

    let mut route_id = use_signal(|| id.clone());
    let effect_id = id.clone();
    use_effect(move || {
        route_id.set(effect_id.clone());
    });

    let invoice = use_server_future(move || {
        let token = crate::auth::sess_token();
        let current = route_id();
        async move { get_invoice(token, current).await }
    })?;

    rsx! {
        div { class: "page-head toolbar",
            Link { to: i18n::url(&format!("/orders/{}", id)), class: "back-link", "← " {i18n::t("invoice.back_order")} }
            div { class: "spacer" }
            button {
                class: "btn btn-secondary btn-sm",
                onclick: move |_| {
                    #[cfg(feature = "web")]
                    if let Some(w) = web_sys::window() {
                        let _ = w.print();
                    }
                },
                {i18n::t("invoice.print")}
            }
        }

        match &*invoice.read() {
            None => rsx! { LoadingSpinner {} },
            Some(Err(e)) => rsx! {
                Alert { message: tr(&e.to_string()), alert_type: Some("danger".to_string()) }
            },
            Some(Ok(None)) => rsx! {
                div { class: "empty-state",
                    h3 { {i18n::t("invoice.not_found")} }
                    Link { to: i18n::url(&format!("/orders/{}", id)), class: "btn btn-primary", {i18n::t("invoice.back_order")} }
                }
            },
            Some(Ok(Some(inv))) => rsx! {
                div { class: "doc-sheet",
                    div { class: "doc-head",
                        div {
                            h2 { "{inv.seller_name}" }
                            p { class: "muted small", {i18n::t("checkout.eik")} ": " "{inv.seller_eik}" }
                            if !inv.seller_vat.is_empty() {
                                p { class: "muted small", {i18n::t("checkout.vat_number")} ": " "{inv.seller_vat}" }
                            }
                            p { class: "muted small", "{inv.seller_address}" }
                        }
                        div { class: "doc-title",
                            h1 { {i18n::t("invoice.doc_title")} }
                            p { class: "muted", {i18n::t("invoice.number")} ": " strong { "{inv.number}" } }
                            p { class: "muted", {i18n::t("orders.date")} ": " "{inv.date[..10.min(inv.date.len())].to_string()}" }
                            p { class: "muted", {i18n::t("invoice.vat_date")} ": " "{inv.vat_date}" }
                        }
                    }

                    div { class: "doc-buyer",
                        h3 { {i18n::t("invoice.buyer")} }
                        p {
                            if inv.buyer_type == crate::models::BUYER_LEGAL {
                                strong { "{inv.buyer_company}" }
                                br {}
                                if !inv.buyer_eik.is_empty() {
                                    span { class: "muted small", {i18n::t("checkout.eik")} ": " "{inv.buyer_eik}" }
                                }
                                if !inv.buyer_country.is_empty() && inv.buyer_country != "BG" {
                                    span { class: "muted small", {i18n::t("checkout.buyer_country")} ": " "{inv.buyer_country}" }
                                }
                                if !inv.buyer_vat.is_empty() {
                                    br {}
                                    span { class: "muted small", {i18n::t("checkout.vat_number")} ": " "{inv.buyer_vat}" }
                                }
                            } else {
                                strong { "{inv.buyer_name}" }
                            }
                            br {}
                            span { class: "muted small", "{inv.buyer_address}" }
                        }
                    }

                    div { class: "table-wrap",
                        table { class: "table",
                            thead { tr {
                                th { {i18n::t("orders.product")} }
                                th { {i18n::t("orders.qty")} }
                                th { {i18n::t("invoice.unit_net")} }
                                th { {i18n::t("invoice.vat_rate")} }
                                th { {i18n::t("invoice.net")} }
                                th { {i18n::t("invoice.vat")} }
                                th { {i18n::t("invoice.gross")} }
                            } }
                            tbody {
                                for l in inv.lines.iter() {
                                    tr {
                                        td { "{l.name}" }
                                        td { "{l.quantity}" }
                                        td { "{i18n::money(crate::models::from_cents(l.unit_net_cents))}" }
                                        td { "{l.vat_rate}%" }
                                        td { "{i18n::money(crate::models::from_cents(l.net_cents))}" }
                                        td { "{i18n::money(crate::models::from_cents(l.vat_cents))}" }
                                        td { "{i18n::money(crate::models::from_cents(l.gross_cents))}" }
                                    }
                                }
                            }
                        }
                    }

                    div { class: "doc-totals",
                        div { class: "summary-row",
                            span { class: "muted", {i18n::t("invoice.net")} }
                            span { "{i18n::money(crate::models::from_cents(inv.total_net_cents))}" }
                        }
                        div { class: "summary-row",
                            span { class: "muted", {i18n::t("invoice.vat")} }
                            span { "{i18n::money(crate::models::from_cents(inv.total_vat_cents))}" }
                        }
                        div { class: "summary-row summary-total",
                            span { {i18n::t("invoice.gross")} }
                            span { "{i18n::money(crate::models::from_cents(inv.total_gross_cents))}" }
                        }
                    }

                    // Чужда валута: след общата сума — ЕЦБ курс и сума в евро
                    // (задължение по данъчното законодателство, счетоводно).
                    if let Some((ccy, ecb_rate, fx_date, eur_gross)) = fx_block(inv) {
                        div { class: "doc-fx", style: "margin-top: 10px; text-align: right;",
                            p { class: "muted small",
                                {i18n::t("invoice.fx_rate")} ": 1 EUR = " "{ecb_rate}" " " "{ccy}"
                                " (" {i18n::t("invoice.fx_ecb")} ", " "{fx_date}" ")"
                            }
                            p { class: "muted small",
                                {i18n::t("invoice.fx_eur")} ": " "{eur_gross}"
                            }
                        }
                    }

                    if !inv.note.is_empty() {
                        p { class: "muted", style: "margin-top: 10px;", "{inv.note}" }
                    }
                }
            }
        }
    }
}

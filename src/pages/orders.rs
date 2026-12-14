use crate::components::catalog::Pagination;
use crate::components::common::{Alert, ConfirmModal, LoadingSpinner};
use crate::i18n::{self, tr};
use crate::models::Order;
use crate::pages::account_api::{cancel_order, list_my_orders};
use dioxus::prelude::*;

fn status_class(status: &str) -> &'static str {
    match status {
        "new" | "pending_payment" => "badge-warning",
        "paid" | "done" => "badge-success",
        "in-progress" => "badge-info",
        _ => "badge-danger",
    }
}

fn cancellable(status: &str) -> bool {
    matches!(status, "new" | "pending_payment" | "in-progress")
}

#[component]
pub fn Orders() -> Element {
    i18n::subscribe();
    crate::auth::subscribe_user();

    let user = crate::auth::CURRENT_USER.read().clone();
    if user.is_none() {
        return rsx! {
            div { class: "empty-state",
                h2 { {i18n::t("checkout.login_required")} }
                Link { to: i18n::url("/login"), class: "btn btn-primary", {i18n::t("checkout.go_login")} }
            }
        };
    }

    let mut status = use_signal(String::new);
    let mut page = use_signal(|| 1i64);
    let mut tick = use_signal(|| 0i32);
    let mut confirm_id = use_signal(|| None::<String>);
    let mut error = use_signal(|| None::<String>);

    let current_status = status();
    let current_page = page();

    let orders = use_server_future(move || {
        let token = crate::auth::sess_token();
        let st = current_status.clone();
        let _ = tick();
        async move { list_my_orders(token, Some(st), current_page, 10).await }
    })?;

    rsx! {
        div { class: "page-head", h1 { {i18n::t("orders.list_title")} } }

        if let Some(err) = error().as_ref() {
            Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
        }

        div { class: "toolbar",
            select {
                class: "input",
                style: "max-width: 220px;",
                value: "{status}",
                onchange: move |e| { status.set(e.value()); page.set(1); },
                option { value: "", {i18n::t("orders.filter_all")} }
                option { value: "new", {i18n::t("orders.status.new")} }
                option { value: "pending_payment", {i18n::t("orders.status.pending_payment")} }
                option { value: "paid", {i18n::t("orders.status.paid")} }
                option { value: "in-progress", {i18n::t("orders.status.in_progress")} }
                option { value: "done", {i18n::t("orders.status.done")} }
                option { value: "cancelled", {i18n::t("orders.status.cancelled")} }
                option { value: "payment_failed", {i18n::t("orders.status.payment_failed")} }
            }
        }

        match &*orders.read() {
            None => rsx! { LoadingSpinner {} },
            Some(Err(e)) => rsx! {
                Alert { message: tr(&e.to_string()), alert_type: Some("danger".to_string()) }
            },
            Some(Ok(list)) => {
                let total_pages = list.pagination.total_pages;
                let rows = list.items.clone();
                if rows.is_empty() {
                    rsx! {
                        div { class: "empty-state",
                            p { class: "muted", {i18n::t("orders.empty")} }
                            Link { to: i18n::url("/products"), class: "btn btn-primary", {i18n::t("cart.browse")} }
                        }
                    }
                } else {
                    rsx! {
                        OrdersTable { rows, confirm_id: confirm_id }
                        Pagination { page: page, total_pages: total_pages }
                    }
                }
            }
        }

        if let Some(id) = confirm_id() {
            ConfirmModal {
                is_open: true,
                title: i18n::t("orders.cancel_title"),
                message: i18n::t("orders.cancel_text"),
                confirm_label: i18n::t("orders.cancel"),
                cancel_label: i18n::t("common.cancel"),
                on_confirm: move |_| {
                    let id = id.clone();
                    let token = crate::auth::sess_token();
                    spawn(async move {
                        match cancel_order(token, id).await {
                            Ok(_) => { confirm_id.set(None); tick += 1; }
                            Err(e) => { confirm_id.set(None); error.set(Some(tr(&e.to_string()))); }
                        }
                    });
                },
                on_cancel: move |_| confirm_id.set(None),
            }
        }
    }
}

#[component]
fn OrdersTable(rows: Vec<Order>, confirm_id: Signal<Option<String>>) -> Element {
    i18n::subscribe();
    rsx! {
        div { class: "card table-wrap",
            table { class: "table",
                thead {
                    tr {
                        th { {i18n::t("orders.code")} }
                        th { {i18n::t("orders.date")} }
                        th { {i18n::t("orders.status")} }
                        th { {i18n::t("orders.total")} }
                        th { "" }
                    }
                }
                tbody {
                    for o in rows.iter() {
                        tr {
                            td { Link { to: i18n::url(&format!("/orders/{}", o.id)), "{o.code}" } }
                            td { class: "muted small",
                                "{o.created_at.as_deref().map(|d| &d[..10.min(d.len())]).unwrap_or_default()}"
                            }
                            td {
                                span { class: "badge {status_class(&o.status)}",
                                    {i18n::t(o.status_key())}
                                }
                            }
                            td { "{crate::i18n::money(crate::models::from_cents(o.final_cents))}" }
                            td {
                                div { style: "display: flex; gap: 8px; justify-content: flex-end;",
                                    Link { to: i18n::url(&format!("/orders/{}", o.id)), class: "btn btn-ghost btn-sm", {i18n::t("common.view")} }
                                    if cancellable(&o.status) {
                                        button {
                                            class: "btn btn-danger btn-sm",
                                            onclick: {
                                                let id = o.id.clone();
                                                move |_| { confirm_id.set(Some(id.clone())); }
                                            },
                                            {i18n::t("orders.cancel")}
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

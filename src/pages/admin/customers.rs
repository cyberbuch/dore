use crate::components::common::{Alert, ConfirmModal};
use crate::i18n::{self, tr};
use crate::models::ROLE_ADMIN;
use crate::pages::admin::nav::AdminNav;
use crate::pages::admin_api::{admin_list_customers, admin_set_user_active, CustomerRow};
use dioxus::prelude::*;

#[component]
pub fn AdminCustomers() -> Element {
    i18n::subscribe();
    crate::auth::subscribe_user();

    let user = crate::auth::CURRENT_USER.peek().clone();
    if user.as_ref().map(|u| u.role.as_str()) != Some(ROLE_ADMIN) {
        return rsx! { div { class: "empty-state", h2 { {i18n::t("err.forbidden")} } } };
    }

    let mut tick = use_signal(|| 0i32);
    let mut search = use_signal(String::new);
    let mut page = use_signal(|| 1i64);
    let mut error = use_signal(|| None::<String>);
    let mut confirm = use_signal(|| None::<(String, bool)>); // (user_id, new_active)

    let customers = use_server_future(move || {
        let token = crate::auth::sess_token();
        let _ = tick();
        let q = search();
        let p = page();
        async move {
            admin_list_customers(token, if q.trim().is_empty() { None } else { Some(q) }, p, 20).await
        }
    })?;

    rsx! {
        div { class: "page-head",
            h1 { {i18n::t("admin.customers.title")} }
        }
        AdminNav {}

        if let Some(err) = error().as_ref() {
            Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
        }

        div { class: "toolbar",
            input {
                class: "input",
                style: "max-width: 280px;",
                placeholder: i18n::t("admin.customers.search_ph"),
                value: "{search}",
                oninput: move |e| { search.set(e.value()); page.set(1); }
            }
        }

        {
            let body = match &*customers.read() {
                None => rsx! { crate::components::common::LoadingSpinner {} },
                Some(Err(e)) => rsx! {
                    Alert { message: tr(&e.to_string()), alert_type: Some("danger".to_string()) }
                },
                Some(Ok(list)) => {
                    let items = list.items.clone();
                    let pag = list.pagination.clone();
                    rsx! {
                        div { class: "card table-wrap",
                            table { class: "table",
                                thead { tr {
                                    th { {i18n::t("admin.customers.email")} }
                                    th { {i18n::t("admin.customers.name")} }
                                    th { {i18n::t("admin.customers.role")} }
                                    th { {i18n::t("admin.customers.status")} }
                                    th { {i18n::t("admin.customers.orders")} }
                                    th { {i18n::t("admin.customers.spent")} }
                                    th { {i18n::t("admin.customers.last_order")} }
                                    th { "" }
                                } }
                                tbody {
                                    for c in items.iter() {
                                        CustomerTableRow {
                                            key: "{c.id}",
                                            row: c.clone(),
                                            on_toggle: move |(id, active)| confirm.set(Some((id, active))),
                                        }
                                    }
                                }
                            }
                        }
                        div { class: "toolbar", style: "justify-content: flex-end;",
                            span { class: "muted small", {i18n::t("admin.customers.page")} ": " "{pag.page}" " / " "{pag.total_pages}" " (" "{pag.total}" ")" }
                            button {
                                class: "btn btn-secondary btn-sm",
                                disabled: pag.page <= 1,
                                onclick: move |_| page.set((page() - 1).max(1)),
                                "←"
                            }
                            button {
                                class: "btn btn-secondary btn-sm",
                                disabled: pag.page >= pag.total_pages,
                                onclick: move |_| page.set(page() + 1),
                                "→"
                            }
                        }
                    }
                }
            };
            body
        }

        if let Some((uid, active)) = confirm() {
            ConfirmModal {
                is_open: true,
                title: i18n::t(if active { "admin.customers.activate_title" } else { "admin.customers.ban_title" }).to_string(),
                message: i18n::t(if active { "admin.customers.activate_text" } else { "admin.customers.ban_text" }).to_string(),
                confirm_label: i18n::t(if active { "admin.customers.activate" } else { "admin.customers.ban" }).to_string(),
                cancel_label: i18n::t("common.cancel").to_string(),
                on_confirm: move |_| {
                    let uid = uid.clone();
                    let token = crate::auth::sess_token();
                    spawn(async move {
                        match admin_set_user_active(token, uid, active).await {
                            Ok(()) => { confirm.set(None); tick += 1; }
                            Err(e) => { confirm.set(None); error.set(Some(tr(&e.to_string()))); }
                        }
                    });
                },
                on_cancel: move |_| confirm.set(None),
            }
        }
    }
}

#[component]
fn CustomerTableRow(
    row: CustomerRow,
    on_toggle: EventHandler<(String, bool)>,
) -> Element {
    i18n::subscribe();
    let role_badge = if row.role == ROLE_ADMIN {
        "badge badge-info"
    } else if row.role == crate::models::ROLE_GUEST {
        "badge"
    } else {
        "badge badge-success"
    };
    rsx! {
        tr {
            td { "{row.email}" }
            td { {row.name.clone().unwrap_or_default()} }
            td { span { class: "{role_badge}", "{row.role}" } }
            td {
                if row.is_active {
                    span { class: "badge badge-success", {i18n::t("common.yes")} }
                } else {
                    span { class: "badge badge-danger", {i18n::t("common.no")} }
                }
                if row.must_change_password {
                    span { class: "badge badge-warning", style: "margin-left: 6px;", {i18n::t("admin.customers.must_change")} }
                }
            }
            td { "{row.orders_count}" }
            td { "{i18n::money(crate::models::from_cents(row.spent_cents))}" }
            td { class: "muted small", {row.last_order_at.clone().unwrap_or_default()} }
            td {
                button {
                    class: if row.is_active { "btn btn-danger btn-sm" } else { "btn btn-secondary btn-sm" },
                    onclick: move |_| on_toggle.call((row.id.clone(), !row.is_active)),
                    if row.is_active { {i18n::t("admin.customers.ban")} } else { {i18n::t("admin.customers.activate")} }
                }
            }
        }
    }
}

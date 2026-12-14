use crate::components::common::{Alert, Button, ConfirmModal, Modal};
use crate::i18n::{self, tr};
use crate::models::ROLE_ADMIN;
use crate::pages::admin::nav::AdminNav;
use crate::pages::admin_api::{
    admin_customer_orders, admin_list_customers, admin_set_customer_note, admin_set_user_active,
    set_user_role, CustomerOrderRow, CustomerRow,
};
use dioxus::prelude::*;

#[component]
pub fn AdminCustomers() -> Element {
    i18n::subscribe();
    crate::auth::subscribe_user();

    let user = crate::auth::CURRENT_USER.peek().clone();
    if !user.as_ref().map(|u| crate::models::has_perm(&u.role, "customers")).unwrap_or(false) {
        return rsx! { div { class: "empty-state", h2 { {i18n::t("err.forbidden")} } } };
    }

    let mut tick = use_signal(|| 0i32);
    let mut search = use_signal(String::new);
    let mut page = use_signal(|| 1i64);
    let mut error = use_signal(|| None::<String>);
    let mut confirm = use_signal(|| None::<(String, bool)>); // (user_id, new_active)
    // Поръчки на избран клиент: (имейл, редове).
    let mut orders_view = use_signal(|| None::<(String, Vec<CustomerOrderRow>)>);
    // Модал за бележка: (user_id, имейл, текст).
    let mut note_modal = use_signal(|| None::<(String, String, String)>);
    let mut note_text = use_signal(String::new);
    let mut note_busy = use_signal(|| false);
    let mut notice = use_signal(|| None::<String>);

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
        if let Some(msg) = notice().as_ref() {
            Alert { message: msg.clone(), alert_type: Some("success".to_string()) }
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
                                            on_role: move |(id, role)| {
                                                let token = crate::auth::sess_token();
                                                spawn(async move {
                                                    match set_user_role(token, id, role).await {
                                                        Ok(()) => { tick += 1; }
                                                        Err(e) => error.set(Some(tr(&e.to_string()))),
                                                    }
                                                });
                                            },
                                            on_orders: move |c: CustomerRow| {
                                                let token = crate::auth::sess_token();
                                                spawn(async move {
                                                    match admin_customer_orders(token, c.id.clone()).await {
                                                        Ok(list) => orders_view.set(Some((c.email.clone(), list))),
                                                        Err(e) => error.set(Some(tr(&e.to_string()))),
                                                    }
                                                });
                                            },
                                            on_note: move |c: CustomerRow| {
                                                note_text.set(c.admin_note.clone().unwrap_or_default());
                                                note_modal.set(Some((
                                                    c.id.clone(),
                                                    c.email.clone(),
                                                    c.admin_note.clone().unwrap_or_default(),
                                                )));
                                            },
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

        if let Some((email, orders)) = orders_view() {
            div { class: "card", style: "margin-top: 16px;",
                div { style: "display: flex; justify-content: space-between; align-items: center;",
                    h2 { style: "margin-top: 0;", {i18n::t("admin.customers.orders_title")} " " "{email}" }
                    button {
                        class: "btn btn-ghost btn-sm",
                        onclick: move |_| orders_view.set(None),
                        "×"
                    }
                }
                if orders.is_empty() {
                    p { class: "muted", {i18n::t("admin.customers.no_orders")} }
                } else {
                    div { class: "table-wrap",
                        table { class: "table",
                            thead { tr {
                                th { {i18n::t("admin.customers.col_code")} }
                                th { {i18n::t("admin.customers.col_status")} }
                                th { {i18n::t("admin.customers.col_total")} }
                                th { {i18n::t("admin.customers.col_date")} }
                            } }
                            tbody {
                                for o in orders.iter() {
                                    tr {
                                        td { "{o.code}" }
                                        td { "{o.status}" }
                                        td { {i18n::money(crate::models::from_cents(o.final_cents))} }
                                        td { class: "muted small", "{o.created_at}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        if let Some((uid, email, _)) = note_modal() {
            Modal {
                is_open: true,
                title: i18n::t("admin.customers.note_title").to_string(),
                on_close: move |_| note_modal.set(None),
                p { class: "muted small", "{email}" }
                div { class: "form-group",
                    label { class: "label", {i18n::t("admin.customers.note_label")} }
                    textarea {
                        class: "input",
                        rows: "4",
                        value: "{note_text}",
                        oninput: move |e| note_text.set(e.value()),
                    }
                }
                div { style: "display: flex; gap: 10px; justify-content: flex-end;",
                    Button {
                        text: i18n::t("common.save").to_string(),
                        disabled: Some(note_busy()),
                        onclick: move |_| {
                            let id = uid.clone();
                            let text = note_text();
                            let token = crate::auth::sess_token();
                            note_busy.set(true);
                            error.set(None);
                            spawn(async move {
                                match admin_set_customer_note(token, id, text).await {
                                    Ok(()) => {
                                        note_modal.set(None);
                                        notice.set(Some(i18n::t("admin.customers.note_saved").to_string()));
                                        tick += 1;
                                    }
                                    Err(e) => error.set(Some(tr(&e.to_string()))),
                                }
                                note_busy.set(false);
                            });
                        },
                    }
                    Button {
                        text: i18n::t("common.cancel").to_string(),
                        variant: Some("secondary".to_string()),
                        onclick: move |_| note_modal.set(None),
                    }
                }
            }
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
    on_role: EventHandler<(String, String)>,
    on_orders: EventHandler<CustomerRow>,
    on_note: EventHandler<CustomerRow>,
) -> Element {
    i18n::subscribe();
    let role_badge = if row.role == ROLE_ADMIN {
        "badge badge-info"
    } else if row.role == crate::models::ROLE_GUEST {
        "badge"
    } else {
        "badge badge-success"
    };
    let can_edit_role = crate::auth::CURRENT_USER
        .peek()
        .as_ref()
        .map(|u| u.role == ROLE_ADMIN)
        .unwrap_or(false)
        && row.role != crate::models::ROLE_GUEST;
    let role_row_id = row.id.clone();
    let toggle_row_id = row.id.clone();
    let orders_row = row.clone();
    let note_row = row.clone();
    rsx! {
        tr {
            td {
                "{row.email}"
                if let Some(note) = row.admin_note.as_ref().filter(|n| !n.trim().is_empty()) {
                    div { class: "muted small", title: "{note}", "✎ {note}" }
                }
            }
            td { {row.name.clone().unwrap_or_default()} }
            td {
                if can_edit_role {
                    select {
                        class: "input",
                        style: "max-width: 120px;",
                        value: "{row.role}",
                        onchange: move |e| on_role.call((role_row_id.clone(), e.value())),
                        option { value: "user", "user" }
                        option { value: "editor", "editor" }
                        option { value: "stock", "stock" }
                        option { value: "admin", "admin" }
                    }
                } else {
                    span { class: "{role_badge}", "{row.role}" }
                }
            }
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
                div { style: "display: flex; gap: 6px; flex-wrap: wrap;",
                    button {
                        class: "btn btn-secondary btn-sm",
                        onclick: move |_| on_orders.call(orders_row.clone()),
                        {i18n::t("admin.customers.orders_btn")}
                    }
                    button {
                        class: "btn btn-ghost btn-sm",
                        onclick: move |_| on_note.call(note_row.clone()),
                        {i18n::t("admin.customers.note_btn")}
                    }
                    button {
                        class: if row.is_active { "btn btn-danger btn-sm" } else { "btn btn-secondary btn-sm" },
                        onclick: move |_| on_toggle.call((toggle_row_id.clone(), !row.is_active)),
                        if row.is_active { {i18n::t("admin.customers.ban")} } else { {i18n::t("admin.customers.activate")} }
                    }
                }
            }
        }
    }
}

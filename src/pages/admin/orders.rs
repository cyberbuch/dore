use crate::components::common::{Alert, LoadingSpinner};
use crate::components::catalog::Pagination;
use crate::i18n::{self, tr};
use crate::models::ROLE_ADMIN;
use crate::pages::admin::nav::AdminNav;
use crate::pages::admin_api::{
    admin_bulk_set_order_status, admin_list_orders, boxnow_cancel_shipment,
    boxnow_create_shipment, econt_cancel_shipment, econt_create_shipment, econt_track,
    set_order_status, speedy_cancel_shipment, speedy_create_shipment, speedy_track,
};
use crate::pages::pdf_api::admin_labels_pdf;
use dioxus::prelude::*;

fn status_class(status: &str) -> &'static str {
    match status {
        "new" | "pending_payment" => "badge-warning",
        "paid" | "done" => "badge-success",
        "in-progress" => "badge-info",
        _ => "badge-danger",
    }
}

#[component]
pub fn AdminOrders() -> Element {
    i18n::subscribe();
    crate::auth::subscribe_user();

    let user = crate::auth::CURRENT_USER.peek().clone();
    if user.as_ref().map(|u| u.role.as_str()) != Some(ROLE_ADMIN) {
        return rsx! { div { class: "empty-state", h2 { {i18n::t("err.forbidden")} } } };
    }

    let mut tick = use_signal(|| 0i32);
    let mut page = use_signal(|| 1i64);
    let mut filter = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let mut notice = use_signal(|| None::<String>);
    let mut selected = use_signal(Vec::<String>::new);
    let mut bulk_status = use_signal(String::new);
    let mut bulk_busy = use_signal(|| false);

    let current_page = page();
    let current_filter = filter();
    let orders = use_server_future(move || {
        let token = crate::auth::sess_token();
        let st = current_filter.clone();
        let _ = tick();
        async move { admin_list_orders(token, Some(st), current_page, 10).await }
    })?;

    rsx! {
        AdminNav {}
        div { class: "page-head", h1 { {i18n::t("admin.orders.title")} } }

        if let Some(err) = error().as_ref() {
            Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
        }
        if let Some(msg) = notice().as_ref() {
            Alert { message: msg.clone(), alert_type: Some("info".to_string()) }
        }

        div { class: "toolbar",
            select {
                class: "input",
                style: "max-width: 220px;",
                value: "{filter}",
                onchange: move |e| { filter.set(e.value()); page.set(1); },
                option { value: "", {i18n::t("orders.filter_all")} }
                option { value: "new", {i18n::t("orders.status.new")} }
                option { value: "pending_payment", {i18n::t("orders.status.pending_payment")} }
                option { value: "paid", {i18n::t("orders.status.paid")} }
                option { value: "in-progress", {i18n::t("orders.status.in_progress")} }
                option { value: "done", {i18n::t("orders.status.done")} }
                option { value: "cancelled", {i18n::t("orders.status.cancelled")} }
                option { value: "payment_failed", {i18n::t("orders.status.payment_failed")} }
            }
            if !selected().is_empty() {
                span { class: "muted small", "{selected().len()} " {i18n::t("admin.orders.selected")} }
                select {
                    class: "input",
                    style: "max-width: 180px;",
                    value: "{bulk_status}",
                    onchange: move |e| bulk_status.set(e.value()),
                    option { value: "", {i18n::t("admin.orders.bulk_pick_status")} }
                    option { value: "paid", {i18n::t("orders.status.paid")} }
                    option { value: "in-progress", {i18n::t("orders.status.in_progress")} }
                    option { value: "done", {i18n::t("orders.status.done")} }
                    option { value: "cancelled", {i18n::t("orders.status.cancelled")} }
                }
                button {
                    class: "btn btn-primary btn-sm",
                    disabled: bulk_busy() || bulk_status().is_empty(),
                    onclick: move |_| {
                        let ids = selected();
                        let st = bulk_status();
                        let token = crate::auth::sess_token();
                        bulk_busy.set(true);
                        spawn(async move {
                            match admin_bulk_set_order_status(token, ids, st).await {
                                Ok(n) => {
                                    notice.set(Some(format!("{}: {}", i18n::t("admin.orders.bulk_done"), n)));
                                    selected.set(Vec::new());
                                    tick += 1;
                                }
                                Err(e) => error.set(Some(tr(&e.to_string()))),
                            }
                            bulk_busy.set(false);
                        });
                    },
                    {i18n::t("admin.orders.bulk_apply")}
                }
                button {
                    class: "btn btn-secondary btn-sm",
                    disabled: bulk_busy(),
                    onclick: move |_| {
                        let ids = selected();
                        let token = crate::auth::sess_token();
                        bulk_busy.set(true);
                        spawn(async move {
                            match admin_labels_pdf(token, ids).await {
                                Ok(b64) => {
                                    use base64::Engine;
                                    if let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(b64.as_bytes()) {
                                        crate::download::download_bytes("labels.pdf", &bytes);
                                    }
                                }
                                Err(e) => error.set(Some(tr(&e.to_string()))),
                            }
                            bulk_busy.set(false);
                        });
                    },
                    {i18n::t("pdf.print_labels")}
                }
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
                let header_rows = rows.clone();
                rsx! {
                    div { class: "card table-wrap",
                        table { class: "table",
                            thead { tr {
                                th {
                                    input {
                                        r#type: "checkbox",
                                        checked: !header_rows.is_empty() && header_rows.iter().all(|o| selected().contains(&o.id)),
                                        onchange: move |e| {
                                            let mut sel = selected();
                                            if e.checked() {
                                                for o in header_rows.iter() { if !sel.contains(&o.id) { sel.push(o.id.clone()); } }
                                            } else {
                                                sel.retain(|id| !header_rows.iter().any(|o| &o.id == id));
                                            }
                                            selected.set(sel);
                                        },
                                    }
                                }
                                th { {i18n::t("orders.code")} }
                                th { {i18n::t("orders.date")} }
                                th { {i18n::t("orders.status")} }
                                th { {i18n::t("orders.total")} }
                                th { {i18n::t("admin.orders.change_status")} }
                                th { {i18n::t("admin.orders.shipping")} }
                                th { "" }
                            } }
                            tbody {
                                for o in rows.iter() {
                                    { let row_id = o.id.clone(); rsx! {
                                    tr {
                                        td {
                                            input {
                                                r#type: "checkbox",
                                                checked: selected().contains(&row_id),
                                                onchange: move |e| {
                                                    let mut sel = selected();
                                                    if e.checked() { if !sel.contains(&row_id) { sel.push(row_id.clone()); } }
                                                    else { sel.retain(|x| x != &row_id); }
                                                    selected.set(sel);
                                                },
                                            }
                                        }
                                        td { Link { to: "/orders/{o.id}", "{o.code}" } }
                                        td { class: "muted small",
                                            "{o.created_at.as_deref().map(|d| &d[..10.min(d.len())]).unwrap_or_default()}"
                                        }
                                        td {
                                            span { class: "badge {status_class(&o.status)}", {i18n::t(o.status_key())} }
                                        }
                                        td { "{crate::i18n::money(crate::models::from_cents(o.final_cents))}" }
                                        td {
                                            select {
                                                class: "input",
                                                style: "max-width: 150px;",
                                                value: "{o.status}",
                                                onchange: {
                                                    let id = o.id.clone();
                                                    let current = o.status.clone();
                                                    move |e| {
                                                        let next = e.value();
                                                        if next == current { return; }
                                                        let token = crate::auth::sess_token();
                                                        let oid = id.clone();
                                                        spawn(async move {
                                                            match set_order_status(token, oid, next).await {
                                                                Ok(_) => { tick += 1; error.set(None); }
                                                                Err(err) => error.set(Some(tr(&err.to_string()))),
                                                            }
                                                        });
                                                    }
                                                },
                                                option { value: "new", {i18n::t("orders.status.new")} }
                                                option { value: "pending_payment", {i18n::t("orders.status.pending_payment")} }
                                                option { value: "paid", {i18n::t("orders.status.paid")} }
                                                option { value: "in-progress", {i18n::t("orders.status.in_progress")} }
                                                option { value: "done", {i18n::t("orders.status.done")} }
                                                option { value: "cancelled", {i18n::t("orders.status.cancelled")} }
                                                option { value: "payment_failed", {i18n::t("orders.status.payment_failed")} }
                                            }
                                        }
                                        td {
                                            if let Some(num) = o.shipping_num.clone().filter(|n| !n.is_empty()) {
                                                {
                                                let carrier = o.shipping_carrier.clone().unwrap_or_default();
                                                rsx! {
                                                div { style: "display: flex; gap: 6px; align-items: center; flex-wrap: wrap;",
                                                    span { class: "muted small",
                                                        "{carrier}: {num}"
                                                    }
                                                    if carrier != "boxnow" {
                                                        button {
                                                            class: "btn btn-ghost btn-sm",
                                                            onclick: {
                                                                let id = o.id.clone();
                                                                let is_speedy = carrier == "speedy";
                                                                move |_| {
                                                                    let token = crate::auth::sess_token();
                                                                    let oid = id.clone();
                                                                    spawn(async move {
                                                                        let result = if is_speedy {
                                                                            speedy_track(token, oid).await.map(|st| format!(
                                                                                "{}: {} {}",
                                                                                st.parcel_id, st.description, st.place
                                                                            ))
                                                                        } else {
                                                                            econt_track(token, oid).await.map(|st| format!(
                                                                                "{}: {} {}",
                                                                                st.loading_num, st.short_status, st.status_step
                                                                            ))
                                                                        };
                                                                        match result {
                                                                            Ok(msg) => notice.set(Some(msg)),
                                                                            Err(e) => notice.set(Some(tr(&e.to_string()))),
                                                                        }
                                                                    });
                                                                }
                                                            },
                                                            {i18n::t("admin.plugins.track")}
                                                        }
                                                    }
                                                    button {
                                                        class: "btn btn-ghost btn-sm",
                                                        onclick: {
                                                            let id = o.id.clone();
                                                            let is_speedy = carrier == "speedy";
                                                            let is_boxnow = carrier == "boxnow";
                                                            move |_| {
                                                                let token = crate::auth::sess_token();
                                                                let oid = id.clone();
                                                                spawn(async move {
                                                                    let result = if is_boxnow {
                                                                        boxnow_cancel_shipment(token, oid).await.map(|_| ())
                                                                    } else if is_speedy {
                                                                        speedy_cancel_shipment(token, oid).await.map(|_| ())
                                                                    } else {
                                                                        econt_cancel_shipment(token, oid).await.map(|_| ())
                                                                    };
                                                                    match result {
                                                                        Ok(_) => {
                                                                            notice.set(Some(i18n::t("admin.plugins.cancel_ok").to_string()));
                                                                            tick += 1;
                                                                        }
                                                                        Err(e) => notice.set(Some(tr(&e.to_string()))),
                                                                    }
                                                                });
                                                            }
                                                        },
                                                        {i18n::t("admin.plugins.cancel")}
                                                    }
                                                }
                                                }
                                                }
                                            } else {
                                                div { style: "display: flex; gap: 6px; flex-wrap: wrap;",
                                                    button {
                                                        class: "btn btn-secondary btn-sm",
                                                        onclick: {
                                                            let id = o.id.clone();
                                                            move |_| {
                                                                let token = crate::auth::sess_token();
                                                                let oid = id.clone();
                                                                spawn(async move {
                                                                    match econt_create_shipment(token, oid).await {
                                                                        Ok(s) => {
                                                                            let mut msg = format!("{} {}", i18n::t("admin.plugins.create"), s.loading_num);
                                                                            if !s.total.is_empty() {
                                                                                msg.push_str(&format!(" — {} {}", s.total, s.currency));
                                                                            }
                                                                            notice.set(Some(msg));
                                                                            tick += 1;
                                                                        }
                                                                        Err(e) => notice.set(Some(tr(&e.to_string()))),
                                                                    }
                                                                });
                                                            }
                                                        },
                                                        {i18n::t("admin.plugins.create_econt")}
                                                    }
                                                    button {
                                                        class: "btn btn-secondary btn-sm",
                                                        onclick: {
                                                            let id = o.id.clone();
                                                            move |_| {
                                                                let token = crate::auth::sess_token();
                                                                let oid = id.clone();
                                                                spawn(async move {
                                                                    match speedy_create_shipment(token, oid).await {
                                                                        Ok(s) => {
                                                                            let mut msg = format!("{} {}", i18n::t("admin.plugins.create"), s.shipment_id);
                                                                            if !s.total.is_empty() {
                                                                                msg.push_str(&format!(" — {} {}", s.total, s.currency));
                                                                            }
                                                                            notice.set(Some(msg));
                                                                            tick += 1;
                                                                        }
                                                                        Err(e) => notice.set(Some(tr(&e.to_string()))),
                                                                    }
                                                                });
                                                            }
                                                        },
                                                        {i18n::t("admin.plugins.create_speedy")}
                                                    }
                                                    button {
                                                        class: "btn btn-secondary btn-sm",
                                                        onclick: {
                                                            let id = o.id.clone();
                                                            move |_| {
                                                                let token = crate::auth::sess_token();
                                                                let oid = id.clone();
                                                                spawn(async move {
                                                                    match boxnow_create_shipment(token, oid).await {
                                                                        Ok(s) => {
                                                                            notice.set(Some(format!(
                                                                                "{} {}",
                                                                                i18n::t("admin.plugins.create"),
                                                                                s.reference_number
                                                                            )));
                                                                            tick += 1;
                                                                        }
                                                                        Err(e) => notice.set(Some(tr(&e.to_string()))),
                                                                    }
                                                                });
                                                            }
                                                        },
                                                        {i18n::t("admin.plugins.create_boxnow")}
                                                    }
                                                }
                                            }
                                        }
                                        td {
                                            Link { to: "/orders/{o.id}", class: "btn btn-ghost btn-sm", {i18n::t("common.view")} }
                                        }
                                    }
                                    } }
                                }
                            }
                        }
                    }
                    Pagination { page: page, total_pages: total_pages }
                }
            }
        }
    }
}

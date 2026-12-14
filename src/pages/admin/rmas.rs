use crate::components::catalog::Pagination;
use crate::components::common::{Alert, ConfirmModal};
use crate::i18n::{self, tr};
use crate::models::{ROLE_ADMIN, RMA_APPROVED, RMA_RECEIVED, RMA_REFUNDED, RMA_REJECTED, RMA_REQUESTED};
use crate::pages::admin::nav::AdminNav;
use crate::pages::rma_api::{admin_list_rmas, admin_refund_rma, admin_set_rma_status};
use dioxus::prelude::*;

#[component]
pub fn AdminRmas() -> Element {
    i18n::subscribe();
    crate::auth::subscribe_user();

    let user = crate::auth::CURRENT_USER.peek().clone();
    if !user.as_ref().map(|u| crate::models::has_perm(&u.role, "orders")).unwrap_or(false) {
        return rsx! { div { class: "empty-state", h2 { {i18n::t("err.forbidden")} } } };
    }

    let mut tick = use_signal(|| 0i32);
    let mut page = use_signal(|| 1i64);
    let mut filter = use_signal(|| "requested".to_string());
    let mut error = use_signal(|| None::<String>);
    let mut busy_id = use_signal(|| None::<String>);
    let mut confirm = use_signal(|| None::<(String, String)>); // (rma_id, action)

    let list = use_server_future(move || {
        let token = crate::auth::sess_token();
        let _ = tick();
        let f = filter();
        let p = page();
        async move {
            let filt = if f == "all" { None } else { Some(f) };
            admin_list_rmas(token, filt, p, 20).await
        }
    })?;

    let mut run_action = move |rma_id: String, action: String| {
        busy_id.set(Some(rma_id.clone()));
        error.set(None);
        let token = crate::auth::sess_token();
        spawn(async move {
            let res = match action.as_str() {
                "approve" => admin_set_rma_status(token, rma_id, RMA_APPROVED.to_string())
                    .await
                    .map(|_| ()),
                "reject" => admin_set_rma_status(token.clone(), rma_id, RMA_REJECTED.to_string())
                    .await
                    .map(|_| ()),
                "received" => admin_set_rma_status(token.clone(), rma_id, RMA_RECEIVED.to_string())
                    .await
                    .map(|_| ()),
                "refund" => admin_refund_rma(token, rma_id).await.map(|_| ()),
                _ => Ok(()),
            };
            busy_id.set(None);
            if let Err(e) = res {
                error.set(Some(format!("{e}")));
            }
            tick += 1;
        });
    };

    rsx! {
        div { class: "page-head", h1 { {i18n::t("admin.rmas.title")} } }
        AdminNav {}

        if let Some(err) = error().as_ref() {
            Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
        }

        div { class: "toolbar",
            select {
                class: "input",
                style: "max-width: 220px;",
                value: "{filter}",
                onchange: move |e| { filter.set(e.value()); page.set(1); },
                option { value: "all", {i18n::t("admin.rmas.filter_all")} }
                option { value: RMA_REQUESTED, {{tr(&format!("rma.status.{RMA_REQUESTED}"))}} }
                option { value: RMA_APPROVED, {{tr(&format!("rma.status.{RMA_APPROVED}"))}} }
                option { value: RMA_REJECTED, {{tr(&format!("rma.status.{RMA_REJECTED}"))}} }
                option { value: RMA_RECEIVED, {{tr(&format!("rma.status.{RMA_RECEIVED}"))}} }
                option { value: RMA_REFUNDED, {{tr(&format!("rma.status.{RMA_REFUNDED}"))}} }
            }
        }

        {
            let body = match &*list.read() {
                None => rsx! { crate::components::common::LoadingSpinner {} },
                Some(Err(e)) => rsx! { Alert { message: format!("{e}"), alert_type: Some("danger".to_string()) } },
                Some(Ok(l)) => {
                    if l.items.is_empty() {
                        rsx! { div { class: "empty-state", p { {i18n::t("admin.rmas.empty")} } } }
                    } else {
                        rsx! {
                            div { class: "table-wrap",
                                table { class: "table",
                                    thead { tr {
                                        th { {i18n::t("rma.date")} }
                                        th { {i18n::t("admin.rmas.order")} }
                                        th { {i18n::t("admin.rmas.customer")} }
                                        th { {i18n::t("rma.items")} }
                                        th { {i18n::t("admin.rmas.reason")} }
                                        th { {i18n::t("rma.status")} }
                                        th { {i18n::t("rma.refund")} }
                                        th { {i18n::t("admin.rmas.actions")} }
                                    } }
                                    tbody {
                                        for r in l.items.iter() {
                                            {
                                                let rid = r.id.clone();
                                                let rid_a = rid.clone();
                                                let rid_r = rid.clone();
                                                let rid_c = rid.clone();
                                                let rid_f = rid.clone();
                                                let busy = busy_id().as_deref() == Some(rid.as_str());
                                                rsx! {
                                                    tr {
                                                        td { class: "muted small", {r.created_at.clone().unwrap_or_default()} }
                                                        td {
                                                            Link { to: "/orders/{r.order_id}", class: "small", "#{r.order_code}" }
                                                        }
                                                        td { class: "small", {r.user_email.clone()} }
                                                        td { class: "small",
                                                            {r.items.iter().map(|i| format!("{}×{}", i.quantity, i.product_id)).collect::<Vec<_>>().join(", ")}
                                                        }
                                                        td { class: "small", style: "max-width: 220px;", {r.reason.clone()} }
                                                        td { span { class: "badge badge-info", {{tr(&format!("rma.status.{}", r.status))}} } }
                                                        td { if r.refund_cents > 0 { {i18n::money(crate::models::from_cents(r.refund_cents))} } else { "—" } }
                                                        td {
                                                            if r.status == RMA_REQUESTED {
                                                                button {
                                                                    class: "btn btn-success btn-sm",
                                                                    disabled: busy,
                                                                    onclick: move |_| confirm.set(Some((rid_a.clone(), "approve".to_string()))),
                                                                    {i18n::t("admin.rmas.approve")}
                                                                }
                                                                button {
                                                                    class: "btn btn-danger btn-sm",
                                                                    disabled: busy,
                                                                    onclick: move |_| confirm.set(Some((rid_r.clone(), "reject".to_string()))),
                                                                    {i18n::t("admin.rmas.reject")}
                                                                }
                                                            } else if r.status == RMA_APPROVED {
                                                                button {
                                                                    class: "btn btn-primary btn-sm",
                                                                    disabled: busy,
                                                                    onclick: move |_| confirm.set(Some((rid_c.clone(), "received".to_string()))),
                                                                    {i18n::t("admin.rmas.mark_received")}
                                                                }
                                                            } else if r.status == RMA_RECEIVED {
                                                                button {
                                                                    class: "btn btn-success btn-sm",
                                                                    disabled: busy,
                                                                    onclick: move |_| confirm.set(Some((rid_f.clone(), "refund".to_string()))),
                                                                    {i18n::t("admin.rmas.refund")}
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
                            Pagination { page, total_pages: l.pagination.total_pages }
                        }
                    }
                }
            };
            body
        }

        if let Some((rma_id, action)) = confirm() {
            {
                let label = match action.as_str() {
                    "approve" => i18n::t("admin.rmas.approve"),
                    "reject" => i18n::t("admin.rmas.reject"),
                    "received" => i18n::t("admin.rmas.mark_received"),
                    _ => i18n::t("admin.rmas.refund"),
                };
                rsx! {
                    ConfirmModal {
                        is_open: true,
                        title: label.to_string(),
                        message: format!("#{rma_id}"),
                        confirm_label: label.to_string(),
                        cancel_label: i18n::t("common.cancel").to_string(),
                        on_confirm: move |_| {
                            run_action(rma_id.clone(), action.clone());
                            confirm.set(None);
                        },
                        on_cancel: move |_| confirm.set(None),
                    }
                }
            }
        }
    }
}

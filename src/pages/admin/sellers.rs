use crate::components::common::{Alert, Button, ConfirmModal, LoadingSpinner, Modal};
use crate::i18n::{self, tr};
use crate::pages::admin::nav::AdminNav;
use crate::pages::seller_api::{
    admin_delete_seller, admin_list_sellers, admin_mark_seller_paid, admin_save_seller,
    SellerInput,
};
use dioxus::prelude::*;

/// Marketplace (ROADMAP Фаза 3): продавачи, комисиони и изплащания.
#[component]
pub fn AdminSellers() -> Element {
    i18n::subscribe();
    crate::auth::subscribe_user();

    let user = crate::auth::CURRENT_USER.peek().clone();
    if !user
        .as_ref()
        .map(|u| u.role == crate::models::ROLE_ADMIN)
        .unwrap_or(false)
    {
        return rsx! { div { class: "empty-state", h2 { {i18n::t("err.forbidden")} } } };
    }

    let mut tick = use_signal(|| 0i32);
    let mut error = use_signal(|| None::<String>);
    let mut notice = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);
    let mut modal_open = use_signal(|| false);
    let mut editing_id = use_signal(|| None::<String>);

    let mut f_name = use_signal(String::new);
    let mut f_slug = use_signal(String::new);
    let mut f_email = use_signal(String::new);
    let mut f_user_email = use_signal(String::new);
    let mut f_commission = use_signal(|| "10".to_string());
    let mut f_active = use_signal(|| true);

    // Потвърждение за изтриване/изплащане: (вид, id на продавача, име).
    let mut confirm = use_signal(|| None::<(String, String, String)>);

    let locale = i18n::locale();
    let money = move |cents: i64| {
        crate::models::format_money(crate::models::from_cents(cents), locale)
    };

    let sellers = use_resource(move || {
        let token = crate::auth::sess_token();
        let _ = tick();
        async move { admin_list_sellers(token).await }
    });

    let open_new = move |_| {
        editing_id.set(None);
        f_name.set(String::new());
        f_slug.set(String::new());
        f_email.set(String::new());
        f_user_email.set(String::new());
        f_commission.set(format!("{:.0}", crate::models::DEFAULT_SELLER_COMMISSION));
        f_active.set(true);
        error.set(None);
        modal_open.set(true);
    };

    rsx! {
        AdminNav {}
        div { class: "page-head",
            h1 { {i18n::t("admin.sellers.title")} }
        }
        p { class: "hint", {i18n::t("admin.sellers.hint")} }

        if let Some(err) = error().as_ref() {
            Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
        }
        if let Some(msg) = notice().as_ref() {
            Alert { message: msg.clone(), alert_type: Some("info".to_string()) }
        }

        div { class: "toolbar",
            Button {
                text: i18n::t("admin.sellers.new").to_string(),
                onclick: open_new,
            }
        }

        div { class: "card",
            h2 { style: "margin-top: 0;", {i18n::t("admin.sellers.list")} }
            match &*sellers.read() {
                None => rsx! { LoadingSpinner {} },
                Some(Err(e)) => rsx! { Alert { message: tr(&e.to_string()), alert_type: Some("danger".to_string()) } },
                Some(Ok(list)) => {
                    if list.is_empty() {
                        rsx! { div { class: "empty-state", p { {i18n::t("admin.sellers.empty")} } } }
                    } else {
                        rsx! {
                            div { class: "table-wrap",
                                table { class: "table",
                                    thead { tr {
                                        th { {i18n::t("admin.sellers.name")} }
                                        th { {i18n::t("admin.sellers.contact")} }
                                        th { {i18n::t("admin.sellers.commission")} }
                                        th { {i18n::t("admin.sellers.gross")} }
                                        th { {i18n::t("admin.sellers.net")} }
                                        th { {i18n::t("admin.sellers.pending")} }
                                        th { {i18n::t("admin.sellers.paid")} }
                                        th { "" }
                                    } }
                                    tbody {
                                        for s in list.iter() {
                                            {
                                                let id = s.seller.id.clone();
                                                let name = s.seller.name.clone();
                                                let commission = format!("{:.1}%", s.seller.commission_percent);
                                                let pending = s.pending_net_cents;
                                                let pending_count = s.pending_count;
                                                let edit_id = id.clone();
                                                let edit_name = s.seller.name.clone();
                                                let edit_slug = s.seller.slug.clone();
                                                let edit_email = s.seller.email.clone();
                                                let edit_user = s.user_email.clone().unwrap_or_default();
                                                let edit_commission =
                                                    format!("{}", s.seller.commission_percent);
                                                let del_id = id.clone();
                                                let del_name = name.clone();
                                                let pay_id = id.clone();
                                                let pay_name = name.clone();
                                                let active = s.seller.active;
                                                let edit_active = active;
                                                let user_label = s.user_email.clone().unwrap_or_else(|| {
                                                    i18n::t("admin.sellers.no_user").to_string()
                                                });
                                                rsx! {
                                                    tr {
                                                        td {
                                                            "{s.seller.name}"
                                                            div { class: "muted small", "{s.seller.slug}" }
                                                            if !active {
                                                                span { class: "badge badge-danger", style: "margin-left: 6px;", {i18n::t("admin.sellers.inactive")} }
                                                            }
                                                        }
                                                        td {
                                                            div { "{s.seller.email}" }
                                                            div { class: "muted small",
                                                                {i18n::t("admin.sellers.account")} ": "
                                                                code { "{user_label}" }
                                                            }
                                                        }
                                                        td { "{commission}" }
                                                        td { {money(s.gross_cents)} }
                                                        td { {money(s.net_cents)} }
                                                        td {
                                                            {money(s.pending_net_cents)}
                                                            if pending_count > 0 {
                                                                div { class: "muted small", "({pending_count})" }
                                                            }
                                                        }
                                                        td { {money(s.paid_net_cents)} }
                                                        td {
                                                            div { style: "display: flex; gap: 6px; flex-wrap: wrap;",
                                                                button {
                                                                    class: "btn btn-ghost btn-sm",
                                                                    onclick: move |_| {
                                                                        editing_id.set(Some(edit_id.clone()));
                                                                        f_name.set(edit_name.clone());
                                                                        f_slug.set(edit_slug.clone());
                                                                        f_email.set(edit_email.clone());
                                                                        f_user_email.set(edit_user.clone());
                                                                        f_commission.set(edit_commission.clone());
                                                                        f_active.set(edit_active);
                                                                        error.set(None);
                                                                        modal_open.set(true);
                                                                    },
                                                                    {i18n::t("common.edit")}
                                                                }
                                                            }
                                                            div { style: "display: flex; gap: 6px; flex-wrap: wrap; margin-top: 6px;",
                                                                if pending > 0 {
                                                                    button {
                                                                        class: "btn btn-secondary btn-sm",
                                                                        disabled: busy(),
                                                                        onclick: move |_| {
                                                                            confirm.set(Some(("payout".to_string(), pay_id.clone(), pay_name.clone())));
                                                                        },
                                                                        {i18n::t("admin.sellers.pay")}
                                                                    }
                                                                }
                                                                button {
                                                                    class: "btn btn-ghost btn-sm",
                                                                    disabled: busy(),
                                                                    onclick: move |_| {
                                                                        confirm.set(Some(("delete".to_string(), del_id.clone(), del_name.clone())));
                                                                    },
                                                                    {i18n::t("common.delete")}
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
        }

        // Форма за нов/редактиран продавач.
        Modal {
            is_open: modal_open(),
            title: if editing_id().is_some() {
                i18n::t("admin.sellers.edit").to_string()
            } else {
                i18n::t("admin.sellers.new").to_string()
            },
            on_close: move |_| modal_open.set(false),
            div { class: "form-group",
                label { class: "label", {i18n::t("admin.sellers.name")} }
                input { class: "input", value: "{f_name}", oninput: move |e| f_name.set(e.value()) }
            }
            div { class: "form-group",
                label { class: "label", {i18n::t("admin.sellers.slug")} }
                input {
                    class: "input",
                    value: "{f_slug}",
                    placeholder: "ivan-petrov",
                    oninput: move |e| f_slug.set(e.value()),
                }
            }
            div { class: "form-group",
                label { class: "label", {i18n::t("admin.sellers.email")} }
                input { class: "input", value: "{f_email}", oninput: move |e| f_email.set(e.value()) }
            }
            div { class: "form-group",
                label { class: "label", {i18n::t("admin.sellers.user_email")} }
                input {
                    class: "input",
                    value: "{f_user_email}",
                    placeholder: "user@example.com",
                    oninput: move |e| f_user_email.set(e.value()),
                }
                p { class: "hint", {i18n::t("admin.sellers.user_email_hint")} }
            }
            div { class: "form-group",
                label { class: "label", {i18n::t("admin.sellers.commission")} }
                input {
                    class: "input",
                    r#type: "number",
                    min: "0",
                    max: "100",
                    step: "0.5",
                    value: "{f_commission}",
                    oninput: move |e| f_commission.set(e.value()),
                }
            }
            label { style: "display: flex; align-items: center; gap: 8px; margin-bottom: 14px;",
                input {
                    r#type: "checkbox",
                    checked: f_active(),
                    onchange: move |e| f_active.set(e.checked()),
                }
                {i18n::t("admin.sellers.active")}
            }
            div { style: "display: flex; gap: 10px; justify-content: flex-end;",
                Button {
                    text: i18n::t("common.save").to_string(),
                    disabled: Some(busy()),
                    onclick: move |_| {
                        let name = f_name().trim().to_string();
                        let slug = f_slug().trim().to_lowercase();
                        let email = f_email().trim().to_string();
                        let user_email = {
                            let v = f_user_email().trim().to_string();
                            if v.is_empty() { None } else { Some(v) }
                        };
                        let commission = f_commission().trim().replace(',', ".").parse::<f64>().unwrap_or(0.0);
                        let active = f_active();
                        let id = editing_id();
                        let token = crate::auth::sess_token();
                        busy.set(true);
                        error.set(None);
                        notice.set(None);
                        spawn(async move {
                            let input = SellerInput {
                                id,
                                name,
                                slug,
                                email,
                                user_email,
                                commission_percent: commission,
                                active,
                            };
                            match admin_save_seller(token, input).await {
                                Ok(_) => {
                                    modal_open.set(false);
                                    notice.set(Some(i18n::t("admin.sellers.saved").to_string()));
                                    tick += 1;
                                }
                                Err(e) => error.set(Some(tr(&e.to_string()))),
                            }
                            busy.set(false);
                        });
                    },
                }
                Button {
                    text: i18n::t("common.cancel").to_string(),
                    variant: Some("secondary".to_string()),
                    onclick: move |_| modal_open.set(false),
                }
            }
        }

        // Потвърждение за изплащане/изтриване.
        if let Some((kind, id, name)) = confirm() {
            ConfirmModal {
                is_open: true,
                title: if kind == "payout" {
                    i18n::t("admin.sellers.pay_confirm_title").to_string()
                } else {
                    i18n::t("admin.sellers.delete_confirm_title").to_string()
                },
                message: if kind == "payout" {
                    i18n::t("admin.sellers.pay_confirm_text").replace("{name}", &name)
                } else {
                    i18n::t("admin.sellers.delete_confirm_text").replace("{name}", &name)
                },
                confirm_label: if kind == "payout" {
                    i18n::t("admin.sellers.pay").to_string()
                } else {
                    i18n::t("common.delete").to_string()
                },
                cancel_label: i18n::t("common.cancel").to_string(),
                on_cancel: move |_| confirm.set(None),
                on_confirm: move |_| {
                    let kind = kind.clone();
                    let id = id.clone();
                    let token = crate::auth::sess_token();
                    busy.set(true);
                    error.set(None);
                    notice.set(None);
                    confirm.set(None);
                    spawn(async move {
                        if kind == "payout" {
                            match admin_mark_seller_paid(token, id).await {
                                Ok(n) => notice.set(Some(
                                    i18n::t("admin.sellers.paid_done")
                                        .replace("{n}", &n.to_string()),
                                )),
                                Err(e) => error.set(Some(tr(&e.to_string()))),
                            }
                        } else {
                            match admin_delete_seller(token, id).await {
                                Ok(()) => notice.set(Some(i18n::t("admin.sellers.deleted").to_string())),
                                Err(e) => error.set(Some(tr(&e.to_string()))),
                            }
                        }
                        busy.set(false);
                        tick += 1;
                    });
                },
            }
        }
    }
}

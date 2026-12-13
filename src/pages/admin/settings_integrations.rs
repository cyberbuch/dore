use crate::components::common::{Alert, LoadingSpinner};
use crate::i18n::{self, tr};
use crate::pages::integrations_api::{
    api_key_create, api_key_revoke, api_keys_list, webhook_delete, webhook_save, webhook_test,
    webhooks_list, WebhookRow, WEBHOOK_EVENTS,
};
use dioxus::prelude::*;

/// Две карти за Админ → Настройки: REST API ключове и изходящи webhooks.
/// Списъците се зареждат с use_resource — без суспендиране при опресняване.
#[component]
pub fn IntegrationsCards() -> Element {
    let mut tick = use_signal(|| 0i32);
    let mut error = use_signal(|| None::<String>);
    let mut notice = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);

    let mut key_name = use_signal(String::new);
    let mut created_key = use_signal(|| None::<String>);

    let mut wh_url = use_signal(String::new);
    let mut wh_secret = use_signal(String::new);
    let mut wh_events = use_signal(|| vec!["order.created".to_string()]);

    let keys = use_resource(move || {
        let token = crate::auth::sess_token();
        let _ = tick();
        async move { api_keys_list(token).await }
    });
    let hooks = use_resource(move || {
        let token = crate::auth::sess_token();
        let _ = tick();
        async move { webhooks_list(token).await }
    });

    rsx! {
        div { class: "card", style: "max-width: 720px; margin-top: 20px;",
            h2 { style: "margin-top: 0;", {i18n::t("admin.integrations.api_title")} }
            p { class: "hint", style: "margin-bottom: 14px;", {i18n::t("admin.integrations.api_hint")} }

            if let Some(err) = error().as_ref() {
                Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
            }
            if let Some(msg) = notice().as_ref() {
                Alert { message: msg.clone(), alert_type: Some("info".to_string()) }
            }
            if let Some(k) = created_key() {
                Alert { message: i18n::t("admin.integrations.api_created_once").to_string(), alert_type: Some("success".to_string()) }
                p { code { class: "small", "{k}" } }
            }

            div { class: "form-grid",
                div { class: "form-group",
                    label { class: "label", {i18n::t("admin.integrations.api_name")} }
                    input {
                        class: "input",
                        value: "{key_name}",
                        oninput: move |e| key_name.set(e.value()),
                    }
                }
                div { class: "form-group", style: "display: flex; align-items: flex-end;",
                    button {
                        class: "btn btn-primary",
                        disabled: busy(),
                        onclick: move |_| {
                            let name = key_name();
                            if name.trim().is_empty() {
                                error.set(Some(i18n::t("err.validation").to_string()));
                                return;
                            }
                            let token = crate::auth::sess_token();
                            busy.set(true);
                            spawn(async move {
                                match api_key_create(token, name).await {
                                    Ok(full_key) => {
                                        created_key.set(Some(full_key));
                                        error.set(None);
                                        key_name.set(String::new());
                                        tick += 1;
                                    }
                                    Err(e) => error.set(Some(tr(&e.to_string()))),
                                }
                                busy.set(false);
                            });
                        },
                        {i18n::t("admin.integrations.api_create")}
                    }
                }
            }

            match &*keys.read() {
                None => rsx! { LoadingSpinner {} },
                Some(Err(e)) => rsx! {
                    Alert { message: tr(&e.to_string()), alert_type: Some("danger".to_string()) }
                },
                Some(Ok(list)) => rsx! {
                    div { class: "card table-wrap", style: "margin-top: 12px;",
                        table { class: "table",
                            thead { tr {
                                th { {i18n::t("admin.integrations.api_name")} }
                                th { {i18n::t("admin.integrations.api_prefix")} }
                                th { {i18n::t("admin.integrations.api_last_used")} }
                                th { {i18n::t("orders.status")} }
                                th { "" }
                            } }
                            tbody {
                                for k in list.iter() {
                                    {
                                        let id = k.id.clone();
                                        rsx! {
                                            tr {
                                                td { "{k.name}" }
                                                td { code { class: "small", "{k.key_prefix}…" } }
                                                td { class: "muted small",
                                                    {k.last_used_at
                                                        .as_deref()
                                                        .map(|d| d[..10.min(d.len())].to_string())
                                                        .unwrap_or_else(|| i18n::t("admin.integrations.api_never").to_string())}
                                                }
                                                td {
                                                    span { class: if k.active { "badge badge-success" } else { "badge badge-danger" },
                                                        {if k.active { i18n::t("admin.integrations.api_active") } else { i18n::t("admin.integrations.api_revoked") }}
                                                    }
                                                }
                                                td {
                                                    if k.active {
                                                        button {
                                                            class: "btn btn-ghost btn-sm",
                                                            disabled: busy(),
                                                            onclick: move |_| {
                                                                let id = id.clone();
                                                                let token = crate::auth::sess_token();
                                                                busy.set(true);
                                                                spawn(async move {
                                                                    match api_key_revoke(token, id).await {
                                                                        Ok(_) => {
                                                                            notice.set(Some(i18n::t("admin.integrations.api_revoked_notice").to_string()));
                                                                            error.set(None);
                                                                            tick += 1;
                                                                        }
                                                                        Err(e) => error.set(Some(tr(&e.to_string()))),
                                                                    }
                                                                    busy.set(false);
                                                                });
                                                            },
                                                            {i18n::t("admin.integrations.api_revoke")}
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
                },
            }
        }

        div { class: "card", style: "max-width: 720px; margin-top: 20px;",
            h2 { style: "margin-top: 0;", {i18n::t("admin.integrations.wh_title")} }
            p { class: "hint", style: "margin-bottom: 14px;", {i18n::t("admin.integrations.wh_hint")} }

            div { class: "form-group",
                label { class: "label", {i18n::t("admin.integrations.wh_url")} }
                input {
                    class: "input",
                    value: "{wh_url}",
                    oninput: move |e| wh_url.set(e.value()),
                }
            }
            div { class: "form-group",
                label { class: "label", {i18n::t("admin.integrations.wh_secret")} }
                input {
                    class: "input",
                    value: "{wh_secret}",
                    oninput: move |e| wh_secret.set(e.value()),
                }
            }
            div { class: "form-group",
                label { class: "label", {i18n::t("admin.integrations.wh_events")} }
                div { style: "display: flex; flex-direction: column; gap: 4px;",
                    for ev in WEBHOOK_EVENTS.iter() {
                        {
                            let ev_name = ev.to_string();
                            let checked = wh_events().contains(&ev_name);
                            rsx! {
                                label { style: "display: flex; gap: 8px; align-items: center;",
                                    input {
                                        r#type: "checkbox",
                                        checked,
                                        onchange: move |_| {
                                            let mut list = wh_events();
                                            if let Some(pos) = list.iter().position(|e| e == &ev_name) {
                                                list.remove(pos);
                                            } else {
                                                list.push(ev_name.clone());
                                            }
                                            wh_events.set(list);
                                        },
                                    }
                                    "{ev_name}"
                                }
                            }
                        }
                    }
                }
            }
            button {
                class: "btn btn-primary",
                disabled: busy(),
                onclick: move |_| {
                    let url = wh_url();
                    let secret = wh_secret();
                    let events = wh_events();
                    let token = crate::auth::sess_token();
                    busy.set(true);
                    spawn(async move {
                        match webhook_save(token, None, url, secret, events).await {
                            Ok(_) => {
                                notice.set(Some(i18n::t("admin.integrations.wh_saved").to_string()));
                                error.set(None);
                                wh_url.set(String::new());
                                wh_secret.set(String::new());
                                tick += 1;
                            }
                            Err(e) => error.set(Some(tr(&e.to_string()))),
                        }
                        busy.set(false);
                    });
                },
                {i18n::t("common.save")}
            }

            match &*hooks.read() {
                None => rsx! { LoadingSpinner {} },
                Some(Err(e)) => rsx! {
                    Alert { message: tr(&e.to_string()), alert_type: Some("danger".to_string()) }
                },
                Some(Ok(list)) => {
                    let rows: Vec<WebhookRow> = list.clone();
                    rsx! {
                        div { class: "card table-wrap", style: "margin-top: 12px;",
                            table { class: "table",
                                thead { tr {
                                    th { {i18n::t("admin.integrations.wh_url")} }
                                    th { {i18n::t("admin.integrations.wh_events")} }
                                    th { "" }
                                } }
                                tbody {
                                    for h in rows.iter() {
                                        {
                                            let id = h.id.clone();
                                            let test_id = h.id.clone();
                                            let ev_joined = h.events.join(", ");
                                            rsx! {
                                                tr {
                                                    td { "{h.url}" }
                                                    td { class: "muted small", "{ev_joined}" }
                                                    td {
                                                        button {
                                                            class: "btn btn-ghost btn-sm",
                                                            disabled: busy(),
                                                            onclick: move |_| {
                                                                let test_id = test_id.clone();
                                                                let token = crate::auth::sess_token();
                                                                busy.set(true);
                                                                spawn(async move {
                                                                    match webhook_test(token, test_id).await {
                                                                        Ok(_) => {
                                                                            notice.set(Some(i18n::t("admin.integrations.wh_test_sent").to_string()));
                                                                            error.set(None);
                                                                        }
                                                                        Err(e) => error.set(Some(tr(&e.to_string()))),
                                                                    }
                                                                    busy.set(false);
                                                                });
                                                            },
                                                            {i18n::t("admin.integrations.wh_test")}
                                                        }
                                                        button {
                                                            class: "btn btn-ghost btn-sm",
                                                            disabled: busy(),
                                                            onclick: move |_| {
                                                                let id = id.clone();
                                                                let token = crate::auth::sess_token();
                                                                busy.set(true);
                                                                spawn(async move {
                                                                    match webhook_delete(token, id).await {
                                                                        Ok(_) => {
                                                                            notice.set(Some(i18n::t("admin.integrations.wh_deleted").to_string()));
                                                                            error.set(None);
                                                                            tick += 1;
                                                                        }
                                                                        Err(e) => error.set(Some(tr(&e.to_string()))),
                                                                    }
                                                                    busy.set(false);
                                                                });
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
                },
            }
        }
    }
}

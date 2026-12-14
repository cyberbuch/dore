use crate::components::common::{Alert, Button, LoadingSpinner};
use crate::i18n::{self, tr};
use crate::models::{Preference, ALL_EVENTS, CHANNEL_EMAIL, CHANNEL_LOG, CHANNEL_SMS};
use crate::pages::notification_api::{list_preferences, save_preferences};
use dioxus::prelude::*;

#[component]
pub fn NotificationSettings() -> Element {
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

    let mut tick = use_signal(|| 0i32);
    let mut edits = use_signal(|| Vec::<Preference>::new());
    let mut busy = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let mut saved = use_signal(|| false);

    let prefs = use_server_future(move || {
        let token = crate::auth::sess_token();
        let _ = tick();
        async move { list_preferences(token).await }
    })?;

    let mut list = match &*prefs.read() {
        Some(Ok(v)) => v.clone(),
        Some(Err(e)) => {
            return rsx! {
                div { class: "page-head", h1 { {i18n::t("notifications.title")} } }
                Alert { message: tr(&e.to_string()), alert_type: Some("danger".to_string()) }
            }
        }
        None => Vec::new(),
    };

    // Прилагаме локалните редакции върху заредените предпочитания.
    for e in edits().iter() {
        if let Some(p) = list
            .iter_mut()
            .find(|p| p.event_type == e.event_type && p.channel == e.channel)
        {
            p.enabled = e.enabled;
        }
    }

    let loaded = matches!(&*prefs.read(), Some(Ok(_)));

    rsx! {
        div { class: "page-head", h1 { {i18n::t("notifications.title")} } }
        p { class: "hint", style: "margin-bottom: 18px;", {i18n::t("notifications.hint")} }

        if let Some(err) = error().as_ref() {
            Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
        }
        if saved() {
            Alert { message: i18n::t("notifications.saved").to_string(), alert_type: Some("success".to_string()) }
        }

        if !loaded {
            LoadingSpinner {}
        } else {
            div { class: "card", style: "max-width: 640px;",
                div { class: "table-wrap",
                    table { class: "table",
                        thead { tr {
                            th { {i18n::t("notifications.event")} }
                            th { {i18n::t("notifications.email")} }
                            th { {i18n::t("notifications.log")} }
                            th { {i18n::t("notifications.sms")} }
                        } }
                        tbody {
                            for (event, label_key) in ALL_EVENTS.iter() {
                                {
                                    let email = list.iter().find(|p| p.event_type == *event && p.channel == CHANNEL_EMAIL).cloned();
                                    let log = list.iter().find(|p| p.event_type == *event && p.channel == CHANNEL_LOG).cloned();
                                    let sms = list.iter().find(|p| p.event_type == *event && p.channel == CHANNEL_SMS).cloned();
                                    rsx! {
                                        tr {
                                            td { {i18n::t(label_key)} }
                                            td {
                                                PreferenceToggle {
                                                    event: (*event).to_string(),
                                                    channel: CHANNEL_EMAIL.to_string(),
                                                    enabled: email.map(|p| p.enabled).unwrap_or(true),
                                                    edits: edits,
                                                    saved,
                                                }
                                            }
                                            td {
                                                PreferenceToggle {
                                                    event: (*event).to_string(),
                                                    channel: CHANNEL_LOG.to_string(),
                                                    enabled: log.map(|p| p.enabled).unwrap_or(true),
                                                    edits: edits,
                                                    saved,
                                                }
                                            }
                                            td {
                                                PreferenceToggle {
                                                    event: (*event).to_string(),
                                                    channel: CHANNEL_SMS.to_string(),
                                                    enabled: sms.map(|p| p.enabled).unwrap_or(true),
                                                    edits: edits,
                                                    saved,
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                div { style: "margin-top: 16px;",
                    Button {
                        text: if busy() { i18n::t("common.loading") } else { i18n::t("common.save") },
                        disabled: Some(busy()),
                        onclick: move |_| {
                            let token = crate::auth::sess_token();
                            let prefs = list.clone();
                            busy.set(true);
                            error.set(None);
                            saved.set(false);
                            spawn(async move {
                                match save_preferences(token, prefs).await {
                                    Ok(()) => { busy.set(false); saved.set(true); edits.set(Vec::new()); }
                                    Err(e) => { busy.set(false); error.set(Some(tr(&e.to_string()))); }
                                }
                            });
                        },
                    }
                }
            }
        }
    }
}

#[component]
fn PreferenceToggle(
    event: String,
    channel: String,
    enabled: bool,
    edits: Signal<Vec<Preference>>,
    saved: Signal<bool>,
) -> Element {
    let ev = event.clone();
    let ch = channel.clone();
    rsx! {
        input {
            r#type: "checkbox",
            checked: enabled,
            onchange: move |_| {
                let mut list = edits.peek().clone();
                let now = !enabled;
                if let Some(p) = list
                    .iter_mut()
                    .find(|p| p.event_type == ev && p.channel == ch)
                {
                    p.enabled = now;
                } else {
                    list.push(Preference {
                        event_type: ev.clone(),
                        channel: ch.clone(),
                        enabled: now,
                        ..Default::default()
                    });
                }
                *edits.write() = list;
                saved.set(false);
            },
        }
    }
}

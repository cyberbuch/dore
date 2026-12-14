use crate::components::common::{Alert, Button, ConfirmModal, Modal};
use crate::pages::catalog_api::list_categories;
use crate::i18n::{self, tr};
use crate::models::{Category, ROLE_ADMIN};
use crate::pages::admin::nav::AdminNav;
use crate::pages::admin_api::{delete_category, save_category};
use dioxus::prelude::*;

#[component]
pub fn AdminCategories() -> Element {
    i18n::subscribe();
    crate::auth::subscribe_user();

    let user = crate::auth::CURRENT_USER.peek().clone();
    if !user.as_ref().map(|u| crate::models::has_perm(&u.role, "catalog")).unwrap_or(false) {
        return rsx! { div { class: "empty-state", h2 { {i18n::t("err.forbidden")} } } };
    }

    let mut tick = use_signal(|| 0i32);
    let mut editing = use_signal(|| None::<Category>);
    let mut modal_open = use_signal(|| false);
    let mut delete_id = use_signal(|| None::<String>);
    let mut error = use_signal(|| None::<String>);

    let mut f_name = use_signal(String::new);
    let mut f_slug = use_signal(String::new);
    let mut f_desc = use_signal(String::new);

    let categories = use_server_future(move || {
        let _ = tick();
        async move { list_categories().await }
    })?;

    let rows = match &*categories.read() {
        None => rsx! { crate::components::common::LoadingSpinner {} },
        Some(Err(e)) => rsx! { Alert { message: tr(&e.to_string()), alert_type: Some("danger".to_string()) } },
        Some(Ok(list)) => {
            let items = list.clone();
            rsx! {
                div { class: "card table-wrap",
                    table { class: "table",
                        thead { tr {
                            th { {i18n::t("admin.categories.name")} }
                            th { {i18n::t("admin.categories.slug")} }
                            th { {i18n::t("admin.products.description")} }
                            th { "" }
                        } }
                        tbody {
                            for c in items.iter() {
                                tr {
                                    td { "{c.name}" }
                                    td { class: "muted", "{c.slug}" }
                                    td { class: "muted", "{c.description}" }
                                    td {
                                        div { style: "display: flex; gap: 6px; justify-content: flex-end;",
                                            button {
                                                class: "btn btn-ghost btn-sm",
                                                onclick: {
                                                    let c = c.clone();
                                                    move |_| {
                                                        f_name.set(c.name.clone());
                                                        f_slug.set(c.slug.clone());
                                                        f_desc.set(c.description.clone());
                                                        editing.set(Some(c.clone()));
                                                        modal_open.set(true);
                                                    }
                                                },
                                                {i18n::t("common.edit")}
                                            }
                                            button {
                                                class: "btn btn-danger btn-sm",
                                                onclick: {
                                                    let id = c.id.clone();
                                                    move |_| { delete_id.set(Some(id.clone())); }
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
    };

    rsx! {
        AdminNav {}
        div { class: "page-head", h1 { {i18n::t("admin.categories.title")} } }

        if let Some(err) = error().as_ref() {
            Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
        }

        div { class: "toolbar",
            button {
                class: "btn btn-primary",
                onclick: move |_| {
                    f_name.set(String::new()); f_slug.set(String::new()); f_desc.set(String::new());
                    editing.set(None); modal_open.set(true);
                },
                {i18n::t("admin.new")}
            }
        }

        {rows}

        Modal {
            is_open: modal_open(),
            title: if editing().is_some() { i18n::t("admin.categories.edit_title") } else { i18n::t("admin.categories.new_title") },
            on_close: move |_| modal_open.set(false),
            admin_field { label: i18n::t("admin.categories.name"), value: f_name }
            admin_field { label: i18n::t("admin.categories.slug"), value: f_slug }
            admin_field { label: i18n::t("admin.products.description"), value: f_desc }
            div { style: "display: flex; gap: 10px; justify-content: flex-end; margin-top: 8px;",
                Button {
                    text: i18n::t("common.save").to_string(),
                    onclick: move |_| {
                        let eid = editing().as_ref().map(|c| c.id.clone());
                        let token = crate::auth::sess_token();
                        spawn(async move {
                            match save_category(token, eid, f_name(), f_slug(), f_desc()).await {
                                Ok(_) => { modal_open.set(false); editing.set(None); tick += 1; }
                                Err(e) => error.set(Some(tr(&e.to_string()))),
                            }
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

        if let Some(id) = delete_id() {
            ConfirmModal {
                is_open: true,
                title: i18n::t("admin.categories.delete_title"),
                message: i18n::t("admin.categories.delete_text"),
                confirm_label: i18n::t("common.delete"),
                cancel_label: i18n::t("common.cancel"),
                on_confirm: move |_| {
                    let id = id.clone();
                    let token = crate::auth::sess_token();
                    spawn(async move {
                        match delete_category(token, id).await {
                            Ok(()) => { delete_id.set(None); tick += 1; }
                            Err(e) => error.set(Some(tr(&e.to_string()))),
                        }
                    });
                },
                on_cancel: move |_| delete_id.set(None),
            }
        }
    }
}

#[component]
fn admin_field(label: String, value: Signal<String>) -> Element {
    rsx! {
        div { class: "form-group",
            label { class: "label", "{label}" }
            input { class: "input", value: "{value}", oninput: move |e| value.set(e.value()) }
        }
    }
}

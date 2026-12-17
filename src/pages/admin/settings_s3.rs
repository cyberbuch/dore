use crate::components::common::{Alert, Button, LoadingSpinner};
use crate::i18n::{self, tr};
use crate::pages::backup_api::{
    backup_to_s3, get_backup_s3_settings, save_backup_s3_settings, BackupS3Settings,
};
use dioxus::prelude::*;

#[component]
fn s3_field(label: String, value: Signal<String>, placeholder: String) -> Element {
    rsx! {
        div { class: "form-group",
            label { class: "label", "{label}" }
            input {
                class: "input",
                value: "{value}",
                placeholder: "{placeholder}",
                oninput: move |e| value.set(e.value()),
            }
        }
    }
}

/// Таб „S3 архивиране“: настройки на S3-съвместимо хранилище за JSON дъмп
/// на базата и бутон „Направи backup сега“.
#[component]
pub fn S3BackupCard() -> Element {
    i18n::subscribe();
    let mut loaded = use_signal(|| false);
    let mut f_endpoint = use_signal(String::new);
    let mut f_region = use_signal(|| "us-east-1".to_string());
    let mut f_bucket = use_signal(String::new);
    let mut f_access = use_signal(String::new);
    let mut f_secret = use_signal(String::new);
    let mut f_prefix = use_signal(|| "backups/".to_string());
    let mut busy = use_signal(|| false);
    let mut run_busy = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let mut saved = use_signal(|| false);
    let mut result = use_signal(|| None::<String>);

    use_effect(move || {
        if loaded() {
            return;
        }
        let token = crate::auth::sess_token();
        spawn(async move {
            if let Ok(s) = get_backup_s3_settings(token).await {
                f_endpoint.set(s.endpoint);
                f_region.set(s.region);
                f_bucket.set(s.bucket);
                f_access.set(s.access_key_id);
                f_secret.set(s.secret_access_key);
                f_prefix.set(s.prefix);
                loaded.set(true);
            }
        });
    });

    rsx! {
        div { class: "card", style: "max-width: 720px; margin-top: 20px;",
            h2 { style: "margin-top: 0;", {i18n::t("admin.s3.title")} }
            p { class: "hint", style: "margin-bottom: 14px;", {i18n::t("admin.s3.hint")} }

            if let Some(err) = error().as_ref() {
                Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
            }
            if saved() {
                Alert { message: i18n::t("admin.settings.saved").to_string(), alert_type: Some("success".to_string()) }
            }
            if let Some(url) = result().as_ref() {
                Alert { message: format!("{}: {}", i18n::t("admin.s3.done"), url), alert_type: Some("success".to_string()) }
            }

            if !loaded() {
                LoadingSpinner {}
            } else {
                s3_field {
                    label: i18n::t("admin.s3.endpoint"),
                    value: f_endpoint,
                    placeholder: "https://s3.eu-central-1.amazonaws.com",
                }
                div { style: "display: flex; gap: 12px; flex-wrap: wrap;",
                    div { style: "flex: 1; min-width: 160px;",
                        s3_field { label: i18n::t("admin.s3.region"), value: f_region, placeholder: "us-east-1" }
                    }
                    div { style: "flex: 1; min-width: 200px;",
                        s3_field { label: i18n::t("admin.s3.bucket"), value: f_bucket, placeholder: "doshop-backups" }
                    }
                }
                s3_field {
                    label: i18n::t("admin.s3.access_key"),
                    value: f_access,
                    placeholder: "AKIA...",
                }
                div { class: "form-group",
                    label { class: "label", {i18n::t("admin.s3.secret_key")} }
                    input {
                        r#type: "password",
                        class: "input",
                        value: "{f_secret}",
                        oninput: move |e| f_secret.set(e.value()),
                    }
                }
                s3_field { label: i18n::t("admin.s3.prefix"), value: f_prefix, placeholder: "backups/" }

                div { style: "display: flex; gap: 10px; flex-wrap: wrap;",
                    Button {
                        text: if busy() { i18n::t("common.loading") } else { i18n::t("common.save") },
                        disabled: Some(busy()),
                        onclick: move |_| {
                            let token = crate::auth::sess_token();
                            let s = BackupS3Settings {
                                endpoint: f_endpoint().trim().to_string(),
                                region: f_region().trim().to_string(),
                                bucket: f_bucket().trim().to_string(),
                                access_key_id: f_access().trim().to_string(),
                                secret_access_key: f_secret().trim().to_string(),
                                prefix: f_prefix().trim().to_string(),
                            };
                            busy.set(true);
                            error.set(None);
                            saved.set(false);
                            result.set(None);
                            spawn(async move {
                                match save_backup_s3_settings(token, s).await {
                                    Ok(()) => { busy.set(false); saved.set(true); }
                                    Err(e) => { busy.set(false); error.set(Some(tr(&e.to_string()))); }
                                }
                            });
                        },
                    }
                    Button {
                        text: if run_busy() { i18n::t("common.loading") } else { i18n::t("admin.s3.run") },
                        variant: Some("secondary".to_string()),
                        disabled: Some(run_busy()),
                        onclick: move |_| {
                            let token = crate::auth::sess_token();
                            run_busy.set(true);
                            error.set(None);
                            result.set(None);
                            spawn(async move {
                                match backup_to_s3(token).await {
                                    Ok(url) => { run_busy.set(false); result.set(Some(url)); }
                                    Err(e) => { run_busy.set(false); error.set(Some(tr(&e.to_string()))); }
                                }
                            });
                        },
                    }
                }
            }
        }
    }
}

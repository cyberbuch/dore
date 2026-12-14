use crate::components::common::{Alert, Button};
use crate::i18n::{self, tr};
use crate::pages::backup_api::backup_to_r2;
use dioxus::prelude::*;

/// Карта „Резервни копия“: backup в R2 + локалните скриптове.
#[component]
pub fn BackupCard() -> Element {
    i18n::subscribe();

    let mut busy = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let mut result = use_signal(|| None::<String>);

    rsx! {
        div { class: "card", style: "max-width: 720px; margin-top: 20px;",
            h2 { style: "margin-top: 0;", {i18n::t("admin.backup.title")} }
            p { class: "hint", style: "margin-bottom: 14px;", {i18n::t("admin.backup.hint")} }

            if let Some(err) = error().as_ref() {
                Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
            }
            if let Some(url) = result().as_ref() {
                Alert { message: format!("{}: {}", i18n::t("admin.backup.done"), url), alert_type: Some("success".to_string()) }
            }

            div { style: "display: flex; gap: 10px;",
                Button {
                    text: if busy() { i18n::t("common.loading") } else { i18n::t("admin.backup.run") },
                    disabled: Some(busy()),
                    onclick: move |_| {
                        let token = crate::auth::sess_token();
                        busy.set(true);
                        error.set(None);
                        result.set(None);
                        spawn(async move {
                            match backup_to_r2(token).await {
                                Ok(url) => { busy.set(false); result.set(Some(url)); }
                                Err(e) => { busy.set(false); error.set(Some(tr(&e.to_string()))); }
                            }
                        });
                    },
                }
            }
            p { class: "muted small", style: "margin-top: 12px;",
                {i18n::t("admin.backup.scripts")}
            }
        }
    }
}

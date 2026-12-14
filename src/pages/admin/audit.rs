use crate::components::catalog::Pagination;
use crate::components::common::{Alert, LoadingSpinner};
use crate::i18n::{self, tr};
use crate::models::ROLE_ADMIN;
use crate::pages::admin::nav::AdminNav;
use crate::pages::audit_api::admin_actions_list;
use dioxus::prelude::*;

/// Audit log на действията в админката (ROADMAP 2.5) — само за админ.
#[component]
pub fn AdminAudit() -> Element {
    i18n::subscribe();
    crate::auth::subscribe_user();

    let user = crate::auth::CURRENT_USER.peek().clone();
    if user.as_ref().map(|u| u.role.as_str()) != Some(ROLE_ADMIN) {
        return rsx! { div { class: "empty-state", h2 { {i18n::t("err.forbidden")} } } };
    }

    let mut tick = use_signal(|| 0i32);
    let mut page = use_signal(|| 1i64);

    let current_page = page();
    let actions = use_server_future(move || {
        let token = crate::auth::sess_token();
        let _ = tick();
        async move { admin_actions_list(token, current_page).await }
    })?;

    rsx! {
        AdminNav {}
        div { class: "page-head", h1 { {i18n::t("admin.audit.title")} } }
        p { class: "hint", {i18n::t("admin.audit.hint")} }

        match &*actions.read() {
            None => rsx! { LoadingSpinner {} },
            Some(Err(e)) => rsx! {
                Alert { message: tr(&e.to_string()), alert_type: Some("danger".to_string()) }
            },
            Some(Ok(list)) => {
                let total_pages = list.pagination.total_pages;
                let rows = list.items.clone();
                rsx! {
                    div { class: "card table-wrap",
                        table { class: "table",
                            thead { tr {
                                th { {i18n::t("orders.date")} }
                                th { {i18n::t("admin.customers.email")} }
                                th { {i18n::t("admin.audit.action")} }
                                th { {i18n::t("admin.audit.target")} }
                                th { {i18n::t("admin.audit.details")} }
                            } }
                            tbody {
                                for a in rows.iter() {
                                    tr {
                                        td { class: "muted small",
                                            "{a.created_at.as_deref().map(|d| &d[..19.min(d.len())]).unwrap_or_default()}"
                                        }
                                        td { "{a.user_email}" }
                                        td { code { class: "small", "{a.action}" } }
                                        td { class: "small", "{a.target}" }
                                        td { class: "small", "{a.details}" }
                                    }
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

use crate::components::catalog::{Pagination, StarRating};
use crate::components::common::{Alert, ConfirmModal};
use crate::i18n::{self, tr};
use crate::models::ROLE_ADMIN;
use crate::pages::admin::nav::AdminNav;
use crate::pages::review_api::{
    admin_list_reviews, admin_set_review_approved, delete_review, AdminReviewRow,
};
use dioxus::prelude::*;

#[component]
pub fn AdminReviews() -> Element {
    i18n::subscribe();
    crate::auth::subscribe_user();

    let user = crate::auth::CURRENT_USER.peek().clone();
    if !user.as_ref().map(|u| crate::models::has_perm(&u.role, "content")).unwrap_or(false) {
        return rsx! { div { class: "empty-state", h2 { {i18n::t("err.forbidden")} } } };
    }

    let mut tick = use_signal(|| 0i32);
    let mut page = use_signal(|| 1i64);
    let mut filter = use_signal(|| "pending".to_string());
    let mut error = use_signal(|| None::<String>);
    let mut delete_id = use_signal(|| None::<String>);

    let reviews = use_server_future(move || {
        let token = crate::auth::sess_token();
        let _ = tick();
        let f = filter();
        let p = page();
        async move {
            admin_list_reviews(token, Some(f), p, 20).await
        }
    })?;

    rsx! {
        div { class: "page-head", h1 { {i18n::t("admin.reviews.title")} } }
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
                option { value: "pending", {i18n::t("admin.reviews.filter_pending")} }
                option { value: "approved", {i18n::t("admin.reviews.filter_approved")} }
                option { value: "all", {i18n::t("admin.reviews.filter_all")} }
            }
        }

        {
            let body = match &*reviews.read() {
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
                                    th { {i18n::t("admin.reviews.product")} }
                                    th { {i18n::t("admin.reviews.author")} }
                                    th { {i18n::t("admin.reviews.rating")} }
                                    th { {i18n::t("admin.reviews.comment")} }
                                    th { {i18n::t("admin.reviews.status")} }
                                    th { "" }
                                } }
                                tbody {
                                    for r in items.iter() {
                                        ReviewRow {
                                            key: "{r.review.id}",
                                            row: r.clone(),
                                            on_approve: move |(id, ap)| {
                                                let token = crate::auth::sess_token();
                                                spawn(async move {
                                                    match admin_set_review_approved(token, id, ap).await {
                                                        Ok(()) => tick += 1,
                                                        Err(e) => error.set(Some(tr(&e.to_string()))),
                                                    }
                                                });
                                            },
                                            on_delete: move |id| delete_id.set(Some(id)),
                                        }
                                    }
                                }
                            }
                        }
                        Pagination { page, total_pages: pag.total_pages }
                    }
                }
            };
            body
        }

        if let Some(id) = delete_id() {
            ConfirmModal {
                is_open: true,
                title: i18n::t("admin.reviews.delete_title"),
                message: i18n::t("admin.reviews.delete_text"),
                confirm_label: i18n::t("common.delete").to_string(),
                cancel_label: i18n::t("common.cancel").to_string(),
                on_confirm: move |_| {
                    let id = id.clone();
                    let token = crate::auth::sess_token();
                    spawn(async move {
                        match delete_review(token, id).await {
                            Ok(()) => { delete_id.set(None); tick += 1; }
                            Err(e) => { delete_id.set(None); error.set(Some(tr(&e.to_string()))); }
                        }
                    });
                },
                on_cancel: move |_| delete_id.set(None),
            }
        }
    }
}

#[component]
fn ReviewRow(
    row: AdminReviewRow,
    on_approve: EventHandler<(String, bool)>,
    on_delete: EventHandler<String>,
) -> Element {
    i18n::subscribe();
    let r = row.review.clone();
    let rid_a = r.id.clone();
    let rid_b = r.id.clone();
    let rid_c = r.id.clone();
    rsx! {
        tr {
            td {
                Link { to: "/products/{row.product_code}", class: "small", "{row.product_name}" }
                div { class: "muted small", "{row.product_code}" }
            }
            td {
                "{r.author.clone().unwrap_or_default()}"
                div { class: "muted small", "{row.user_email}" }
                if r.verified {
                    span { class: "badge badge-success", {i18n::t("reviews.verified")} }
                }
            }
            td { StarRating { rating: r.rating as f64, size: 14 } }
            td { class: "small", style: "max-width: 360px;", "{r.comment}" }
            td {
                if r.approved {
                    span { class: "badge badge-success", {i18n::t("admin.reviews.approved")} }
                } else {
                    span { class: "badge badge-warning", {i18n::t("admin.reviews.pending")} }
                }
            }
            td {
                div { style: "display: flex; gap: 6px; justify-content: flex-end;",
                    if r.approved {
                        button {
                            class: "btn btn-ghost btn-sm",
                            onclick: move |_| on_approve.call((rid_a.clone(), false)),
                            {i18n::t("admin.reviews.unapprove")}
                        }
                    } else {
                        button {
                            class: "btn btn-secondary btn-sm",
                            onclick: move |_| on_approve.call((rid_b.clone(), true)),
                            {i18n::t("admin.reviews.approve")}
                        }
                    }
                    button {
                        class: "btn btn-danger btn-sm",
                        onclick: move |_| on_delete.call(rid_c.clone()),
                        {i18n::t("common.delete")}
                    }
                }
            }
        }
    }
}

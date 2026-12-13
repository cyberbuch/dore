use crate::components::catalog::{Pagination, StarRating};
use crate::components::common::{Alert, Button};
use crate::i18n::{self, tr};
use crate::pages::review_api::{create_review, delete_review, list_reviews, update_review};
use dioxus::prelude::*;

#[component]
pub fn ReviewsSection(product_id: String) -> Element {
    i18n::subscribe();
    crate::auth::subscribe_user();

    let mut page = use_signal(|| 1i64);
    let mut tick = use_signal(|| 0i32);

    let pid_for_fetch = product_id.clone();
    let current_page = page();
    let reviews = use_server_future(move || {
        let pid = pid_for_fetch.clone();
        let _ = tick();
        async move { list_reviews(pid, current_page, 5).await }
    })?;

    let mut rating = use_signal(|| 5i64);
    let mut comment = use_signal(String::new);
    let mut editing_id = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);

    let current_uid = crate::auth::CURRENT_USER.peek().clone().and_then(|u| u.id);
    let authed = current_uid.is_some();

    let list = match &*reviews.read() {
        None => rsx! { crate::components::common::LoadingSpinner {} },
        Some(Err(e)) => rsx! {
            Alert { message: tr(&e.to_string()), alert_type: Some("danger".to_string()) }
        },
        Some(Ok(data)) => {
            let items = data.items.clone();
            let total_pages = data.pagination.total_pages;
            let my_id = current_uid.clone();
            rsx! {
                div { class: "reviews-list",
                    if items.is_empty() {
                        p { class: "muted", {i18n::t("reviews.empty")} }
                    }
                    for r in items.iter() {
                        div { class: "review-row",
                            div { class: "review-head",
                                strong { "{r.author.clone().unwrap_or_default()}" }
                                if r.verified {
                                    span { class: "badge badge-success", style: "margin-left: 6px;", {i18n::t("reviews.verified")} }
                                }
                                StarRating { rating: r.rating as f64, size: 14 }
                            }
                            if !r.comment.trim().is_empty() {
                                p { class: "review-comment", "{r.comment}" }
                            }
                            if my_id.as_deref() == Some(r.user_id.as_str()) {
                                div { class: "review-actions",
                                    button {
                                        class: "btn btn-ghost btn-sm",
                                        onclick: {
                                            let rid = r.id.clone();
                                            let rc = r.comment.clone();
                                            let rr = r.rating;
                                            move |_| {
                                                editing_id.set(Some(rid.clone()));
                                                comment.set(rc.clone());
                                                rating.set(rr);
                                            }
                                        },
                                        {i18n::t("common.edit")}
                                    }
                                    button {
                                        class: "btn btn-danger btn-sm",
                                        onclick: {
                                            let rid = r.id.clone();
                                            move |_| {
                                                let token = crate::auth::sess_token();
                                                let rid = rid.clone();
                                                spawn(async move {
                                                    let _ = delete_review(token, rid).await;
                                                    tick += 1;
                                                });
                                            }
                                        },
                                        {i18n::t("common.delete")}
                                    }
                                }
                            }
                        }
                    }
                }
                if total_pages > 1 {
                    Pagination { page: page, total_pages: total_pages }
                }
            }
        }
    };

    rsx! {
        h2 { class: "card-title", style: "margin-top: 26px;", {i18n::t("reviews.title")} }

        if let Some(err) = error().as_ref() {
            Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
        }

        {list}

        if authed {
            div { class: "panel", style: "margin-top: 16px;",
                h3 { {i18n::t(if editing_id().is_some() { "reviews.edit_title" } else { "reviews.write_title" })} }
                div { class: "form-group",
                    label { class: "label", {i18n::t("reviews.rating")} }
                    select {
                        class: "input",
                        style: "max-width: 140px;",
                        value: "{rating}",
                        onchange: move |e| {
                            if let Ok(v) = e.value().parse::<i64>() { rating.set(v); }
                        },
                        option { value: "1", "1" }
                        option { value: "2", "2" }
                        option { value: "3", "3" }
                        option { value: "4", "4" }
                        option { value: "5", "5" }
                    }
                }
                div { class: "form-group",
                    label { class: "label", {i18n::t("reviews.comment")} }
                    textarea {
                        class: "input",
                        rows: 3,
                        placeholder: i18n::t("reviews.comment_ph"),
                        value: "{comment}",
                        oninput: move |e| comment.set(e.value()),
                    }
                }
                div { style: "display: flex; gap: 10px;",
                    Button {
                        text: if busy() { i18n::t("common.loading") } else { i18n::t("reviews.submit") },
                        disabled: Some(busy()),
                        onclick: move |_| {
                            let is_edit = editing_id().is_some();
                            let rid = editing_id().as_ref().cloned().unwrap_or_default();
                            let pid = product_id.clone();
                            let r = rating();
                            let c = comment();
                            let token = crate::auth::sess_token();
                            busy.set(true);
                            spawn(async move {
                                let result = if is_edit {
                                    update_review(token, rid, r, c).await
                                } else {
                                    create_review(token, pid, r, c).await
                                };
                                busy.set(false);
                                match result {
                                    Ok(_) => { tick += 1; editing_id.set(None); comment.set(String::new()); rating.set(5); error.set(None); }
                                    Err(e) => error.set(Some(tr(&e.to_string()))),
                                }
                            });
                        },
                    }
                    if editing_id().is_some() {
                        Button {
                            text: i18n::t("common.cancel").to_string(),
                            variant: Some("secondary".to_string()),
                            onclick: move |_| { editing_id.set(None); comment.set(String::new()); rating.set(5); },
                        }
                    }
                }
            }
        }
    }
}

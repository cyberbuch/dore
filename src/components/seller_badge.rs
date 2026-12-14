use crate::i18n;
use crate::pages::seller_api::get_seller_public;
use dioxus::prelude::*;

/// Значка с името на продавача на страницата на продукта (marketplace).
#[component]
pub fn SellerBadge(seller_id: String) -> Element {
    i18n::subscribe();
    let info = use_resource(move || {
        let sid = seller_id.clone();
        async move { get_seller_public(sid).await.ok().flatten() }
    });
    let data = info.read().clone();
    match data.as_ref() {
        Some(Some(s)) => rsx! {
            div { class: "muted small", style: "margin-top: 4px;",
                {i18n::t("catalog.seller")} ": "
                span { class: "badge badge-info", "{s.name}" }
            }
        },
        _ => rsx! {},
    }
}

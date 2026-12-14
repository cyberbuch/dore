use crate::components::common::{Alert, Button};
use crate::i18n::{self, tr};
use crate::pages::fx_api::{
    fx_currencies, fx_markup, get_shop_fx, import_ecb_rates, save_shop_currency,
    save_shop_secondary,
};
use dioxus::prelude::*;

/// Карта „Валута на продажбата“ — ЕЦБ курсове на деня + надценка за риск.
#[component]
pub fn FxCard() -> Element {
    i18n::subscribe();

    let mut currency = use_signal(|| "EUR".to_string());
    let mut secondary = use_signal(String::new);
    let mut markup = use_signal(|| "0".to_string());
    let mut rate_info = use_signal(String::new);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let mut saved = use_signal(|| false);
    let mut import_msg = use_signal(|| None::<String>);

    let currencies = use_resource(move || {
        let token = crate::auth::sess_token();
        async move { fx_currencies(token).await }
    });

    // Зареждане на текущите настройки при монтиране.
    {
        use_effect(move || {
            let token = crate::auth::sess_token();
            spawn(async move {
                if let Ok(fx) = get_shop_fx().await {
                    currency.set(fx.currency.clone());
                    secondary.set(fx.secondary.clone());
                    rate_info.set(format!("{:.4}", fx.rate));
                }
                if let Ok(m) = fx_markup(token).await {
                    markup.set(format!("{}", m));
                }
            });
        });
    }

    rsx! {
        div { class: "card", style: "max-width: 720px; margin-top: 20px;",
            h2 { style: "margin-top: 0;", {i18n::t("admin.fx.title")} }
            p { class: "hint", style: "margin-bottom: 14px;", {i18n::t("admin.fx.hint")} }

            if let Some(err) = error().as_ref() {
                Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
            }
            if saved() {
                Alert { message: i18n::t("admin.settings.saved").to_string(), alert_type: Some("success".to_string()) }
            }
            if let Some(msg) = import_msg().as_ref() {
                Alert { message: msg.clone(), alert_type: Some("info".to_string()) }
            }

            div { class: "form-grid",
                div { class: "form-group",
                    label { class: "label", {i18n::t("admin.fx.secondary")} }
                    select {
                        class: "input",
                        value: "{secondary}",
                        onchange: move |e| secondary.set(e.value()),
                        option { value: "", {i18n::t("admin.fx.secondary_off")} }
                        for c in currencies.read().as_ref().and_then(|r| r.as_ref().ok()).map(|l| l.clone()).unwrap_or_default().iter() {
                            option { value: "{c}", "{c}" }
                        }
                    }
                    p { class: "hint", {i18n::t("admin.fx.secondary_hint")} }
                }
                div { class: "form-group",
                    label { class: "label", {i18n::t("admin.fx.currency")} }
                    select {
                        class: "input",
                        value: "{currency}",
                        onchange: move |e| currency.set(e.value()),
                        option { value: "EUR", "EUR" }
                        for c in currencies.read().as_ref().and_then(|r| r.as_ref().ok()).map(|l| l.clone()).unwrap_or_default().iter() {
                            option { value: "{c}", "{c}" }
                        }
                    }
                }
                div { class: "form-group",
                    label { class: "label", {i18n::t("admin.fx.markup")} }
                    input {
                        class: "input",
                        value: "{markup}",
                        oninput: move |e| markup.set(e.value()),
                    }
                }
            }
            p { class: "muted small", {i18n::t("admin.fx.rate_now")} ": " "{rate_info}" }

            div { style: "display: flex; gap: 10px; margin-top: 12px;",
                Button {
                    text: if busy() { i18n::t("common.loading") } else { i18n::t("common.save") },
                    disabled: Some(busy()),
                    onclick: move |_| {
                        let c = currency();
                        let m: f64 = markup().trim().parse().unwrap_or(0.0);
                        let token = crate::auth::sess_token();
                        busy.set(true);
                        error.set(None);
                        saved.set(false);
                        spawn(async move {
                            let sec = secondary();
                            let save_result = match save_shop_currency(token.clone(), c, m).await {
                                Ok(_) => save_shop_secondary(token, sec).await,
                                Err(e) => Err(e),
                            };
                            match save_result {
                                Ok(_) => { busy.set(false); saved.set(true); }
                                Err(e) => { busy.set(false); error.set(Some(tr(&e.to_string()))); }
                            }
                        });
                    },
                }
                Button {
                    text: i18n::t("admin.fx.import").to_string(),
                    variant: Some("secondary".to_string()),
                    disabled: Some(busy()),
                    onclick: move |_| {
                        let token = crate::auth::sess_token();
                        busy.set(true);
                        error.set(None);
                        spawn(async move {
                            match import_ecb_rates(token, None).await {
                                Ok(n) => {
                                    busy.set(false);
                                    import_msg.set(Some(format!("{}: {}", i18n::t("admin.fx.import_done"), n)));
                                    if let Ok(fx) = get_shop_fx().await {
                                        rate_info.set(format!("{:.4}", fx.rate));
                                    }
                                }
                                Err(e) => { busy.set(false); error.set(Some(tr(&e.to_string()))); }
                            }
                        });
                    },
                }
            }
        }
    }
}

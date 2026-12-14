use crate::components::common::{Alert, Button, LoadingSpinner};
use crate::i18n::{self, tr};
use crate::models::ROLE_ADMIN;
use crate::pages::admin::nav::AdminNav;
use crate::pages::admin_api::oss_report;
use crate::pages::nap_api::{generate_nap_file, NapFile};
use dioxus::prelude::*;

/// Предходният месец (задължението е за приключил период).
#[allow(unused_mut)]
fn default_period() -> (String, String) {
    let mut period = ("2026".to_string(), "11".to_string());
    #[cfg(feature = "web")]
    {
        let d = js_sys::Date::new_0();
        let year = d.get_full_year() as i64;
        let prev_month = d.get_month() as i64; // 0-based → предходният месец
        period = if prev_month == 0 {
            ((year - 1).to_string(), "12".to_string())
        } else {
            (year.to_string(), format!("{:02}", prev_month))
        };
    }
    period
}

const MONTHS: [&str; 12] = [
    "01", "02", "03", "04", "05", "06", "07", "08", "09", "10", "11", "12",
];

#[component]
pub fn AdminNap() -> Element {
    i18n::subscribe();
    crate::auth::subscribe_user();

    let user = crate::auth::CURRENT_USER.peek().clone();
    if !user.as_ref().map(|u| crate::models::has_perm(&u.role, "settings")).unwrap_or(false) {
        return rsx! { div { class: "empty-state", h2 { {i18n::t("err.forbidden")} } } };
    }

    let (def_year, def_month) = default_period();
    let mut year = use_signal(move || def_year);
    let mut month = use_signal(move || def_month);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let mut file = use_signal(|| None::<NapFile>);

    let mut oss_year = use_signal(|| {
        #[cfg(feature = "web")]
        {
            return js_sys::Date::new_0().get_full_year().to_string();
        }
        #[allow(unreachable_code)]
        "2026".to_string()
    });
    let mut oss_tick = use_signal(|| 0i32);

    let oss = use_server_future(move || {
        let token = crate::auth::sess_token();
        let y: i64 = oss_year().trim().parse().unwrap_or(0);
        let _ = oss_tick();
        async move { oss_report(token, y).await }
    })?;

    rsx! {
        AdminNav {}
        div { class: "page-head", h1 { {i18n::t("nap.title")} } }
        p { class: "hint", style: "margin-bottom: 16px;", {i18n::t("nap.hint")} }

        if let Some(err) = error().as_ref() {
            Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
        }

        div { class: "card", style: "margin-bottom: 18px;",
            div { class: "toolbar",
                div { class: "form-group", style: "margin: 0;",
                    label { class: "label", {i18n::t("nap.year")} }
                    input {
                        class: "input", style: "max-width: 110px;",
                        value: "{year}",
                        oninput: move |e| year.set(e.value()),
                    }
                }
                div { class: "form-group", style: "margin: 0;",
                    label { class: "label", {i18n::t("nap.month")} }
                    select {
                        class: "input", style: "max-width: 150px;",
                        value: "{month}",
                        onchange: move |e| month.set(e.value()),
                        for m in MONTHS.iter() {
                            option { value: "{m}", "{m}" }
                        }
                    }
                }
                div { style: "flex: 1;" }
                Button {
                    text: if busy() { i18n::t("common.loading") } else { i18n::t("nap.generate") },
                    disabled: Some(busy()),
                    onclick: move |_| {
                        let y: i64 = year().trim().parse().unwrap_or(0);
                        let m: i64 = month().trim().parse().unwrap_or(0);
                        let token = crate::auth::sess_token();
                        busy.set(true);
                        error.set(None);
                        spawn(async move {
                            match generate_nap_file(token, y, m).await {
                                Ok(f) => { busy.set(false); file.set(Some(f)); }
                                Err(e) => { busy.set(false); error.set(Some(tr(&e.to_string()))); }
                            }
                        });
                    },
                }
                if let Some(f) = file() {
                    {
                        let xml = f.xml.clone();
                        let fname = format!("nap-{}-{}.xml", year(), month());
                        rsx! {
                            Button {
                                text: i18n::t("nap.download").to_string(),
                                variant: Some("secondary".to_string()),
                                onclick: move |_| {
                                    crate::download::download_bytes(&fname, xml.as_bytes());
                                },
                            }
                        }
                    }
                }
            }
        }

        if let Some(f) = file() {
            div { class: "card",
                div { class: "toolbar",
                    strong { {i18n::t("nap.orders_found")} ": " }
                    span { "{f.order_count}" }
                }
                pre { class: "nap-preview", "{f.xml}" }
            }
        }

        div { class: "card",
            h2 { class: "card-title", {i18n::t("oss.report_title")} }
            p { class: "hint", {i18n::t("oss.report_hint")} }
            div { class: "toolbar",
                div { class: "form-group", style: "margin: 0;",
                    label { class: "label", {i18n::t("nap.year")} }
                    input {
                        class: "input",
                        style: "max-width: 120px;",
                        value: "{oss_year}",
                        oninput: move |e| oss_year.set(e.value()),
                    }
                }
                Button {
                    text: i18n::t("oss.report_show").to_string(),
                    variant: Some("secondary".to_string()),
                    onclick: move |_| oss_tick += 1,
                }
            }
            match &*oss.read() {
                None => rsx! { LoadingSpinner {} },
                Some(Err(e)) => rsx! {
                    Alert { message: tr(&e.to_string()), alert_type: Some("danger".to_string()) }
                },
                Some(Ok(rows)) => {
                    if rows.is_empty() {
                        rsx! { p { class: "muted", style: "margin-top: 12px;", {i18n::t("oss.report_empty")} } }
                    } else {
                        rsx! {
                        table { class: "table", style: "margin-top: 12px;",
                            thead { tr {
                                th { {i18n::t("oss.country")} }
                                th { {i18n::t("oss.orders")} }
                                th { {i18n::t("oss.net")} }
                                th { {i18n::t("oss.vat")} }
                                th { {i18n::t("oss.gross")} }
                            } }
                            tbody {
                                for r in rows.iter() {
                                    tr {
                                        td { "{r.country}" }
                                        td { "{r.orders}" }
                                        td { {i18n::money(crate::models::from_cents(r.net_cents))} }
                                        td { {i18n::money(crate::models::from_cents(r.vat_cents))} }
                                        td { {i18n::money(crate::models::from_cents(r.gross_cents))} }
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
}

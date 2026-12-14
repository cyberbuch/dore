use crate::components::common::{Alert, Modal};
use crate::i18n::{self, tr};
use crate::models::{ORDER_STATUS_CANCELLED, ORDER_STATUS_PAID, ORDER_STATUS_PAYMENT_FAILED, ORDER_STATUS_PENDING_PAYMENT};
use crate::pages::order_api::get_order;
use crate::pages::rma_api::{create_rma, list_my_rmas};
use crate::pages::pdf_api::order_document_pdf;
use dioxus::prelude::*;

fn status_class(status: &str) -> &'static str {
    match status {
        "new" | "pending_payment" => "badge-warning",
        "paid" | "done" => "badge-success",
        "in-progress" => "badge-info",
        ORDER_STATUS_PAYMENT_FAILED => "badge-danger",
        ORDER_STATUS_CANCELLED => "badge-danger",
        _ => "",
    }
}

#[component]
pub fn OrderDetail(id: String) -> Element {
    i18n::subscribe();
    crate::auth::subscribe_user();

    let mut route_id = use_signal(|| id.clone());
    use_effect(move || {
        route_id.set(id.clone());
    });

    let order = use_server_future(move || {
        let token = crate::auth::sess_token();
        let current = route_id();
        async move { get_order(token, current).await }
    })?;

    let mut inv_tick = use_signal(|| 0i32);
    let invoice = use_server_future(move || {
        let token = crate::auth::sess_token();
        let current = route_id();
        let _ = inv_tick();
        async move { crate::pages::invoice_api::get_invoice(token, current).await }
    })?;
    let mut inv_busy = use_signal(|| false);
    let mut inv_error = use_signal(|| None::<String>);
    let mut rma_tick = use_signal(|| 0i32);
    let mut rma_open = use_signal(|| false);
    let mut pdf_busy = use_signal(|| None::<String>);
    let mut rma_reason = use_signal(String::new);
    let mut rma_error = use_signal(|| None::<String>);
    let mut rma_busy = use_signal(|| false);

    let my_rmas = use_server_future(move || {
        let token = crate::auth::sess_token();
        let _ = rma_tick();
        async move { list_my_rmas(token, 1, 50).await }
    })?;

    let mut download_doc = move |kind: &'static str, filename: String| {
        pdf_busy.set(Some(kind.to_string()));
        let token = crate::auth::sess_token();
        let oid = route_id();
        spawn(async move {
            let res = order_document_pdf(token, oid, kind.to_string()).await;
            pdf_busy.set(None);
            if let Ok(b64) = res {
                use base64::Engine;
                if let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(b64.as_bytes()) {
                    crate::download::download_bytes(&filename, &bytes);
                }
            }
        });
    };

    rsx! {
        div { class: "page-head",
            Link { to: i18n::url("/products"), class: "back-link", "← " {i18n::t("orders.back_products")} }
        }

        match &*order.read() {
            None => rsx! { crate::components::common::LoadingSpinner {} },
            Some(Err(e)) => rsx! {
                Alert { message: tr(&e.to_string()), alert_type: Some("danger".to_string()) }
            },
            Some(Ok(None)) => rsx! {
                div { class: "empty-state",
                    h3 { {i18n::t("orders.not_found")} }
                    Link { to: i18n::url("/products"), class: "btn btn-primary", {i18n::t("orders.back_products")} }
                }
            },
            Some(Ok(Some(o))) => {
                let order_view = o.clone();
                let pending = order_view.status == ORDER_STATUS_PENDING_PAYMENT;
                rsx! {
                    if pending {
                        div { class: "alert alert-warning", {i18n::t("orders.pending_banner")} }
                    }
                    div { class: "card",
                        div { class: "order-head",
                            h1 { {i18n::t("orders.title")} " #" "{order_view.code}" }
                            span { class: "badge {status_class(&order_view.status)}",
                                {i18n::t(order_view.status_key())}
                            }
                        }
                        p { class: "muted small",
                            {i18n::t("orders.date")} ": " "{order_view.created_at.clone().unwrap_or_default()}"
                        }

                        h2 { class: "card-title", style: "margin-top: 20px;", {i18n::t("checkout.lines")} }
                        div { class: "table-wrap",
                            table { class: "table",
                                thead {
                                    tr {
                                        th { {i18n::t("orders.product")} }
                                        th { {i18n::t("orders.qty")} }
                                        th { {i18n::t("orders.unit_price")} }
                                        th { {i18n::t("orders.line_total")} }
                                    }
                                }
                                tbody {
                                    for line in order_view.lines.iter() {
                                        tr {
                                            td {
                                                if let Some(p) = &line.product {
                                                    Link { to: format!("/products/{}", p.id), "{p.name_for(crate::i18n::locale())}" }
                                                } else {
                                                    span { class: "muted", "{line.product_id}" }
                                                }
                                            }
                                            td { "{line.quantity}" }
                                            td { "{i18n::money(crate::models::from_cents(line.unit_price_cents))}" }
                                            td {
                                                "{i18n::money(crate::models::from_cents(
                                                    line.unit_price_cents * line.quantity.max(0)
                                                ))}"
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        div { class: "order-totals",
                            div { class: "summary-row",
                                span { class: "muted", {i18n::t("orders.subtotal")} }
                                span { "{i18n::money(crate::models::from_cents(order_view.total_cents))}" }
                            }
                            if order_view.discount_cents > 0 {
                                div { class: "summary-row",
                                    span { class: "muted", {i18n::t("orders.discount")} }
                                    span { "- " "{i18n::money(crate::models::from_cents(order_view.discount_cents))}" }
                                }
                            }
                            div { class: "summary-row",
                                span { class: "muted", {i18n::t("orders.shipping")} }
                                span { "{i18n::money(crate::models::from_cents(order_view.shipping_cents))}" }
                            }
                            div { class: "summary-row summary-total",
                                span { {i18n::t("orders.total")} }
                                span { "{i18n::money(crate::models::from_cents(order_view.final_cents))}" }
                            }
                            if let Some(code) = &order_view.coupon_code {
                                div { class: "summary-row",
                                    span { class: "muted", {i18n::t("orders.coupon")} }
                                    span { "{code}" }
                                }
                            }
                        }

                        if let Some(addr) = &order_view.address {
                            h2 { class: "card-title", style: "margin-top: 20px;", {i18n::t("orders.address")} }
                            div { class: "panel",
                                strong { "{addr.name}" }
                                br {}
                                span { class: "muted small",
                                    "{addr.street}, {addr.city}, {addr.country} — {addr.phone}"
                                }
                            }
                        }

                        if let Some(b) = &order_view.buyer {
                            if b.is_legal() {
                                h2 { class: "card-title", style: "margin-top: 20px;", {i18n::t("orders.buyer")} }
                                div { class: "panel",
                                    strong { "{b.company_name.clone().unwrap_or_default()}" }
                                    br {}
                                    span { class: "muted small",
                                        {i18n::t("checkout.eik")} ": " "{b.eik.clone().unwrap_or_default()}"
                                        if let Some(vat) = &b.vat_number {
                                            " · " {i18n::t("checkout.vat_number")} ": " "{vat}"
                                        }
                                    }
                                }
                            }
                        }

                        {
                            let inv_state = invoice.read().clone();
                            let oid = order_view.id.clone();
                            let paid = order_view.status == ORDER_STATUS_PAID
                                || order_view.status == "done";
                            rsx! {
                                h2 { class: "card-title", style: "margin-top: 20px;", {i18n::t("invoice.title")} }
                                if let Some(err) = inv_error().as_ref() {
                                    Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
                                }
                                match inv_state {
                                    None => rsx! { crate::components::common::LoadingSpinner {} },
                                    Some(Err(e)) => rsx! {
                                        Alert { message: tr(&e.to_string()), alert_type: Some("danger".to_string()) }
                                    },
                                    Some(Ok(Some(inv))) => rsx! {
                                        div { class: "panel",
                                            span { class: "muted", {i18n::t("invoice.number")} ": " }
                                            strong { "{inv.number}" }
                                            span { class: "muted small", style: "margin-left: 12px;", "{inv.date[..10.min(inv.date.len())].to_string()}" }
                                            div { style: "margin-top: 10px;",
                                                Link { to: i18n::url(&format!("/orders/{}/invoice", oid)), class: "btn btn-secondary btn-sm", {i18n::t("invoice.open")} }
                                            }
                                        }
                                    },
                                    Some(Ok(None)) => rsx! {
                                        div { class: "panel",
                                            if paid && order_view.buyer.as_ref().map(|b| b.is_legal()).unwrap_or(false) {
                                                button {
                                                    class: "btn btn-primary btn-sm",
                                                    disabled: inv_busy(),
                                                    onclick: move |_| {
                                                        let token = crate::auth::sess_token();
                                                        let target = oid.clone();
                                                        inv_busy.set(true);
                                                        spawn(async move {
                                                            match crate::pages::invoice_api::issue_invoice(token, target).await {
                                                                Ok(_) => { inv_busy.set(false); inv_tick += 1; inv_error.set(None); }
                                                                Err(e) => { inv_busy.set(false); inv_error.set(Some(tr(&e.to_string()))); }
                                                            }
                                                        });
                                                    },
                                                    if inv_busy() { {i18n::t("common.loading")} } else { {i18n::t("invoice.issue")} }
                                                }
                                            } else {
                                                p { class: "muted small", {i18n::t("invoice.none")} }
                                            }
                                        }
                                    },
                                }
                            }
                        }

                        {
                            let oid = order_view.id.clone();
                            let code = order_view.code.clone();
                            let code_i = code.clone();
                            let code_p = code.clone();
                            let paid = matches!(order_view.status.as_str(), "paid" | "in-progress" | "done");
                            rsx! {
                                h2 { class: "card-title", style: "margin-top: 20px;", {i18n::t("pdf.print_docs")} }
                                div { class: "btn-row", style: "display: flex; gap: 8px; flex-wrap: wrap;",
                                    if paid {
                                        button {
                                            class: "btn btn-secondary btn-sm",
                                            disabled: pdf_busy().is_some(),
                                            onclick: move |_| download_doc("invoice", format!("invoice_{}.pdf", code_i.clone())),
                                            {i18n::t("pdf.invoice")}
                                        }
                                    }
                                    button {
                                        class: "btn btn-secondary btn-sm",
                                        disabled: pdf_busy().is_some(),
                                        onclick: move |_| download_doc("packing", format!("packing_{}.pdf", code_p.clone())),
                                        {i18n::t("pdf.packing")}
                                    }
                                    button {
                                        class: "btn btn-secondary btn-sm",
                                        disabled: pdf_busy().is_some(),
                                        onclick: move |_| download_doc("label", format!("label_{}.pdf", code.clone())),
                                        {i18n::t("pdf.label")}
                                    }
                                }
                            }
                        }

                        {
                            let refundable = matches!(order_view.status.as_str(), "paid" | "in-progress" | "done");
                            let rmas: Vec<crate::models::Rma> = match &*my_rmas.read() {
                                Some(Ok(list)) => list.items.iter().filter(|r| r.order_id == order_view.id).cloned().collect(),
                                _ => Vec::new(),
                            };
                            rsx! {
                                h2 { class: "card-title", style: "margin-top: 20px;", {i18n::t("rma.title")} }
                                if let Some(err) = rma_error().as_ref() {
                                    Alert { message: err.clone(), alert_type: Some("danger".to_string()) }
                                }
                                if refundable {
                                    button {
                                        class: "btn btn-secondary btn-sm",
                                        onclick: move |_| {
                                            rma_reason.set(String::new());
                                            rma_error.set(None);
                                            rma_open.set(true);
                                        },
                                        {i18n::t("rma.request")}
                                    }
                                }
                                RmaModal {
                                    open: rma_open(),
                                    order_id: order_view.id.clone(),
                                    lines: order_view.lines.clone(),
                                    on_close: move |_| rma_open.set(false),
                                    on_done: move |_| { rma_open.set(false); rma_tick += 1; },
                                }
                                if !rmas.is_empty() {
                                    div { class: "table-wrap", style: "margin-top: 10px;",
                                        table { class: "table",
                                            thead { tr {
                                                th { {i18n::t("rma.status")} }
                                                th { {i18n::t("rma.items")} }
                                                th { {i18n::t("rma.refund")} }
                                                th { {i18n::t("rma.date")} }
                                            } }
                                            tbody {
                                                for r in rmas.iter() {
                                                    tr {
                                                        td { span { class: "badge badge-info", {{tr(&format!("rma.status.{}", r.status))}} } }
                                                        td { class: "small", {r.items.iter().map(|i| format!("{}×{}", i.quantity, i.product_id)).collect::<Vec<_>>().join(", ")} }
                                                        td { if r.refund_cents > 0 { "{i18n::money(crate::models::from_cents(r.refund_cents))}" } else { "—" } }
                                                        td { class: "muted small", {r.created_at.clone().unwrap_or_default()} }
                                                    }
                                                }
                                                } }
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

#[component]
fn RmaModal(
    open: bool,
    order_id: String,
    lines: Vec<crate::models::OrderLine>,
    on_close: EventHandler,
    on_done: EventHandler,
) -> Element {
    let mut reason = use_signal(String::new);
    let mut qty = use_signal(|| Vec::<i64>::new());
    let mut busy = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);

    let lines_eff = lines.clone();
    use_effect(move || {
        if open {
            qty.set(vec![0; lines_eff.len()]);
            reason.set(String::new());
            error.set(None);
        }
    });

    let lines_submit = lines.clone();

    let submit = move |_| {
        if busy() {
            return;
        }
        let reason_v = reason().trim().to_string();
        if reason_v.is_empty() {
            error.set(Some(i18n::t("err.rma_reason_required").to_string()));
            return;
        }
        let q = qty();
        let items: Vec<crate::models::RmaItem> = lines_submit
            .iter()
            .enumerate()
            .filter(|(i, l)| q.get(*i).copied().unwrap_or(0) > 0 && q[*i] <= l.quantity)
            .map(|(i, l)| crate::models::RmaItem {
                product_id: l.product_id.clone(),
                variant_id: l.variant_id.clone(),
                quantity: q[i],
                unit_price_cents: l.unit_price_cents,
            })
            .collect();
        if items.is_empty() {
            error.set(Some(i18n::t("err.rma_items_invalid").to_string()));
            return;
        }
        busy.set(true);
        error.set(None);
        let token = crate::auth::sess_token();
        let oid = order_id.clone();
        let reason_c = reason_v.clone();
        spawn(async move {
            match create_rma(token, oid, items, reason_c).await {
                Ok(_) => {
                    busy.set(false);
                    on_done.call(());
                }
                Err(e) => {
                    busy.set(false);
                    error.set(Some(format!("{e}")));
                }
            }
        });
    };

    rsx! {
        Modal {
            is_open: open,
            title: i18n::t("rma.request_title"),
            on_close: move |_| on_close.call(()),
            max_width: 560,
            if let Some(err) = error() {
                Alert { message: err, alert_type: Some("danger".to_string()) }
            }
            p { class: "muted small", {i18n::t("rma.hint")} }
            div { class: "table-wrap",
                table { class: "table",
                    thead { tr {
                        th { {i18n::t("rma.items")} }
                        th { {i18n::t("rma.return_qty")} }
                    } }
                    tbody {
                        for (i, l) in lines.iter().enumerate() {
                            {
                                let name = l.product.as_ref().map(|p| p.name.clone()).unwrap_or_else(|| l.product_id.clone());
                                let qv = qty().get(i).copied().unwrap_or(0);
                                let maxq = l.quantity;
                                rsx! {
                                    tr {
                                        td {
                                            {format!("{} — {} × {}", name, i18n::money(crate::models::from_cents(l.unit_price_cents)), l.quantity)}
                                        }
                                        td {
                                            input {
                                                r#type: "number",
                                                min: "0",
                                                max: "{maxq}",
                                                value: "{qv}",
                                                oninput: move |e| {
                                                    if let Ok(v) = e.value().parse::<i64>() {
                                                        let mut q = qty();
                                                        q[i] = v.clamp(0, maxq);
                                                        qty.set(q);
                                                    }
                                                },
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            div { class: "form-group",
                label { {i18n::t("rma.reason")} }
                textarea {
                    class: "form-control",
                    rows: 3,
                    value: reason(),
                    oninput: move |e| reason.set(e.value()),
                }
            }
            div { class: "modal-actions",
                button {
                    class: "btn btn-secondary",
                    onclick: move |_| on_close.call(()),
                    {i18n::t("common.cancel")}
                }
                button {
                    class: "btn btn-primary",
                    disabled: busy(),
                    onclick: submit,
                    {i18n::t("rma.submit")}
                }
            }
        }
    }
}

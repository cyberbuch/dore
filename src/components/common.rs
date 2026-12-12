use dioxus::prelude::*;

#[component]
pub fn Alert(message: String, alert_type: Option<String>) -> Element {
    let class = match alert_type.as_deref() {
        Some("success") => "alert alert-success",
        Some("danger") => "alert alert-danger",
        Some("warning") => "alert alert-warning",
        _ => "alert alert-info",
    };
    rsx! {
        div { class: "{class}", role: "alert", {message} }
    }
}

#[component]
pub fn LoadingSpinner() -> Element {
    rsx! {
        div { class: "spinner-wrap",
            div { class: "spinner" }
        }
    }
}

#[component]
pub fn Card(title: Option<String>, children: Element) -> Element {
    rsx! {
        div { class: "card",
            if let Some(t) = title {
                div { class: "card-title", "{t}" }
            }
            {children}
        }
    }
}

#[component]
pub fn Button(
    text: String,
    onclick: EventHandler<MouseEvent>,
    variant: Option<String>,
    disabled: Option<bool>,
    #[props(default = false)]
    block: bool,
) -> Element {
    let v = variant.unwrap_or_else(|| "primary".to_string());
    let class = if block { format!("btn btn-{} btn-block", v) } else { format!("btn btn-{}", v) };
    let disabled = disabled.unwrap_or(false);

    rsx! {
        button {
            class: "{class}",
            r#type: "button",
            disabled,
            onclick: move |e| onclick.call(e),
            {text}
        }
    }
}

#[component]
pub fn Modal(
    is_open: bool,
    title: String,
    on_close: EventHandler<MouseEvent>,
    #[props(default = 520)]
    max_width: u32,
    children: Element,
) -> Element {
    if !is_open {
        return rsx! {};
    }
    rsx! {
        div {
            class: "modal-overlay",
            onclick: move |e| on_close.call(e),
            div {
                class: "modal",
                style: "max-width: {max_width}px;",
                onclick: move |e| e.stop_propagation(),
                div { class: "modal-head",
                    h3 { "{title}" }
                    button {
                        class: "icon-btn",
                        onclick: move |e| on_close.call(e),
                        "×"
                    }
                }
                div { class: "modal-body", {children} }
            }
        }
    }
}

#[component]
pub fn ConfirmModal(
    is_open: bool,
    title: String,
    message: String,
    confirm_label: String,
    cancel_label: String,
    on_confirm: EventHandler<MouseEvent>,
    on_cancel: EventHandler<MouseEvent>,
) -> Element {
    rsx! {
        Modal {
            is_open,
            title,
            on_close: move |e| on_cancel.call(e),
            div {
                p { class: "muted", "{message}" }
                div { style: "display: flex; gap: 10px; justify-content: flex-end; margin-top: 18px;",
                    Button {
                        text: cancel_label,
                        variant: Some("secondary".to_string()),
                        onclick: move |e| on_cancel.call(e)
                    }
                    Button {
                        text: confirm_label,
                        variant: Some("danger".to_string()),
                        onclick: move |e| on_confirm.call(e)
                    }
                }
            }
        }
    }
}

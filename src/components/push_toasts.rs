use dioxus::prelude::*;

#[derive(Clone)]
struct Toast {
    id: u32,
    title: String,
    body: String,
    url: String,
}

/// Тостове за входящи push съобщения — показват се и в отворения таб,
/// когато системното уведомление не е на показ.
#[component]
pub fn PushToasts() -> Element {
    let mut toasts = use_signal(Vec::<Toast>::new);
    let mut next_id = use_signal(|| 1u32);
    #[cfg(feature = "web")]
    let mut listener =
        use_signal(|| None::<wasm_bindgen::prelude::Closure<dyn FnMut(web_sys::MessageEvent)>>);
    let navigator = use_navigator();

    use_effect(move || {
        #[cfg(feature = "web")]
        {
            use wasm_bindgen::JsCast;
            let Some(window) = web_sys::window() else {
                return;
            };
            let mut toasts_signal = toasts;
            let mut id_signal = next_id;
            let handler = wasm_bindgen::prelude::Closure::wrap(Box::new(
                move |event: web_sys::MessageEvent| {
                    let data = event.data();
                    let Some(obj) = data.dyn_ref::<js_sys::Object>() else {
                        return;
                    };
                    let kind = js_sys::Reflect::get(obj, &"type".into())
                        .ok()
                        .and_then(|v| v.as_string())
                        .unwrap_or_default();
                    if kind != "doshop-push" {
                        return;
                    }
                    let get = |name: &str| {
                        js_sys::Reflect::get(obj, &name.into())
                            .ok()
                            .and_then(|v| v.as_string())
                            .unwrap_or_default()
                    };
                    let id = *id_signal.peek();
                    id_signal.set(id + 1);
                    toasts_signal.write().push(Toast {
                        id,
                        title: get("title"),
                        body: get("body"),
                        url: get("url"),
                    });
                },
            ) as Box<dyn FnMut(web_sys::MessageEvent)>);
            let _ =
                window.add_event_listener_with_callback("message", handler.as_ref().unchecked_ref());
            listener.set(Some(handler));
        }
    });

    if toasts().is_empty() {
        return rsx! {};
    }

    rsx! {
        div { class: "push-toasts",
            for toast in toasts() {
                div { class: "push-toast",
                    button {
                        class: "push-toast-close",
                        onclick: move |_| {
                            let id = toast.id;
                            toasts.write().retain(|t| t.id != id);
                        },
                        "×"
                    }
                    button {
                        class: "push-toast-open",
                        onclick: move |_| {
                            let id = toast.id;
                            let target = toast.url.clone();
                            toasts.write().retain(|t| t.id != id);
                            if !target.is_empty() {
                                let _ = navigator.push(target);
                            }
                        },
                        div { class: "push-toast-title", "{toast.title}" }
                        if !toast.body.is_empty() {
                            div { class: "push-toast-body", "{toast.body}" }
                        }
                    }
                }
            }
        }
    }
}

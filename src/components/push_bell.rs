use crate::i18n;
use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
enum PushState {
    /// Браузърът не поддържа push или няма service worker.
    Unsupported,
    /// Потребителят е забранил известията.
    Denied,
    Off,
    On,
}

/// Уведомления в браузъра (web push, ROADMAP Фаза 3). Бутон в хедъра за
/// регистриране на устройството; абонаментът се пази в `push_subscription`.
#[component]
pub fn PushBell() -> Element {
    i18n::subscribe();
    let mut state = use_signal(|| PushState::Off);
    let mut busy = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let mut checked = use_signal(|| false);

    use_effect(move || {
        if checked() {
            return;
        }
        checked.set(true);
        #[cfg(feature = "web")]
        spawn(async move {
            let st = browser_push_state().await;
            state.set(st);
        });
        #[cfg(not(feature = "web"))]
        state.set(PushState::Unsupported);
    });

    let toggle = move |_| {
        if busy() {
            return;
        }
        busy.set(true);
        error.set(None);
        spawn(async move {
            let result = match state() {
                PushState::On => unsubscribe_device().await,
                _ => subscribe_device().await,
            };
            match result {
                Ok(st) => state.set(st),
                Err(e) => error.set(Some(crate::i18n::tr(&e))),
            }
            busy.set(false);
        });
    };

    let (label, title) = match (state(), busy()) {
        (PushState::Unsupported, _) => (i18n::t("push.unsupported"), ""),
        (PushState::Denied, _) => (i18n::t("push.denied"), ""),
        (_, true) => (i18n::t("common.loading"), ""),
        (PushState::On, _) => (i18n::t("push.on"), i18n::t("push.turn_off")),
        (PushState::Off, _) => (i18n::t("push.off"), i18n::t("push.turn_on")),
    };

    rsx! {
        div { class: "push-bell",
            button {
                class: if state() == PushState::On { "icon-btn push-on" } else { "icon-btn" },
                title: if title.is_empty() { label } else { title },
                disabled: state() == PushState::Unsupported || state() == PushState::Denied,
                onclick: toggle,
                svg { width: "18", height: "18", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
                    path { d: "M18 8A6 6 0 0 0 6 8c0 7-3 9-3 9h18s-3-2-3-9" }
                    path { d: "M13.73 21a2 2 0 0 1-3.46 0" }
                }
                if state() == PushState::On {
                    span { class: "push-dot" }
                }
            }
            if let Some(err) = error().as_ref() {
                span { class: "push-error", "{err}" }
            }
        }
    }
}

#[cfg(feature = "web")]
async fn browser_push_state() -> PushState {
    if notification_denied() {
        return PushState::Denied;
    }
    match current_subscription().await {
        Ok(Some(_)) => PushState::On,
        Ok(None) => PushState::Off,
        Err(_) => PushState::Unsupported,
    }
}

#[cfg(feature = "web")]
fn notification_denied() -> bool {
    web_sys::Notification::permission() == web_sys::NotificationPermission::Denied
}

#[cfg(feature = "web")]
async fn sw_registration() -> Result<Option<web_sys::ServiceWorkerRegistration>, ()> {
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;
    let w = web_sys::window().ok_or(())?;
    let ready = w.navigator().service_worker().ready().map_err(|_| ())?;
    let reg = JsFuture::from(ready).await.map_err(|_| ())?;
    Ok(reg.dyn_into().ok())
}

#[cfg(feature = "web")]
async fn current_subscription() -> Result<Option<web_sys::PushSubscription>, ()> {
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;
    let Some(reg) = sw_registration().await? else {
        return Err(());
    };
    let manager = reg.push_manager().map_err(|_| ())?;
    let promise = manager.get_subscription().map_err(|_| ())?;
    let sub = JsFuture::from(promise).await.map_err(|_| ())?;
    Ok(sub.dyn_into().ok())
}

#[cfg(feature = "web")]
fn base64url_encode(bytes: &[u8]) -> String {
    use base64::Engine;
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

#[cfg(feature = "web")]
fn base64url_decode(value: &str) -> Vec<u8> {
    use base64::Engine;
    base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(value.trim())
        .unwrap_or_default()
}

#[cfg(feature = "web")]
async fn subscribe_device() -> Result<PushState, String> {
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;

    // Разрешение за известия (ако потребителят не е избрал още).
    if web_sys::Notification::permission() == web_sys::NotificationPermission::Default {
        let perm = web_sys::Notification::request_permission().map_err(|_| "push.denied")?;
        let perm = JsFuture::from(perm).await.map_err(|_| "push.denied")?;
        if perm.as_string().as_deref() == Some("denied") {
            return Ok(PushState::Denied);
        }
    }

    let key = crate::pages::push_api::push_public_key()
        .await
        .map_err(|e| e.to_string())?;
    let reg = sw_registration().await.map_err(|_| "push.no_sw")?.ok_or_else(|| "push.no_sw".to_string())?;
    let manager = reg.push_manager().map_err(|_| "push.no_sw")?;
    let options = web_sys::PushSubscriptionOptionsInit::new();
    let key_bytes = base64url_decode(&key);
    let key_array = js_sys::Uint8Array::from(&key_bytes[..]);
    options.set_application_server_key(&key_array.into());
    let promise = manager
        .subscribe_with_options(&options)
        .map_err(|_| "push.subscribe_failed")?;
    let sub = JsFuture::from(promise)
        .await
        .map_err(|_| "push.subscribe_failed")?;
    let sub: web_sys::PushSubscription = sub.dyn_into().map_err(|_| "push.subscribe_failed")?;

    let p256dh = sub
        .get_key(web_sys::PushEncryptionKeyName::P256dh)
        .ok()
        .flatten()
        .map(|buffer| {
            base64url_encode(&js_sys::Uint8Array::new(&buffer).to_vec())
        })
        .unwrap_or_default();
    let auth = sub
        .get_key(web_sys::PushEncryptionKeyName::Auth)
        .ok()
        .flatten()
        .map(|buffer| {
            base64url_encode(&js_sys::Uint8Array::new(&buffer).to_vec())
        })
        .unwrap_or_default();

    let token = crate::auth::sess_token();
    crate::pages::push_api::push_subscribe(
        token,
        crate::pages::push_api::PushSubscriptionInput {
            endpoint: sub.endpoint(),
            p256dh,
            auth,
        },
    )
    .await
    .map_err(|e| e.to_string())?;
    Ok(PushState::On)
}

#[cfg(feature = "web")]
async fn unsubscribe_device() -> Result<PushState, String> {
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;

    let sub = match current_subscription().await.map_err(|_| "push.no_sw")? {
        Some(sub) => sub,
        None => return Ok(PushState::Off),
    };
    let endpoint = sub.endpoint();
    let promise = sub.unsubscribe().map_err(|_| "push.unsubscribe_failed")?;
    JsFuture::from(promise)
        .await
        .map_err(|_| "push.unsubscribe_failed")?
        .dyn_into::<js_sys::Boolean>()
        .map_err(|_| "push.unsubscribe_failed")?;
    let token = crate::auth::sess_token();
    crate::pages::push_api::push_unsubscribe(token, endpoint)
        .await
        .map_err(|e| e.to_string())?;
    Ok(PushState::Off)
}

#[cfg(not(feature = "web"))]
async fn subscribe_device() -> Result<PushState, String> {
    Ok(PushState::Unsupported)
}

#[cfg(not(feature = "web"))]
async fn unsubscribe_device() -> Result<PushState, String> {
    Ok(PushState::Unsupported)
}

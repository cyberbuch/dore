use crate::models::User;
use dioxus::prelude::*;

/// Глобален сигнал за влезналия потребител (None = гост).
pub static CURRENT_USER: GlobalSignal<Option<User>> = Signal::global(|| None);

/// Глобален сигнал за токена на сесията, издаден от сървъра.
pub static SESSION_TOKEN: GlobalSignal<Option<String>> = Signal::global(|| None);

/// Регистрира компонента като абонат на текущия потребител.
pub fn subscribe_user() {
    let _ = CURRENT_USER.read();
}

/// Токенът, който се подава като първи аргумент на сървърните функции.
/// Уеб клиентът Fallback-ва към localStorage, за да го има и при SSR.
#[cfg(feature = "web")]
pub fn sess_token() -> String {
    if let Some(t) = SESSION_TOKEN.peek().clone() {
        return t;
    }
    if let Some(w) = web_sys::window() {
        if let Ok(Some(storage)) = w.local_storage() {
            if let Ok(Some(t)) = storage.get_item("doshop_token") {
                return t;
            }
        }
    }
    String::new()
}

#[cfg(not(feature = "web"))]
pub fn sess_token() -> String {
    String::new()
}

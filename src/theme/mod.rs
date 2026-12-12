pub mod presets;

use dioxus::prelude::*;
use presets::ThemePreset;

const STORAGE_KEY: &str = "doshop_theme";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeId {
    Light,
    Dark,
}

impl ThemeId {
    pub fn as_str(&self) -> &'static str {
        match self {
            ThemeId::Light => "light",
            ThemeId::Dark => "dark",
        }
    }

    pub fn from_str(v: &str) -> Option<ThemeId> {
        match v {
            "light" => Some(ThemeId::Light),
            "dark" => Some(ThemeId::Dark),
            _ => None,
        }
    }
}

/// Глобална активна тема. При SSR е светла; реалната се прилага в
/// useEffect на клиента (без разминаване при хидратация).
pub static CURRENT_THEME: GlobalSignal<ThemeId> = Signal::global(|| ThemeId::Light);

pub fn theme() -> ThemeId {
    *CURRENT_THEME.peek()
}

/// Регистрира компонента като абонат на темата (за прерисуване при смяна).
pub fn subscribe() {
    let _ = CURRENT_THEME.read();
}

pub fn current_preset() -> ThemePreset {
    let id = theme().as_str();
    presets::by_id(id).unwrap_or(presets::LIGHT)
}

pub fn set_theme(id: ThemeId) {
    *CURRENT_THEME.write() = id;
    apply(id);
    #[cfg(feature = "web")]
    {
        if let Some(w) = web_sys::window() {
            if let Ok(Some(storage)) = w.local_storage() {
                let _ = storage.set_item(STORAGE_KEY, id.as_str());
            }
        }
    }
}

pub fn toggle_theme() {
    let next = match theme() {
        ThemeId::Light => ThemeId::Dark,
        ThemeId::Dark => ThemeId::Light,
    };
    set_theme(next);
}

/// Слага `data-theme` и `color-scheme` върху <html>. Само на клиента.
pub fn apply(id: ThemeId) {
    #[cfg(not(feature = "web"))]
    let _ = id;
    #[cfg(feature = "web")]
    {
        if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
            if let Some(el) = doc.document_element() {
                let _ = el.set_attribute("data-theme", id.as_str());
                let _ = el.set_attribute(
                    "style",
                    &format!("color-scheme: {}", id.as_str()),
                );
            }
        }
    }
}

/// Прочита запазената тема; ако няма — от `prefers-color-scheme`.
pub fn init_from_storage() {
    #[cfg(feature = "web")]
    {
        let stored = web_sys::window()
            .and_then(|w| w.local_storage().ok().flatten())
            .and_then(|s| s.get_item(STORAGE_KEY).ok().flatten());

        if let Some(id) = stored.as_deref().and_then(ThemeId::from_str) {
            *CURRENT_THEME.write() = id;
            apply(id);
            return;
        }

        let dark = web_sys::window()
            .and_then(|w| w.match_media("(prefers-color-scheme: dark)").ok().flatten())
            .map(|m| m.matches())
            .unwrap_or(false);
        let id = if dark { ThemeId::Dark } else { ThemeId::Light };
        *CURRENT_THEME.write() = id;
        apply(id);
    }
}

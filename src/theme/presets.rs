//! Темите като данни: нов облик е нов пресет тук + запис в CSS,
//! без промяна на компонентите.

#[derive(Clone, Copy, Debug)]
pub struct ThemePreset {
    /// Стойност на `data-theme` върху <html>.
    pub id: &'static str,
    /// Ключ на етикета в речника.
    pub label_key: &'static str,
}

pub const LIGHT: ThemePreset = ThemePreset {
    id: "light",
    label_key: "common.theme.light",
};

pub const DARK: ThemePreset = ThemePreset {
    id: "dark",
    label_key: "common.theme.dark",
};

pub const PRESETS: &[ThemePreset] = &[LIGHT, DARK];

pub fn by_id(id: &str) -> Option<ThemePreset> {
    PRESETS.iter().find(|p| p.id == id).copied()
}

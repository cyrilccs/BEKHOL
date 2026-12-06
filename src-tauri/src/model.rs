//! Modèles de données persistés en JSON (spec §27, version allégée).

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

pub const SETTINGS_VERSION: u32 = 1;

/// Heure locale "HH:MM" stockée en minutes depuis minuit.
pub fn parse_hm(s: &str) -> Option<u32> {
    let (h, m) = s.trim().split_once(':')?;
    let (h, m): (u32, u32) = (h.parse().ok()?, m.parse().ok()?);
    (h < 24 && m < 60).then_some(h * 60 + m)
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Modes {
    pub light: bool,
    pub text: bool,
    pub system: bool,
    pub sound: bool,
}

impl Default for Modes {
    fn default() -> Self {
        // §7 : lumière douce + texte, aucun son.
        Self { light: true, text: true, system: false, sound: false }
    }
}

/// Rappel à heure fixe (§8.2). Les « moments de la journée » (§10) en sont.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct FixedReminder {
    pub id: String,
    pub label: String,
    pub time: String,
    pub enabled: bool,
    /// 0 = dimanche … 6 = samedi. Vide = jours actifs globaux.
    pub days: Vec<u8>,
    /// Texte propre à cet horaire ; sinon un texte de la bibliothèque.
    pub text: Option<String>,
    /// Catégorie dans laquelle piocher si `text` est vide.
    pub category: Option<String>,
}

impl Default for FixedReminder {
    fn default() -> Self {
        Self {
            id: String::new(),
            label: String::new(),
            time: "12:00".into(),
            enabled: true,
            days: vec![],
            text: None,
            category: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct LightSettings {
    pub enabled: bool,
    pub color: String,
    pub opacity: f64,
    pub size: u32,
    pub always_on_top: bool,
    pub animate: bool,
}

impl Default for LightSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            color: crate::brand::GOLD.into(),
            opacity: 0.6,
            size: 32,
            always_on_top: true,
            animate: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct MorningSettings {
    pub enabled: bool,
    pub earliest_time: String,
    /// Texte personnalisé ; `None` = texte proposé (§10.1).
    pub text: Option<String>,
}

impl Default for MorningSettings {
    fn default() -> Self {
        Self { enabled: true, earliest_time: "05:00".into(), text: None }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub schema_version: u32,
    pub onboarding_done: bool,
    /// "auto" (operating system language) | "en" | "fr" | "he"
    pub language: String,
    /// "system" | "light" | "dark"
    pub theme: String,
    pub auto_start: bool,

    pub reminders_enabled: bool,
    pub modes: Modes,
    /// 0 = pas de rappel par intervalle.
    pub interval_minutes: u32,
    pub window_start: String,
    pub window_end: String,
    pub active_days: Vec<u8>,
    pub duration_seconds: u32,
    pub fixed: Vec<FixedReminder>,

    /// "random" | "sequential" | "favorites" | "personal" | "categories"
    pub selection: String,
    pub selected_categories: Vec<String>,

    pub light: LightSettings,
    pub morning: MorningSettings,

    pub pause_when_fullscreen: bool,
    /// Au-delà, l'utilisateur est considéré absent (pas de rappel).
    pub away_minutes: u32,

    pub kavana_options: Option<Vec<String>>,

    /// Police hébraïque : "frank-ruhl" | "david" | "noto" | "system"
    pub hebrew_font: String,
    /// Facteur de taille du texte hébreu (1.0 = normal).
    pub hebrew_scale: f64,
    /// Nom divin dans les Téhilim : "abbrev" (ה׳) | "full" (tel que dans le texte)
    pub divine_name: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            schema_version: SETTINGS_VERSION,
            onboarding_done: false,
            language: "auto".into(),
            theme: "system".into(),
            auto_start: true,
            reminders_enabled: true,
            modes: Modes::default(),
            interval_minutes: 60,
            window_start: "08:00".into(),
            window_end: "19:00".into(),
            active_days: vec![0, 1, 2, 3, 4, 5, 6],
            duration_seconds: 15,
            fixed: crate::content::default_moments(crate::i18n::system_lang()),
            selection: "random".into(),
            selected_categories: vec![],
            light: LightSettings::default(),
            morning: MorningSettings::default(),
            pause_when_fullscreen: true,
            away_minutes: 5,
            kavana_options: None,
            hebrew_font: "frank-ruhl".into(),
            hebrew_scale: 1.0,
            divine_name: "abbrev".into(),
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct LightPos {
    pub x: i32,
    pub y: i32,
}

/// État local qui n'est pas un réglage.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct AppState {
    pub schema_version: u32,
    /// Date locale du dernier message du matin (§9.3, étape 7).
    pub last_morning_date: Option<NaiveDate>,
    pub light_pos: Option<LightPos>,
    /// Timestamp Unix (secondes) de fin de pause ; `i64::MAX` = indéfiniment.
    pub paused_until: Option<i64>,
    /// Derniers contenus affichés, pour éviter les répétitions.
    pub recent: Vec<String>,
    pub sequence_index: usize,
    pub favorites: Vec<String>,
    pub disabled_builtin: Vec<String>,
    /// Dernier chapitre de Téhilim lu (« Continuer ma lecture »).
    pub tehilim_last: Option<u32>,
    pub tehilim_favorites: Vec<u32>,
}

/// Un texte de la bibliothèque (spec §27 « Content »).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Content {
    pub id: String,
    /// "verse" | "thanks" | "personal"
    pub kind: String,
    pub title: Option<String>,
    pub text_he: Option<String>,
    pub text_fr: Option<String>,
    pub text_en: Option<String>,
    pub reference: Option<String>,
    pub source_url: Option<String>,
    pub categories: Vec<String>,
    pub is_excerpt: bool,
    pub is_builtin: bool,
    pub enabled: bool,
    pub favorite: bool,
}

/// Textes personnels : fichier séparé, jamais écrasé par une mise à jour (§13).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct UserTexts {
    pub schema_version: u32,
    pub texts: Vec<Content>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_hm_valid_and_invalid() {
        assert_eq!(parse_hm("08:00"), Some(480));
        assert_eq!(parse_hm("23:59"), Some(1439));
        assert_eq!(parse_hm("24:00"), None);
        assert_eq!(parse_hm("abc"), None);
    }

    #[test]
    fn settings_tolerate_missing_fields() {
        let s: Settings = serde_json::from_str(r#"{"interval_minutes": 30}"#).unwrap();
        assert_eq!(s.interval_minutes, 30);
        assert_eq!(s.window_start, "08:00");
        assert!(s.modes.text);
    }
}

//! Interface languages: English, French, Hebrew.
//!
//! The `language` setting is "auto" (follow the operating system), "en", "fr"
//! or "he". In "auto" mode, French and Hebrew systems get their language and
//! every other system gets English.
//!
//! Only the strings Rust shows itself live here (tray menu, notifications,
//! errors). The web interface has its own dictionaries in `src/i18n/`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Fr,
    He,
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Fr => "fr",
            Lang::He => "he",
        }
    }

    /// Maps a BCP-47 tag ("fr-FR", "he-IL", legacy "iw") to a supported language.
    pub fn from_tag(tag: &str) -> Lang {
        let primary = tag.split(['-', '_']).next().unwrap_or("").to_ascii_lowercase();
        match primary.as_str() {
            "fr" => Lang::Fr,
            "he" | "iw" => Lang::He,
            _ => Lang::En,
        }
    }
}

/// Language of the operating system (English if unknown or unsupported).
pub fn system_lang() -> Lang {
    sys_locale::get_locale().map(|t| Lang::from_tag(&t)).unwrap_or(Lang::En)
}

/// Resolves the `language` setting.
pub fn resolve(setting: &str) -> Lang {
    match setting {
        "en" | "fr" | "he" => Lang::from_tag(setting),
        _ => system_lang(),
    }
}

/// Text of a key in a language. Keys are few and fixed: a missing one is a bug.
pub fn t(lang: Lang, key: &str) -> &'static str {
    use Lang::*;
    match (key, lang) {
        ("paused", En) => "Paused",
        ("paused", Fr) => "En pause",
        ("paused", He) => "בהשהיה",
        ("paused_until", En) => "Paused until",
        ("paused_until", Fr) => "En pause jusqu'à",
        ("paused_until", He) => "בהשהיה עד",
        ("reminders_off", En) => "Automatic reminders turned off",
        ("reminders_off", Fr) => "Rappels automatiques désactivés",
        ("reminders_off", He) => "התזכורות האוטומטיות כבויות",
        ("next", En) => "Next reminder:",
        ("next", Fr) => "Prochain rappel :",
        ("next", He) => "התזכורת הבאה:",
        ("none_planned", En) => "No reminder scheduled",
        ("none_planned", Fr) => "Aucun rappel planifié",
        ("none_planned", He) => "אין תזכורת מתוכננת",
        ("pause", En) => "Pause",
        ("pause", Fr) => "Pause",
        ("pause", He) => "השהיה",
        ("resume", En) => "Resume reminders",
        ("resume", Fr) => "Reprendre les rappels",
        ("resume", He) => "חידוש התזכורות",
        ("pause_menu", En) => "Pause reminders",
        ("pause_menu", Fr) => "Mettre en pause",
        ("pause_menu", He) => "השהיית התזכורות",
        ("p15", En) => "15 minutes",
        ("p15", Fr) => "15 minutes",
        ("p15", He) => "15 דקות",
        ("p30", En) => "30 minutes",
        ("p30", Fr) => "30 minutes",
        ("p30", He) => "30 דקות",
        ("p60", En) => "1 hour",
        ("p60", Fr) => "1 heure",
        ("p60", He) => "שעה",
        ("p120", En) => "2 hours",
        ("p120", Fr) => "2 heures",
        ("p120", He) => "שעתיים",
        ("tomorrow", En) => "Until tomorrow",
        ("tomorrow", Fr) => "Jusqu'à demain",
        ("tomorrow", He) => "עד מחר",
        ("forever", En) => "Indefinitely",
        ("forever", Fr) => "Indéfiniment",
        ("forever", He) => "ללא הגבלה",
        ("verse", En) => "Read a Pasuk",
        ("verse", Fr) => "Lire un Passouk",
        ("verse", He) => "קריאת פסוק",
        ("tehilim", En) => "Read Tehillim",
        ("tehilim", Fr) => "Lire un Téhilim",
        ("tehilim", He) => "קריאת תהלים",
        ("thanks", En) => "Thank Hashem",
        ("thanks", Fr) => "Dire merci à Hachem",
        ("thanks", He) => "להודות לה׳",
        ("kavana", En) => "Renew my Kavanah",
        ("kavana", Fr) => "Renouveler ma Kavana",
        ("kavana", He) => "חידוש הכוונה",
        ("favorites", En) => "My favorites",
        ("favorites", Fr) => "Mes favoris",
        ("favorites", He) => "המועדפים שלי",
        ("show_now", En) => "Show a reminder now",
        ("show_now", Fr) => "Afficher un rappel maintenant",
        ("show_now", He) => "הצגת תזכורת עכשיו",
        ("settings", En) => "Settings",
        ("settings", Fr) => "Paramètres",
        ("settings", He) => "הגדרות",
        ("help", En) => "Help",
        ("help", Fr) => "Aide",
        ("help", He) => "עזרה",
        ("about", En) => "About",
        ("about", Fr) => "À propos",
        ("about", He) => "אודות",
        ("quit", En) => "Quit",
        ("quit", Fr) => "Quitter",
        ("quit", He) => "יציאה",
        ("hide_light", En) => "Hide the light",
        ("hide_light", Fr) => "Masquer la lumière",
        ("hide_light", He) => "הסתרת האור",
        ("morning_title", En) => "Morning message",
        ("morning_title", Fr) => "Message du matin",
        ("morning_title", He) => "מסר של בוקר",
        ("err_empty", En) => "The text is empty.",
        ("err_empty", Fr) => "Le texte est vide.",
        ("err_empty", He) => "הטקסט ריק.",
        ("err_https", En) => "The source must be an https:// link",
        ("err_https", Fr) => "La source doit être un lien https://",
        ("err_https", He) => "המקור חייב להיות קישור https://",
        ("err_no_text", En) => "No text available.",
        ("err_no_text", Fr) => "Aucun texte disponible.",
        ("err_no_text", He) => "אין טקסט זמין.",
        ("err_autostart", En) => "Start at login",
        ("err_autostart", Fr) => "Démarrage automatique",
        ("err_autostart", He) => "הפעלה אוטומטית",
        _ => {
            debug_assert!(false, "missing i18n key {key}");
            ""
        }
    }
}

/// Day name, 0 = Sunday.
pub fn day_name(lang: Lang, d: u32) -> &'static str {
    let names = match lang {
        Lang::En => ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"],
        Lang::Fr => ["dimanche", "lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi"],
        Lang::He => ["יום ראשון", "יום שני", "יום שלישי", "יום רביעי", "יום חמישי", "יום שישי", "שבת"],
    };
    names[d as usize % 7]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_map_to_supported_languages() {
        assert_eq!(Lang::from_tag("fr-FR"), Lang::Fr);
        assert_eq!(Lang::from_tag("fr_CA"), Lang::Fr);
        assert_eq!(Lang::from_tag("he-IL"), Lang::He);
        assert_eq!(Lang::from_tag("iw"), Lang::He);
        assert_eq!(Lang::from_tag("en-US"), Lang::En);
        assert_eq!(Lang::from_tag("de-DE"), Lang::En);
        assert_eq!(Lang::from_tag(""), Lang::En);
        assert_eq!(resolve("he"), Lang::He);
    }

    #[test]
    fn every_key_is_translated() {
        let keys = [
            "paused", "paused_until", "reminders_off", "next", "none_planned", "pause", "resume", "pause_menu",
            "p15", "p30", "p60", "p120", "tomorrow", "forever", "verse", "tehilim", "thanks", "kavana",
            "favorites", "show_now", "settings", "help", "about", "quit", "hide_light", "morning_title",
            "err_empty", "err_https", "err_no_text", "err_autostart",
        ];
        for k in keys {
            for l in [Lang::En, Lang::Fr, Lang::He] {
                assert!(!t(l, k).is_empty(), "{k} {l:?}");
            }
        }
    }
}

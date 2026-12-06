//! Bibliothèque de textes : contenus intégrés + textes personnels,
//! et sélection sans répétition consécutive (§11.3).

use crate::i18n::Lang;
use crate::model::{AppState, Content, FixedReminder, Settings};
use serde::Deserialize;
use std::sync::atomic::{AtomicU64, Ordering};

const VERSES: &str = include_str!("../../content/verses.json");
const GRATITUDE: &str = include_str!("../../content/gratitude.json");
const MOMENTS: &str = include_str!("../../content/moments.json");
const KAVANA: &str = include_str!("../../content/kavana.json");

/// Text in each interface language. A missing language falls back to English,
/// then French: a contributor can add a language progressively.
#[derive(Deserialize, Default, Clone)]
pub struct Loc<T = String> {
    en: Option<T>,
    fr: Option<T>,
    he: Option<T>,
}

impl<T: Clone> Loc<T> {
    pub fn get(&self, lang: Lang) -> Option<T> {
        let own = match lang {
            Lang::En => &self.en,
            Lang::Fr => &self.fr,
            Lang::He => &self.he,
        };
        own.clone().or_else(|| self.en.clone()).or_else(|| self.fr.clone())
    }
    /// Only this language, without fallback.
    fn exact(&self, lang: Lang) -> Option<T> {
        match lang {
            Lang::En => self.en.clone(),
            Lang::Fr => self.fr.clone(),
            Lang::He => self.he.clone(),
        }
    }
}

#[derive(Deserialize)]
struct MomentsFile {
    morning: Morning,
    moments: Vec<Moment>,
}
#[derive(Deserialize)]
struct Morning {
    text: Loc,
}
#[derive(Deserialize)]
struct Moment {
    id: String,
    time: String,
    label: Loc,
    text: Loc,
}
#[derive(Deserialize)]
struct KavanaSource {
    prompt: Loc,
    options: Loc<Vec<String>>,
}
#[derive(serde::Serialize, Clone)]
pub struct KavanaFile {
    pub prompt: String,
    pub options: Vec<String>,
}

/// A built-in text as stored in content/*.json.
#[derive(Deserialize)]
struct BuiltinText {
    id: String,
    kind: String,
    #[serde(default)]
    title: Loc,
    /// Hebrew source of a Pasuk (shown in every language).
    text_he: Option<String>,
    /// Translation, or the text itself when there is no Hebrew source.
    text: Loc,
    #[serde(default)]
    reference: Loc,
    source_url: Option<String>,
    #[serde(default)]
    categories: Vec<String>,
    #[serde(default)]
    is_excerpt: bool,
}

fn moments_file() -> MomentsFile {
    serde_json::from_str(MOMENTS).expect("content/moments.json is invalid")
}

pub fn morning_text(lang: Lang) -> String {
    moments_file().morning.text.get(lang).unwrap_or_default()
}

pub fn kavana(lang: Lang) -> KavanaFile {
    let k: KavanaSource = serde_json::from_str(KAVANA).expect("content/kavana.json is invalid");
    KavanaFile { prompt: k.prompt.get(lang).unwrap_or_default(), options: k.options.get(lang).unwrap_or_default() }
}

/// Moments of the day (§10), shipped disabled: the user turns them on.
pub fn default_moments(lang: Lang) -> Vec<FixedReminder> {
    moments_file()
        .moments
        .into_iter()
        .map(|m| FixedReminder {
            id: m.id,
            label: m.label.get(lang).unwrap_or_default(),
            time: m.time,
            enabled: false,
            days: vec![],
            text: m.text.get(lang),
            category: None,
        })
        .collect()
}

/// After a language change, translates the moments the user has not edited.
pub fn relocalize_moments(fixed: &mut [FixedReminder], from: Lang, to: Lang) {
    if from == to {
        return;
    }
    for m in moments_file().moments {
        if let Some(f) = fixed.iter_mut().find(|f| f.id == m.id) {
            if m.label.get(from).as_ref() == Some(&f.label) {
                f.label = m.label.get(to).unwrap_or_default();
            }
            if f.text.is_some() && m.text.get(from) == f.text {
                f.text = m.text.get(to);
            }
        }
    }
}

/// Built-in texts in their original state, for a language.
/// Pessoukim keep their Hebrew source and both translations; the other texts
/// get their Hebrew version only in Hebrew, so they are not shown twice.
pub fn builtin(lang: Lang) -> Vec<Content> {
    let mut src: Vec<BuiltinText> = serde_json::from_str(VERSES).expect("content/verses.json is invalid");
    let thanks: Vec<BuiltinText> = serde_json::from_str(GRATITUDE).expect("content/gratitude.json is invalid");
    src.extend(thanks);
    src.into_iter()
        .map(|b| Content {
            text_he: b.text_he.or_else(|| if lang == Lang::He { b.text.exact(Lang::He) } else { None }),
            text_fr: b.text.exact(Lang::Fr),
            text_en: b.text.exact(Lang::En),
            title: b.title.get(lang),
            reference: b.reference.get(lang),
            id: b.id,
            kind: b.kind,
            source_url: b.source_url,
            categories: b.categories,
            is_excerpt: b.is_excerpt,
            is_builtin: true,
            enabled: true,
            favorite: false,
        })
        .collect()
}

/// The text shown under the Hebrew, in the interface language.
/// In Hebrew, a text that has Hebrew needs no translation.
pub fn local_text(c: &Content, lang: Lang) -> Option<String> {
    let (fr, en) = (c.text_fr.clone(), c.text_en.clone());
    match lang {
        Lang::He if c.text_he.is_some() => None,
        Lang::En => en.or(fr),
        _ => fr.or(en),
    }
}

/// Bibliothèque complète : intégrés (avec favoris / désactivation de l'utilisateur)
/// puis textes personnels.
pub fn library(state: &AppState, personal: &[Content], lang: Lang) -> Vec<Content> {
    let mut all = builtin(lang);
    for c in &mut all {
        c.favorite = state.favorites.contains(&c.id);
        c.enabled = !state.disabled_builtin.contains(&c.id);
    }
    all.extend(personal.iter().cloned().map(|mut c| {
        c.is_builtin = false;
        c.kind = "personal".into();
        c
    }));
    all
}

#[derive(Debug, Clone, PartialEq)]
pub enum Pick {
    /// Selon la méthode choisie dans les paramètres.
    Reminder,
    Verse,
    Thanks,
    Category(String),
}

/// Choisit un texte et met à jour l'historique anti-répétition.
pub fn pick(lib: &[Content], settings: &Settings, state: &mut AppState, what: &Pick) -> Option<Content> {
    let enabled: Vec<&Content> = lib.iter().filter(|c| c.enabled).collect();
    let by = |f: &dyn Fn(&Content) -> bool| -> Vec<&Content> { enabled.iter().copied().filter(|c| f(c)).collect() };

    let mut pool = match what {
        Pick::Verse => by(&|c| c.kind == "verse"),
        Pick::Thanks => by(&|c| c.kind == "thanks"),
        Pick::Category(cat) => by(&|c| c.categories.contains(cat)),
        Pick::Reminder => match settings.selection.as_str() {
            "favorites" => by(&|c| c.favorite),
            "personal" => by(&|c| !c.is_builtin),
            "categories" => by(&|c| c.categories.iter().any(|x| settings.selected_categories.contains(x))),
            _ => enabled.clone(),
        },
    };
    // Une sélection vide (ex. aucun favori) retombe sur toute la bibliothèque.
    if pool.is_empty() {
        pool = enabled.clone();
    }
    if pool.is_empty() {
        return None;
    }

    let chosen = if *what == Pick::Reminder && settings.selection == "sequential" {
        let c = pool[state.sequence_index % pool.len()];
        state.sequence_index = (state.sequence_index + 1) % pool.len();
        c
    } else {
        // Éviter les derniers textes affichés, tant qu'il reste un choix.
        let avoid = state.recent.len().min(pool.len().saturating_sub(1)).min(3);
        let recent: Vec<&String> = state.recent.iter().rev().take(avoid).collect();
        let fresh: Vec<&Content> = pool.iter().copied().filter(|c| !recent.contains(&&c.id)).collect();
        let from = if fresh.is_empty() { &pool } else { &fresh };
        from[(next_random() % from.len() as u64) as usize]
    };

    state.recent.push(chosen.id.clone());
    if state.recent.len() > 10 {
        state.recent.remove(0);
    }
    Some(chosen.clone())
}

static SEED: AtomicU64 = AtomicU64::new(0);

/// xorshift64 : suffisant ici, sans dépendance.
fn next_random() -> u64 {
    let mut x = SEED.load(Ordering::Relaxed);
    if x == 0 {
        x = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15)
            | 1;
    }
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    SEED.store(x, Ordering::Relaxed);
    x
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_content_is_complete() {
        for lang in [Lang::En, Lang::Fr, Lang::He] {
            let b = builtin(lang);
            let verses: Vec<_> = b.iter().filter(|c| c.kind == "verse").collect();
            assert_eq!(verses.len(), 10, "§12 : au moins 10 Pessoukim");
            for v in verses {
                assert!(v.text_he.as_deref().is_some_and(|t| !t.is_empty()));
                assert!(v.text_fr.is_some() && v.text_en.is_some() && v.reference.is_some() && v.title.is_some());
                assert!(v.source_url.as_deref().unwrap().starts_with("https://www.sefaria.org/"));
            }
            for t in b.iter().filter(|c| c.kind == "thanks") {
                assert!(local_text(t, lang).is_some() || t.text_he.is_some());
                assert_eq!(t.text_he.is_some(), lang == Lang::He, "thanks shown once");
            }
            assert!(!morning_text(lang).is_empty());
            assert_eq!(default_moments(lang).len(), 4);
            assert!(default_moments(lang).iter().all(|m| !m.label.is_empty() && m.text.is_some()));
            let k = kavana(lang);
            assert!(!k.prompt.is_empty());
            assert_eq!(k.options.len(), 8);
        }
    }

    #[test]
    fn moments_follow_language_unless_edited() {
        let mut m = default_moments(Lang::Fr);
        m[1].label = "Mon déjeuner".into();
        relocalize_moments(&mut m, Lang::Fr, Lang::En);
        assert_eq!(m[0].label, "During work");
        assert_eq!(m[1].label, "Mon déjeuner");
        assert_eq!(m[1].text, default_moments(Lang::En)[1].text);
    }

    #[test]
    fn never_repeats_consecutively() {
        let lib = library(&AppState::default(), &[], Lang::Fr);
        let settings = Settings::default();
        let mut st = AppState::default();
        let mut prev = String::new();
        for _ in 0..200 {
            let c = pick(&lib, &settings, &mut st, &Pick::Reminder).unwrap();
            assert_ne!(c.id, prev);
            prev = c.id;
        }
    }

    #[test]
    fn favorites_mode_and_fallback() {
        let mut st = AppState::default();
        let mut settings = Settings::default();
        settings.selection = "favorites".into();
        // Aucun favori → toute la bibliothèque.
        let lib = library(&st, &[], Lang::Fr);
        assert!(pick(&lib, &settings, &mut st, &Pick::Reminder).is_some());
        st.favorites = vec!["verse-005".into()];
        let lib = library(&st, &[], Lang::Fr);
        for _ in 0..5 {
            assert_eq!(pick(&lib, &settings, &mut st, &Pick::Reminder).unwrap().id, "verse-005");
        }
    }

    #[test]
    fn personal_texts_and_disabled_builtin() {
        let mut st = AppState::default();
        st.disabled_builtin = builtin(Lang::Fr).iter().map(|c| c.id.clone()).collect();
        let mine = Content { id: "p1".into(), text_fr: Some("Mon texte".into()), enabled: true, ..Default::default() };
        let lib = library(&st, &[mine], Lang::Fr);
        let c = pick(&lib, &Settings::default(), &mut st, &Pick::Reminder).unwrap();
        assert_eq!(c.id, "p1");
        assert_eq!(c.kind, "personal");
    }

    #[test]
    fn sequential_order() {
        let mut st = AppState::default();
        let mut settings = Settings::default();
        settings.selection = "sequential".into();
        let lib = library(&st, &[], Lang::Fr);
        let a = pick(&lib, &settings, &mut st, &Pick::Reminder).unwrap();
        let b = pick(&lib, &settings, &mut st, &Pick::Reminder).unwrap();
        assert_eq!(a.id, lib[0].id);
        assert_eq!(b.id, lib[1].id);
    }
}

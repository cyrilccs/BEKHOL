//! API appelée par l'interface (invoke).

use crate::content::{self, KavanaFile, Pick};
use crate::engine::{Reminder, Shared};
use crate::i18n::{self, t};
use crate::model::{Content, Settings};
use crate::ui;
use serde::Serialize;
use tauri::{AppHandle, Manager, State, WebviewWindow};
use tauri_plugin_autostart::ManagerExt;

type R<T> = Result<T, String>;

#[tauri::command]
pub fn get_settings(core: State<Shared>) -> Settings {
    core.lock().unwrap().settings.clone()
}

#[tauri::command]
pub fn get_default_settings(core: State<Shared>) -> Settings {
    let c = core.lock().unwrap();
    let mut s = Settings { onboarding_done: true, language: c.settings.language.clone(), ..Default::default() };
    s.fixed = content::default_moments(c.lang());
    s
}

fn apply_settings(app: &AppHandle, core: &Shared, mut settings: Settings) -> R<()> {
    settings.fixed.retain(|f| crate::model::parse_hm(&f.time).is_some());
    for (i, f) in settings.fixed.iter_mut().enumerate() {
        if f.id.is_empty() {
            f.id = format!("fixed-{}-{i}", chrono::Local::now().timestamp_millis());
        }
    }
    let lang = {
        let mut c = core.lock().unwrap();
        // Moments the user has not edited follow the new language.
        content::relocalize_moments(&mut settings.fixed, c.lang(), i18n::resolve(&settings.language));
        c.store.save("settings.json", &settings)?;
        c.settings = settings.clone();
        c.reset_schedule();
        ui::refresh_tray(app, &c);
        c.lang()
    };
    // Démarrage automatique (§21 étape 7) : uniquement s'il change.
    let auto = app.autolaunch();
    if auto.is_enabled().unwrap_or(false) != settings.auto_start {
        let res = if settings.auto_start { auto.enable() } else { auto.disable() };
        res.map_err(|e| format!("{} : {e}", t(lang, "err_autostart")))?;
    }
    ui::ensure_light(app);
    Ok(())
}

// Les commandes qui créent des fenêtres sont `async` (évite un blocage sous Windows).
#[tauri::command]
pub async fn save_settings(app: AppHandle, core: State<'_, Shared>, settings: Settings) -> R<()> {
    apply_settings(&app, &core, settings)
}

#[tauri::command]
pub async fn finish_onboarding(app: AppHandle, core: State<'_, Shared>, mut settings: Settings) -> R<()> {
    settings.onboarding_done = true;
    {
        // Le message du matin commencera demain, pas juste après l'accueil.
        let mut c = core.lock().unwrap();
        if c.state.last_morning_date.is_none() {
            c.state.last_morning_date = Some(chrono::Local::now().date_naive());
            c.save_state();
        }
    }
    apply_settings(&app, &core, settings)
}

#[tauri::command]
pub fn get_library(core: State<Shared>) -> Vec<Content> {
    core.lock().unwrap().library()
}

/// Ajoute ou modifie un texte personnel (les textes intégrés ne sont pas
/// modifiables : on les duplique).
#[tauri::command]
pub fn save_personal_text(core: State<Shared>, mut text: Content) -> R<Content> {
    let has_text = [&text.text_fr, &text.text_he, &text.text_en]
        .iter()
        .any(|t| t.as_deref().is_some_and(|s| !s.trim().is_empty()));
    let lang = core.lock().unwrap().lang();
    if !has_text {
        return Err(t(lang, "err_empty").into());
    }
    if let Some(url) = &text.source_url {
        if !url.is_empty() && !url.starts_with("https://") {
            return Err(t(lang, "err_https").into());
        }
    }
    text.is_builtin = false;
    text.kind = "personal".into();
    if text.id.is_empty() || !text.id.starts_with("user-") {
        text.id = format!("user-{}", chrono::Local::now().timestamp_millis());
    }
    let mut c = core.lock().unwrap();
    match c.personal.texts.iter_mut().find(|t| t.id == text.id) {
        Some(t) => *t = text.clone(),
        None => c.personal.texts.push(text.clone()),
    }
    c.store.save("user_texts.json", &c.personal)?;
    Ok(text)
}

#[tauri::command]
pub fn delete_personal_text(core: State<Shared>, id: String) -> R<()> {
    let mut c = core.lock().unwrap();
    c.personal.texts.retain(|t| t.id != id);
    c.store.save("user_texts.json", &c.personal)
}

#[tauri::command]
pub fn set_favorite(core: State<Shared>, id: String, favorite: bool) -> R<()> {
    let mut c = core.lock().unwrap();
    if let Some(t) = c.personal.texts.iter_mut().find(|t| t.id == id) {
        t.favorite = favorite;
        return c.store.save("user_texts.json", &c.personal);
    }
    c.state.favorites.retain(|f| f != &id);
    if favorite {
        c.state.favorites.push(id);
    }
    c.save_state();
    Ok(())
}

#[tauri::command]
pub fn set_text_enabled(core: State<Shared>, id: String, enabled: bool) -> R<()> {
    let mut c = core.lock().unwrap();
    if let Some(t) = c.personal.texts.iter_mut().find(|t| t.id == id) {
        t.enabled = enabled;
        return c.store.save("user_texts.json", &c.personal);
    }
    c.state.disabled_builtin.retain(|f| f != &id);
    if !enabled {
        c.state.disabled_builtin.push(id);
    }
    c.save_state();
    Ok(())
}

/// Restaure les textes d'origine (réactive tous les textes intégrés).
/// Les textes personnels ne sont pas touchés.
#[tauri::command]
pub fn restore_builtin(core: State<Shared>) {
    let mut c = core.lock().unwrap();
    c.state.disabled_builtin.clear();
    c.save_state();
}

/// kind : "verse" | "thanks" | "reminder" | "favorites"
#[tauri::command]
pub fn pick_text(core: State<Shared>, kind: String) -> Option<Content> {
    let mut c = core.lock().unwrap();
    let lib = c.library();
    let settings = c.settings.clone();
    let picked = match kind.as_str() {
        "verse" => content::pick(&lib, &settings, &mut c.state, &Pick::Verse),
        "thanks" => content::pick(&lib, &settings, &mut c.state, &Pick::Thanks),
        _ => content::pick(&lib, &settings, &mut c.state, &Pick::Reminder),
    };
    c.state_dirty = true;
    picked
}

#[tauri::command]
pub fn get_kavana(core: State<Shared>) -> KavanaFile {
    let c = core.lock().unwrap();
    let mut k = content::kavana(c.lang());
    if let Some(custom) = c.settings.kavana_options.clone().filter(|o| !o.is_empty()) {
        k.options = custom;
    }
    k
}

#[tauri::command]
pub fn get_reminder(core: State<Shared>) -> Option<Reminder> {
    core.lock().unwrap().current.clone()
}

#[tauri::command]
pub async fn show_reminder_now(app: AppHandle) {
    ui::show_now(&app);
}

/// « Tester un rappel » avec les réglages affichés, même non enregistrés.
#[tauri::command]
pub async fn preview_reminder(app: AppHandle, core: State<'_, Shared>, settings: Settings) -> R<()> {
    let lang = i18n::resolve(&settings.language);
    let r = {
        let mut c = core.lock().unwrap();
        let lib = content::library(&c.state, &c.personal.texts, lang);
        let picked = content::pick(&lib, &settings, &mut c.state, &Pick::Reminder);
        c.state_dirty = true;
        picked.map(|p| Reminder::from_content(&p, settings.duration_seconds.max(5), lang))
    };
    let r = r.ok_or(t(lang, "err_no_text"))?;
    ui::present_with(&app, r, &settings, true);
    Ok(())
}

#[tauri::command]
pub async fn fit_reminder(app: AppHandle, delta: f64) -> bool {
    ui::fit_reminder(&app, delta)
}

#[derive(Serialize, serde::Deserialize)]
pub struct Tehilim {
    last: Option<u32>,
    favorites: Vec<u32>,
}

#[tauri::command]
pub fn get_tehilim(core: State<Shared>) -> Tehilim {
    let c = core.lock().unwrap();
    Tehilim { last: c.state.tehilim_last, favorites: c.state.tehilim_favorites.clone() }
}

#[tauri::command]
pub fn set_tehilim(core: State<Shared>, tehilim: Tehilim) {
    let mut c = core.lock().unwrap();
    c.state.tehilim_last = tehilim.last.filter(|n| (1..=150).contains(n));
    c.state.tehilim_favorites = tehilim.favorites.into_iter().filter(|n| (1..=150).contains(n)).collect();
    c.save_state();
}

#[tauri::command]
pub async fn open_view(app: AppHandle, view: String) {
    ui::open_main(&app, &view);
}

/// Clic sur la lumière : menu complet ; clic droit : paramètres / quitter.
#[tauri::command]
pub async fn light_menu(app: AppHandle, window: WebviewWindow, right: bool) -> R<()> {
    let menu = {
        let core = app.state::<Shared>();
        let c = core.lock().unwrap();
        if right { ui::build_short_menu(&app, &c) } else { ui::build_menu(&app, &c) }
    }
    .map_err(|e| e.to_string())?;
    window.popup_menu(&menu).map_err(|e| e.to_string())
}

#[derive(Serialize)]
pub struct AppInfo {
    version: String,
    /// Interface language in effect: "en" | "fr" | "he".
    lang: String,
    /// Operating system language, for the "automatic" choice.
    system_lang: String,
    morning_default: String,
    data_dir: String,
    paused_until: Option<i64>,
}

#[tauri::command]
pub fn app_info(app: AppHandle, core: State<Shared>) -> AppInfo {
    let c = core.lock().unwrap();
    AppInfo {
        version: app.package_info().version.to_string(),
        lang: c.lang().code().into(),
        system_lang: i18n::system_lang().code().into(),
        morning_default: content::morning_text(c.lang()),
        data_dir: c.store.path("").display().to_string(),
        paused_until: c.state.paused_until,
    }
}

#[tauri::command]
pub fn resume(app: AppHandle) {
    ui::set_pause(&app, None);
}

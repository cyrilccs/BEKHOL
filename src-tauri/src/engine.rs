//! Moteur de rappels centralisé (§28) : un tick toutes les 20 s, qui ne fait
//! que comparer des heures et lire trois indicateurs système.

use crate::content::{self, Pick};
use crate::i18n::{self, Lang};
use crate::model::{AppState, Content, Settings, UserTexts};
use crate::monitor::{self, SystemSnapshot};
use crate::morning::{self, Presence};
use crate::scheduler::{self, Due, GRACE};
use crate::store::Store;
use crate::ui;
use chrono::{Duration, Local, NaiveDateTime};
use serde::Serialize;
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

pub const TICK: std::time::Duration = std::time::Duration::from_secs(20);

pub struct Core {
    pub store: Store,
    pub settings: Settings,
    pub state: AppState,
    pub personal: UserTexts,
    /// Rappel affiché (lu par la fenêtre de rappel).
    pub current: Option<Reminder>,
    /// Fin de la pulsation de la lumière en cours (timestamp).
    pub pulse_until: i64,
    pub state_dirty: bool,
    last_check: Option<NaiveDateTime>,
}

pub type Shared = Mutex<Core>;

impl Core {
    pub fn load(store: Store) -> Self {
        let settings: Settings = store.load("settings.json");
        let state: AppState = store.load("state.json");
        let personal: UserTexts = store.load("user_texts.json");
        Self { store, settings, state, personal, current: None, pulse_until: 0, state_dirty: false, last_check: None }
    }

    pub fn save_state(&mut self) {
        if let Err(e) = self.store.save("state.json", &self.state) {
            eprintln!("[bekhol] sauvegarde de l'état impossible : {e}");
        }
        self.state_dirty = false;
    }

    /// Interface language currently in effect.
    pub fn lang(&self) -> Lang {
        i18n::resolve(&self.settings.language)
    }

    pub fn library(&self) -> Vec<Content> {
        content::library(&self.state, &self.personal.texts, self.lang())
    }

    pub fn is_paused(&self, now_ts: i64) -> bool {
        self.state.paused_until.is_some_and(|t| t > now_ts)
    }

    /// Le moteur repart de « maintenant » (après un changement de réglages).
    pub fn reset_schedule(&mut self) {
        self.last_check = None;
    }

    /// Construit le rappel à afficher pour un événement planifié.
    pub fn reminder_for(&mut self, due: &Due) -> Option<Reminder> {
        let lib = self.library();
        let lang = self.lang();
        let duration = self.settings.duration_seconds.max(5);
        if let Due::Fixed(id) = due {
            if let Some(f) = self.settings.fixed.iter().find(|f| &f.id == id).cloned() {
                if let Some(text) = f.text.filter(|t| !t.trim().is_empty()) {
                    return Some(Reminder::from_text(Some(f.label), text, duration));
                }
                if let Some(cat) = f.category {
                    let c = content::pick(&lib, &self.settings, &mut self.state, &Pick::Category(cat));
                    self.state_dirty = true;
                    return c.map(|c| Reminder::from_content(&c, duration, lang));
                }
            }
        }
        let c = content::pick(&lib, &self.settings, &mut self.state, &Pick::Reminder);
        self.state_dirty = true;
        c.map(|c| Reminder::from_content(&c, duration, lang))
    }

    pub fn morning_reminder(&self) -> Reminder {
        let lang = self.lang();
        let text = self.settings.morning.text.clone().filter(|t| !t.trim().is_empty()).unwrap_or_else(|| content::morning_text(lang));
        let title = i18n::t(lang, "morning_title").to_string();
        let mut r = Reminder::from_text(Some(title), text, self.settings.duration_seconds.max(45));
        r.morning = true;
        r
    }
}

/// Ce que la fenêtre de rappel affiche.
#[derive(Debug, Clone, Serialize, Default)]
pub struct Reminder {
    pub title: Option<String>,
    pub text_he: Option<String>,
    /// Text or translation in the interface language.
    pub text: Option<String>,
    pub reference: Option<String>,
    pub source_url: Option<String>,
    pub is_excerpt: bool,
    pub duration: u32,
    pub morning: bool,
    pub sound: bool,
}

impl Reminder {
    pub fn from_content(c: &Content, duration: u32, lang: Lang) -> Self {
        Self {
            title: c.title.clone(),
            text_he: c.text_he.clone(),
            text: content::local_text(c, lang),
            reference: c.reference.clone(),
            source_url: c.source_url.clone(),
            is_excerpt: c.is_excerpt,
            duration,
            ..Default::default()
        }
    }
    pub fn from_text(title: Option<String>, text: String, duration: u32) -> Self {
        Self { title, text: Some(text), duration, ..Default::default() }
    }
}

/// Pourquoi un rappel automatique n'est pas affiché.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Skip {
    Disabled,
    Onboarding,
    SessionLocked,
    UserAway,
    Paused,
    Busy,
    AlreadyShowing,
    Reading,
}

pub struct Context {
    pub snap: SystemSnapshot,
    pub paused: bool,
    pub showing: bool,
    pub reading: bool,
}

/// Contrôles communs à tout affichage automatique (§28). Jour et plage
/// horaire sont vérifiés par le planificateur.
pub fn guard(s: &Settings, cx: &Context) -> Result<(), Skip> {
    if !s.onboarding_done {
        return Err(Skip::Onboarding);
    }
    if cx.snap.session_locked {
        return Err(Skip::SessionLocked);
    }
    if cx.snap.idle_secs > u64::from(s.away_minutes) * 60 {
        return Err(Skip::UserAway);
    }
    if cx.paused {
        return Err(Skip::Paused);
    }
    if s.pause_when_fullscreen && cx.snap.busy {
        return Err(Skip::Busy);
    }
    if cx.showing {
        return Err(Skip::AlreadyShowing);
    }
    if cx.reading {
        return Err(Skip::Reading);
    }
    Ok(())
}

/// Garde-fous des rappels planifiés : les mêmes, plus l'interrupteur général.
pub fn guard_scheduled(s: &Settings, cx: &Context) -> Result<(), Skip> {
    if !s.reminders_enabled {
        return Err(Skip::Disabled);
    }
    guard(s, cx)
}

/// Fenêtre `(from, now]` à examiner, sans rattrapage ni doublon.
pub fn check_window(last: Option<NaiveDateTime>, now: NaiveDateTime) -> (NaiveDateTime, NaiveDateTime) {
    let floor = now - GRACE;
    match last {
        None => (now, now),
        // Horloge reculée de beaucoup (réglage manuel) : on repart de maintenant.
        Some(l) if l > now + Duration::hours(2) => (now, now),
        // Petit recul (heure d'hiver) : on ne rejoue pas l'heure déjà passée.
        Some(l) if l > now => (l, l),
        Some(l) => (l.max(floor), now),
    }
}

pub fn spawn(app: AppHandle) {
    std::thread::spawn(move || loop {
        tick(&app);
        std::thread::sleep(TICK);
    });
}

pub fn tick(app: &AppHandle) {
    let now_dt = Local::now();
    let now = now_dt.naive_local();
    let ts = now_dt.timestamp();
    let snap = monitor::snapshot();

    let shared = app.state::<Shared>();
    let mut core = shared.lock().unwrap();

    if core.state.paused_until.is_some_and(|t| t <= ts) {
        core.state.paused_until = None;
        core.save_state();
        ui::refresh_tray(app, &core);
    }

    let cx = Context {
        snap,
        paused: core.is_paused(ts),
        showing: app.get_webview_window(ui::REMINDER).is_some() || core.pulse_until > ts,
        reading: app.get_webview_window(ui::MAIN).is_some(),
    };

    let mut to_show = None;

    // 1. Message du matin (§9).
    let presence = Presence { session_locked: snap.session_locked, idle_secs: snap.idle_secs };
    if morning::should_show(&core.settings, core.state.last_morning_date, now, presence)
        && guard(&core.settings, &cx).is_ok()
    {
        core.state.last_morning_date = Some(now.date());
        core.save_state();
        to_show = Some(core.morning_reminder());
    }

    // 2. Rappels planifiés (§8).
    let (from, to) = check_window(core.last_check, now);
    core.last_check = Some(to);
    if to_show.is_none() {
        if let Some(event) = scheduler::choose(&scheduler::due_in(&core.settings, from, to)) {
            match guard_scheduled(&core.settings, &cx) {
                Ok(()) => to_show = core.reminder_for(&event.kind),
                Err(why) => eprintln!("[bekhol] rappel de {} non affiché : {why:?}", event.at.format("%H:%M")),
            }
        }
    }

    if core.state_dirty {
        core.save_state();
    }
    drop(core);

    if let Some(r) = to_show {
        ui::present(app, r, false);
    }
    ui::keep_light_on_screen(app);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dt(s: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M").unwrap()
    }

    fn ready() -> Settings {
        Settings { onboarding_done: true, ..Default::default() }
    }

    fn cx() -> Context {
        Context {
            snap: SystemSnapshot { idle_secs: 3, session_locked: false, busy: false },
            paused: false,
            showing: false,
            reading: false,
        }
    }

    #[test]
    fn guard_order_and_reasons() {
        let s = ready();
        assert_eq!(guard_scheduled(&s, &cx()), Ok(()));
        assert_eq!(guard_scheduled(&Settings { reminders_enabled: false, ..ready() }, &cx()), Err(Skip::Disabled));
        assert_eq!(guard(&Settings::default(), &cx()), Err(Skip::Onboarding));
        let mut c = cx();
        c.snap.session_locked = true;
        assert_eq!(guard(&s, &c), Err(Skip::SessionLocked));
        let mut c = cx();
        c.snap.idle_secs = 600;
        assert_eq!(guard(&s, &c), Err(Skip::UserAway));
        let mut c = cx();
        c.paused = true;
        assert_eq!(guard(&s, &c), Err(Skip::Paused));
        let mut c = cx();
        c.snap.busy = true;
        assert_eq!(guard(&s, &c), Err(Skip::Busy));
        assert_eq!(guard(&Settings { pause_when_fullscreen: false, ..ready() }, &c), Ok(()));
        let mut c = cx();
        c.showing = true;
        assert_eq!(guard(&s, &c), Err(Skip::AlreadyShowing), "jamais deux rappels concurrents");
    }

    #[test]
    fn check_window_never_replays_or_accumulates() {
        // Premier tick : rien n'est rattrapé.
        assert_eq!(check_window(None, dt("2026-12-07 10:00")), (dt("2026-12-07 10:00"), dt("2026-12-07 10:00")));
        // Tick normal.
        assert_eq!(
            check_window(Some(dt("2026-12-07 10:00")), dt("2026-12-07 10:01")),
            (dt("2026-12-07 10:00"), dt("2026-12-07 10:01"))
        );
        // Retour de veille : seule la tolérance est examinée.
        assert_eq!(
            check_window(Some(dt("2026-12-07 09:00")), dt("2026-12-07 14:00")),
            (dt("2026-12-07 13:58"), dt("2026-12-07 14:00"))
        );
        // Passage à l'heure d'hiver (03:00 → 02:00) : pas de rejeu.
        let (f, t) = check_window(Some(dt("2026-10-25 03:00")), dt("2026-10-25 02:00"));
        assert!(t <= f);
        // Horloge reculée d'un jour : on repart de maintenant.
        assert_eq!(
            check_window(Some(dt("2026-12-08 10:00")), dt("2026-12-07 10:00")),
            (dt("2026-12-07 10:00"), dt("2026-12-07 10:00"))
        );
    }

    #[test]
    fn fixed_reminder_with_own_text() {
        let dir = std::env::temp_dir().join(format!("bekhol-engine-{}", std::process::id()));
        let mut core = Core::load(Store::new(dir));
        core.settings.fixed[0].text = Some("Texte de l'horaire".into());
        let id = core.settings.fixed[0].id.clone();
        let r = core.reminder_for(&Due::Fixed(id)).unwrap();
        assert_eq!(r.text.as_deref(), Some("Texte de l'horaire"));
        let first = content::default_moments(core.lang()).remove(0);
        assert_eq!(r.title, Some(first.label));
        let r = core.reminder_for(&Due::Interval).unwrap();
        assert!(r.text.is_some() || r.text_he.is_some());
    }
}

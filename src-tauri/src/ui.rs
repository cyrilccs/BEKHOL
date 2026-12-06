//! Fenêtres, icône système et menus.
//! Seule la lumière (si activée) reste ouverte : les autres fenêtres sont
//! créées à la demande et détruites à la fermeture, pour limiter la mémoire.

use crate::engine::{Core, Reminder, Shared};
use crate::i18n::{self, t};
use crate::scheduler;
use chrono::{Datelike, Duration, Local, NaiveTime, TimeZone};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{TrayIconBuilder, TrayIconEvent};
use crate::model::Settings;
use tauri::{AppHandle, Emitter, LogicalSize, Manager, Monitor, PhysicalPosition, Runtime, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use tauri_plugin_notification::NotificationExt;

pub const LIGHT: &str = "light";
pub const REMINDER: &str = "reminder";
pub const MAIN: &str = "main";
/// Arguments WebView2 communs à toutes les fenêtres (ils doivent être identiques).
/// Le rendu logiciel évite le processus GPU : bien plus léger pour une si petite interface.
const BROWSER_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --disable-gpu --disable-gpu-compositing";
const TRAY: &str = "tray";

/// Fenêtre de la lumière : la lumière + la place des halos.
fn light_window_size(size: u32) -> f64 {
    f64::from(size.clamp(16, 96)) * 2.5
}

// ---------------------------------------------------------------- lumière

pub fn ensure_light(app: &AppHandle) {
    let (light, pos) = {
        let core = app.state::<Shared>();
        let core = core.lock().unwrap();
        (core.settings.light.clone(), core.state.light_pos)
    };
    let existing = app.get_webview_window(LIGHT);
    if !light.enabled {
        if let Some(w) = existing {
            let _ = w.destroy();
        }
        return;
    }
    let side = light_window_size(light.size);
    if let Some(w) = existing {
        let _ = w.set_always_on_top(light.always_on_top);
        let _ = w.set_min_size(Some(tauri::LogicalSize::new(side, side)));
        let _ = w.set_size(tauri::LogicalSize::new(side, side));
        let _ = w.emit("light-settings", &light);
        return;
    }
    let built = WebviewWindowBuilder::new(app, LIGHT, WebviewUrl::App("light.html".into()))
        .additional_browser_args(BROWSER_ARGS)
        .title("BEKHOL")
        .inner_size(side, side)
        // Sans taille minimale explicite, Windows impose ~136 px de large.
        .min_inner_size(side, side)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .resizable(false)
        .skip_taskbar(true)
        .always_on_top(light.always_on_top)
        .focusable(false)
        .focused(false)
        .visible(false)
        .build();
    match built {
        Ok(w) => {
            match pos.filter(|p| point_on_screen(app, p.x, p.y)) {
                Some(p) => {
                    let _ = w.set_position(PhysicalPosition::new(p.x, p.y));
                }
                None => place_default(app, &w),
            }
            let _ = w.show();
        }
        Err(e) => eprintln!("[bekhol] lumière : {e}"),
    }
}

fn point_on_screen(app: &AppHandle, x: i32, y: i32) -> bool {
    app.available_monitors().unwrap_or_default().iter().any(|m| {
        let (p, s) = (m.position(), m.size());
        x >= p.x && y >= p.y && x < p.x + s.width as i32 - 8 && y < p.y + s.height as i32 - 8
    })
}

/// Place une fenêtre en bas à droite de la zone de travail d'un écran.
/// Deux passes : en arrivant sur un écran d'une autre échelle (ex. portable
/// à 150 %), Windows redimensionne la fenêtre ; on la recale avec sa vraie taille.
fn place_bottom_right<R: Runtime>(w: &WebviewWindow<R>, m: &Monitor, margin: f64) {
    let wa = m.work_area();
    let margin = (margin * m.scale_factor()) as i32;
    for _ in 0..2 {
        if let Ok(size) = w.outer_size() {
            let x = wa.position.x + wa.size.width as i32 - size.width as i32 - margin;
            let y = wa.position.y + wa.size.height as i32 - size.height as i32 - margin;
            let _ = w.set_position(PhysicalPosition::new(x.max(wa.position.x), y.max(wa.position.y)));
        }
    }
}

/// En bas à droite de l'écran principal, au-dessus de la barre des tâches.
fn place_default<R: Runtime>(app: &AppHandle<R>, w: &WebviewWindow<R>) {
    if let Ok(Some(m)) = app.primary_monitor() {
        place_bottom_right(w, &m, 24.0);
    }
}

/// Si l'écran de la lumière a été débranché, la ramener sur l'écran principal.
pub fn keep_light_on_screen(app: &AppHandle) {
    if let Some(w) = app.get_webview_window(LIGHT) {
        if let Ok(p) = w.outer_position() {
            if !point_on_screen(app, p.x, p.y) {
                place_default(app, &w);
            }
        }
    }
}

// ---------------------------------------------------------------- rappels

/// Affiche un rappel selon les modes enregistrés. `manual` : demandé par
/// l'utilisateur (menu) — toujours visible sous forme de texte.
pub fn present(app: &AppHandle, r: Reminder, manual: bool) {
    let settings = app.state::<Shared>().lock().unwrap().settings.clone();
    present_with(app, r, &settings, manual);
}

/// Affiche un rappel avec des réglages donnés (aussi pour l'aperçu des
/// réglages non encore enregistrés).
pub fn present_with(app: &AppHandle, mut r: Reminder, s: &Settings, manual: bool) {
    let modes = &s.modes;
    // Sans aucune forme visible, un rappel demandé s'affiche quand même en texte.
    let nothing_visible = !(modes.text || (modes.light && s.light.enabled) || modes.system);
    let show_text = modes.text || r.morning || (manual && nothing_visible);
    r.sound = modes.sound;

    if modes.light && s.light.enabled {
        if let Some(w) = app.get_webview_window(LIGHT) {
            let _ = w.emit("pulse", serde_json::json!({ "seconds": r.duration, "animate": s.light.animate, "sound": modes.sound && !show_text }));
            app.state::<Shared>().lock().unwrap().pulse_until = Local::now().timestamp() + i64::from(r.duration);
        }
    }
    if modes.system {
        let body = r.text.clone().or(r.text_he.clone()).unwrap_or_default();
        let title = r.title.clone().unwrap_or_else(|| crate::brand::APP_NAME.into());
        let _ = app.notification().builder().title(title).body(body).show();
    }
    if show_text {
        app.state::<Shared>().lock().unwrap().current = Some(r.clone());
        open_reminder(app, &r);
    }
}

/// Écran du rappel : celui de la lumière, sinon celui de la souris.
fn reminder_monitor(app: &AppHandle) -> Option<Monitor> {
    app.get_webview_window(LIGHT)
        .and_then(|l| l.current_monitor().ok().flatten())
        .or_else(|| app.cursor_position().ok().and_then(|p| app.monitor_from_point(p.x, p.y).ok().flatten()))
        .or_else(|| app.primary_monitor().ok().flatten())
}

const REMINDER_WIDTH: f64 = 400.0;

fn open_reminder(app: &AppHandle, r: &Reminder) {
    if let Some(w) = app.get_webview_window(REMINDER) {
        let _ = w.emit("reminder", r);
        return;
    }
    let built = WebviewWindowBuilder::new(app, REMINDER, WebviewUrl::App("reminder.html".into()))
        .additional_browser_args(BROWSER_ARGS)
        .title("BEKHOL")
        .inner_size(REMINDER_WIDTH, if r.morning { 300.0 } else { 190.0 })
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .resizable(false)
        .skip_taskbar(true)
        .always_on_top(true)
        .focusable(false)
        .focused(false)
        .visible(false)
        .build();
    match built {
        Ok(win) => {
            if let Some(m) = reminder_monitor(app) {
                place_bottom_right(&win, &m, 16.0);
            }
            let _ = win.show();
        }
        Err(e) => eprintln!("[bekhol] fenêtre de rappel : {e}"),
    }
}

/// La fenêtre de rappel grandit (ou rétrécit) de `delta` pixels logiques,
/// mesurés par la page elle-même : relatif à la taille réelle, donc juste
/// quelle que soit l'échelle de l'écran. Ancrée en bas à droite.
/// Renvoie `false` si la taille n'a pas changé (limite atteinte).
pub fn fit_reminder(app: &AppHandle, delta: f64) -> bool {
    let Some(w) = app.get_webview_window(REMINDER) else { return false };
    let (Ok(size), Ok(scale)) = (w.inner_size(), w.scale_factor()) else { return false };
    let current = f64::from(size.height) / scale;
    let h = (current + delta).clamp(110.0, 560.0).round();
    if (h - current).abs() < 1.0 {
        return false;
    }
    let _ = w.set_size(LogicalSize::new(REMINDER_WIDTH, h));
    if let Ok(Some(m)) = w.current_monitor() {
        place_bottom_right(&w, &m, 16.0);
    }
    true
}

pub fn show_now(app: &AppHandle) {
    let r = {
        let shared = app.state::<Shared>();
        let mut core = shared.lock().unwrap();
        let r = core.reminder_for(&scheduler::Due::Interval);
        core.save_state();
        r
    };
    if let Some(r) = r {
        present(app, r, true);
    }
}

// ---------------------------------------------------------------- fenêtre principale

pub fn open_main(app: &AppHandle, view: &str) {
    if let Some(w) = app.get_webview_window(MAIN) {
        let _ = w.emit("navigate", view);
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
        return;
    }
    // Taille confortable, sans dépasser l'écran (portable à forte échelle).
    let (mut w, mut h) = (960.0, 720.0);
    if let Ok(Some(m)) = app.primary_monitor() {
        let wa = m.work_area();
        let sf = m.scale_factor();
        w = f64::min(w, wa.size.width as f64 / sf - 40.0);
        h = f64::min(h, wa.size.height as f64 / sf - 40.0);
    }
    let url = format!("main.html#{view}");
    let built = WebviewWindowBuilder::new(app, MAIN, WebviewUrl::App(url.into()))
        .additional_browser_args(BROWSER_ARGS)
        .title(crate::brand::APP_NAME)
        .inner_size(w, h)
        .min_inner_size(520.0, 420.0)
        .center()
        .build();
    if let Err(e) = built {
        eprintln!("[bekhol] fenêtre principale : {e}");
    }
}

// ---------------------------------------------------------------- menus

/// Menu commun à l'icône système et à la lumière (§14).
/// N'y figurent que des fonctions réellement disponibles.
pub fn build_menu<R: Runtime, M: Manager<R>>(app: &M, core: &Core) -> tauri::Result<Menu<R>> {
    let now = Local::now();
    let lang = core.lang();
    let paused = core.is_paused(now.timestamp());
    let item = |id: &str, key: &str| MenuItem::with_id(app, id, t(lang, key), true, None::<&str>);

    let status = if paused {
        match core.state.paused_until {
            Some(i64::MAX) => t(lang, "paused").to_string(),
            Some(ts) => match Local.timestamp_opt(ts, 0).single() {
                Some(d) => format!("{} {}", t(lang, "paused_until"), d.format("%H:%M")),
                None => t(lang, "paused").into(),
            },
            None => String::new(),
        }
    } else if !core.settings.reminders_enabled {
        t(lang, "reminders_off").into()
    } else {
        match scheduler::next_after(&core.settings, now.naive_local()) {
            Some(n) if n.date() == now.date_naive() => format!("{} {}", t(lang, "next"), n.format("%H:%M")),
            Some(n) => format!(
                "{} {} {}",
                t(lang, "next"),
                i18n::day_name(lang, n.weekday().num_days_from_sunday()),
                n.format("%H:%M")
            ),
            None => t(lang, "none_planned").into(),
        }
    };
    let status = MenuItem::with_id(app, "status", status, false, None::<&str>)?;

    let pause: Submenu<R> = if paused {
        Submenu::with_items(app, t(lang, "pause"), true, &[&item("resume", "resume")?])?
    } else {
        Submenu::with_items(
            app,
            t(lang, "pause_menu"),
            true,
            &[
                &item("pause:15", "p15")?,
                &item("pause:30", "p30")?,
                &item("pause:60", "p60")?,
                &item("pause:120", "p120")?,
                &item("pause:tomorrow", "tomorrow")?,
                &item("pause:forever", "forever")?,
            ],
        )?
    };
    let sep = || PredefinedMenuItem::separator(app);

    Menu::with_items(
        app,
        &[
            &status,
            &sep()?,
            &item("verse", "verse")?,
            &item("tehilim", "tehilim")?,
            &item("thanks", "thanks")?,
            &item("kavana", "kavana")?,
            &item("favorites", "favorites")?,
            &item("show_now", "show_now")?,
            &sep()?,
            &pause,
            &item("settings", "settings")?,
            &item("help", "help")?,
            &item("about", "about")?,
            &sep()?,
            &item("quit", "quit")?,
        ],
    )
}

/// Menu du clic droit sur la lumière : paramètres et fermeture (§14).
pub fn build_short_menu<R: Runtime, M: Manager<R>>(app: &M, core: &Core) -> tauri::Result<Menu<R>> {
    let lang = core.lang();
    Menu::with_items(
        app,
        &[
            &MenuItem::with_id(app, "settings", t(lang, "settings"), true, None::<&str>)?,
            &MenuItem::with_id(app, "hide_light", t(lang, "hide_light"), true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "quit", t(lang, "quit"), true, None::<&str>)?,
        ],
    )
}

pub fn create_tray(app: &AppHandle) -> tauri::Result<()> {
    let menu = {
        let core = app.state::<Shared>();
        let core = core.lock().unwrap();
        build_menu(app, &core)?
    };
    let mut tray = TrayIconBuilder::with_id(TRAY).tooltip(crate::brand::APP_NAME).menu(&menu).show_menu_on_left_click(true);
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.on_tray_icon_event(|tray, event| {
        // Survol : le menu est reconstruit pour afficher le prochain rappel à jour.
        if let TrayIconEvent::Enter { .. } = event {
            let app = tray.app_handle();
            refresh_tray(app, &app.state::<Shared>().lock().unwrap());
        }
    })
    .build(app)?;
    Ok(())
}

pub fn refresh_tray(app: &AppHandle, core: &Core) {
    if let (Some(tray), Ok(menu)) = (app.tray_by_id(TRAY), build_menu(app, core)) {
        let _ = tray.set_menu(Some(menu));
    }
}

pub fn handle_menu(app: &AppHandle, id: &str) {
    match id {
        "verse" | "tehilim" | "thanks" | "kavana" | "favorites" | "settings" | "help" | "about" => open_main(app, id),
        "show_now" => show_now(app),
        "resume" => set_pause(app, None),
        "hide_light" => {
            let shared = app.state::<Shared>();
            let mut core = shared.lock().unwrap();
            core.settings.light.enabled = false;
            let _ = core.store.save("settings.json", &core.settings);
            drop(core);
            ensure_light(app);
        }
        "quit" => {
            app.state::<Shared>().lock().unwrap().save_state();
            app.exit(0);
        }
        other => {
            if let Some(what) = other.strip_prefix("pause:") {
                let now = Local::now();
                let until = match what {
                    "forever" => i64::MAX,
                    "tomorrow" => {
                        // Demain à l'heure minimale du matin.
                        let core = app.state::<Shared>();
                        let hm = core.lock().unwrap().settings.morning.earliest_time.clone();
                        let t = NaiveTime::parse_from_str(&hm, "%H:%M").unwrap_or(NaiveTime::from_hms_opt(5, 0, 0).unwrap());
                        let d = now.date_naive() + Duration::days(1);
                        Local.from_local_datetime(&d.and_time(t)).earliest().map(|x| x.timestamp()).unwrap_or(now.timestamp() + 86_400)
                    }
                    m => now.timestamp() + m.parse::<i64>().unwrap_or(15) * 60,
                };
                set_pause(app, Some(until));
            }
        }
    }
}

pub fn set_pause(app: &AppHandle, until: Option<i64>) {
    let shared = app.state::<Shared>();
    let mut core = shared.lock().unwrap();
    core.state.paused_until = until;
    core.save_state();
    refresh_tray(app, &core);
    drop(core);
    let _ = app.emit("pause-changed", until);
}

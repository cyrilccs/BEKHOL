// Pas de console en version publiée.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod brand;
mod commands;
mod content;
mod engine;
mod i18n;
mod model;
mod monitor;
mod morning;
mod scheduler;
mod store;
mod ui;

use engine::{Core, Shared};
use model::LightPos;
use std::sync::Mutex;
use tauri::{Manager, RunEvent, WindowEvent};

fn main() {
    let app = tauri::Builder::default()
        // Une seule instance : relancer l'app ouvre les paramètres.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| ui::open_main(app, "settings")))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, Some(vec!["--autostart"])))
        .setup(|app| {
            // macOS: a menu bar app, without a Dock icon (like the Windows tray).
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            let dir = app.path().app_data_dir()?;
            app.manage::<Shared>(Mutex::new(Core::load(store::Store::new(dir))));
            let handle = app.handle().clone();
            ui::create_tray(&handle)?;
            ui::ensure_light(&handle);
            let (onboarded, auto_start) = {
                let c = app.state::<Shared>();
                let c = c.lock().unwrap();
                (c.settings.onboarding_done, c.settings.auto_start)
            };
            if !onboarded {
                ui::open_main(&handle, "onboarding");
            }
            // Réenregistre le démarrage automatique avec le chemin actuel de
            // l'exécutable (après installation, mise à jour ou déplacement).
            if auto_start && !cfg!(debug_assertions) {
                use tauri_plugin_autostart::ManagerExt;
                let _ = app.autolaunch().enable();
            }
            engine::spawn(handle);
            Ok(())
        })
        .on_menu_event(|app, event| ui::handle_menu(app, event.id().as_ref()))
        .on_window_event(|window, event| {
            // Position de la lumière mémorisée (enregistrée au tick suivant).
            if let (ui::LIGHT, WindowEvent::Moved(p)) = (window.label(), event) {
                let core = window.state::<Shared>();
                let mut c = core.lock().unwrap();
                c.state.light_pos = Some(LightPos { x: p.x, y: p.y });
                c.state_dirty = true;
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_settings,
            commands::get_default_settings,
            commands::save_settings,
            commands::finish_onboarding,
            commands::get_library,
            commands::save_personal_text,
            commands::delete_personal_text,
            commands::set_favorite,
            commands::set_text_enabled,
            commands::restore_builtin,
            commands::pick_text,
            commands::get_kavana,
            commands::get_reminder,
            commands::show_reminder_now,
            commands::open_view,
            commands::light_menu,
            commands::app_info,
            commands::resume,
            commands::preview_reminder,
            commands::fit_reminder,
            commands::get_tehilim,
            commands::set_tehilim,
        ])
        .build(tauri::generate_context!())
        .expect("BEKHOL failed to start");

    app.run(|app, event| {
        // L'application vit dans la zone de notification : fermer la
        // dernière fenêtre ne la quitte pas. Seul « Quitter » le fait.
        if let RunEvent::ExitRequested { api, code, .. } = event {
            if code.is_none() {
                api.prevent_exit();
            } else if let Some(core) = app.try_state::<Shared>() {
                core.lock().unwrap().save_state();
            }
        }
    });
}

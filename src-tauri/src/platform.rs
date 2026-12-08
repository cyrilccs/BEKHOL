//! Démarrage automatique et notifications système.
//! La version Microsoft Store (MSIX) a son registre isolé : la clé `Run` et
//! l'identifiant de notification classiques n'y fonctionnent pas, on passe donc
//! par les API Windows prévues pour les applications empaquetées.

use tauri::AppHandle;
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_notification::NotificationExt;

/// Aligne le démarrage automatique sur le réglage.
pub fn set_autostart(app: &AppHandle, on: bool) -> Result<(), String> {
    #[cfg(windows)]
    if msix::is_packaged() {
        return msix::set_autostart(on);
    }
    let auto = app.autolaunch();
    if auto.is_enabled().unwrap_or(false) == on {
        return Ok(());
    }
    if on { auto.enable() } else { auto.disable() }.map_err(|e| e.to_string())
}

/// Au lancement : réenregistre le chemin actuel de l'exécutable (après
/// installation, mise à jour ou déplacement). En MSIX, active la tâche
/// si les réglages viennent de la version .exe ; un refus fait dans Windows est respecté.
pub fn refresh_autostart(app: &AppHandle) {
    #[cfg(windows)]
    if msix::is_packaged() {
        std::thread::spawn(|| msix::set_autostart(true));
        return;
    }
    let _ = app.autolaunch().enable();
}

pub fn notify(app: &AppHandle, title: &str, body: &str) {
    #[cfg(windows)]
    if msix::is_packaged() {
        if let Err(e) = msix::notify(title, body) {
            eprintln!("[bekhol] notification : {e}");
        }
        return;
    }
    let _ = app.notification().builder().title(title).body(body).show();
}

#[cfg(windows)]
mod msix {
    use windows::{
        core::{Result, HSTRING},
        ApplicationModel::{Package, StartupTask, StartupTaskState as State},
        UI::Notifications::{ToastNotification, ToastNotificationManager, ToastTemplateType},
    };

    /// Même identifiant que `TaskId` dans msix/AppxManifest.xml.
    const TASK_ID: &str = "BekholStartup";

    pub fn is_packaged() -> bool {
        Package::Current().is_ok()
    }

    pub fn set_autostart(on: bool) -> std::result::Result<(), String> {
        // Attente bloquante : jamais sur le fil de l'interface.
        let state = std::thread::spawn(move || -> Result<State> {
            let task = StartupTask::GetAsync(&HSTRING::from(TASK_ID))?.join()?;
            if on {
                task.RequestEnableAsync()?.join()
            } else {
                task.Disable()?;
                task.State()
            }
        })
        .join()
        .map_err(|_| "StartupTask".to_string())?
        .map_err(|e| e.to_string())?;
        // Désactivé par l'utilisateur dans Windows : seul Windows peut le réactiver.
        if on && state != State::Enabled && state != State::EnabledByPolicy {
            return Err("Windows → Settings → Apps → Startup → BEKHOL".into());
        }
        Ok(())
    }

    pub fn notify(title: &str, body: &str) -> Result<()> {
        let xml = ToastNotificationManager::GetTemplateContent(ToastTemplateType::ToastText02)?;
        let lines = xml.GetElementsByTagName(&HSTRING::from("text"))?;
        for (i, s) in [title, body].into_iter().enumerate() {
            lines.Item(i as u32)?.AppendChild(&xml.CreateTextNode(&HSTRING::from(s))?)?;
        }
        ToastNotificationManager::CreateToastNotifier()?.Show(&ToastNotification::CreateToastNotification(&xml)?)
    }
}

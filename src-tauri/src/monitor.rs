//! Lectures ponctuelles de l'état du système, sans hook ni enregistrement
//! d'activité (§29) : seul le délai depuis la dernière entrée est lu.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SystemSnapshot {
    pub idle_secs: u64,
    pub session_locked: bool,
    /// Application plein écran, jeu D3D ou mode présentation.
    pub busy: bool,
}

#[cfg(windows)]
pub fn snapshot() -> SystemSnapshot {
    SystemSnapshot { idle_secs: win::idle_secs(), session_locked: win::session_locked(), busy: win::busy() }
}

/// macOS / Linux : pas encore implémenté (Windows d'abord).
/// Valeurs neutres : utilisateur présent, session ouverte.
#[cfg(not(windows))]
pub fn snapshot() -> SystemSnapshot {
    SystemSnapshot { idle_secs: 0, session_locked: false, busy: false }
}

#[cfg(windows)]
mod win {
    use windows_sys::Win32::{
        System::RemoteDesktop::{
            WTSFreeMemory, WTSQuerySessionInformationW, WTSSessionInfoEx, WTSINFOEXW, WTS_CURRENT_SERVER_HANDLE,
            WTS_CURRENT_SESSION, WTS_SESSIONSTATE_LOCK,
        },
        System::SystemInformation::GetTickCount,
        UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO},
        UI::Shell::{
            SHQueryUserNotificationState, QUNS_BUSY, QUNS_NOT_PRESENT, QUNS_PRESENTATION_MODE,
            QUNS_RUNNING_D3D_FULL_SCREEN,
        },
    };

    pub fn idle_secs() -> u64 {
        let mut info = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
        // SAFETY : structure initialisée avec sa taille, comme l'exige l'API.
        if unsafe { GetLastInputInfo(&mut info) } == 0 {
            return 0;
        }
        let now = unsafe { GetTickCount() };
        (now.wrapping_sub(info.dwTime) / 1000) as u64
    }

    pub fn session_locked() -> bool {
        let mut buf: *mut u16 = std::ptr::null_mut();
        let mut len = 0u32;
        // SAFETY : la mémoire renvoyée est libérée par WTSFreeMemory.
        let ok = unsafe {
            WTSQuerySessionInformationW(WTS_CURRENT_SERVER_HANDLE, WTS_CURRENT_SESSION, WTSSessionInfoEx, &mut buf, &mut len)
        };
        if ok == 0 || buf.is_null() {
            return notification_state() == QUNS_NOT_PRESENT;
        }
        let locked = unsafe {
            let info = &*(buf as *const WTSINFOEXW);
            info.Level == 1 && info.Data.WTSInfoExLevel1.SessionFlags as u32 == WTS_SESSIONSTATE_LOCK
        };
        unsafe { WTSFreeMemory(buf.cast()) };
        locked
    }

    fn notification_state() -> i32 {
        let mut state = 0;
        // SAFETY : simple écriture d'un entier.
        if unsafe { SHQueryUserNotificationState(&mut state) } < 0 {
            return 0;
        }
        state
    }

    pub fn busy() -> bool {
        matches!(notification_state(), QUNS_BUSY | QUNS_RUNNING_D3D_FULL_SCREEN | QUNS_PRESENTATION_MODE)
    }
}

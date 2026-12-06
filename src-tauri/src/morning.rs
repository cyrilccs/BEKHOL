//! Détection du début de journée (§9).
//!
//! Plutôt que d'interpréter chaque événement système, une seule règle est
//! évaluée à chaque tick : nouvelle date locale, heure minimale atteinte,
//! session déverrouillée, activité humaine récente, pas encore affiché
//! aujourd'hui.
//! Elle couvre démarrage, ouverture de session, déverrouillage, sortie de
//! veille, PC resté allumé la nuit et première activité du jour.

use crate::model::{parse_hm, Settings};
use chrono::{Datelike, NaiveDate, NaiveDateTime, Timelike};

/// Une entrée clavier/souris il y a moins de ce délai = présence humaine.
pub const ACTIVE_SECS: u64 = 60;

#[derive(Debug, Clone, Copy)]
pub struct Presence {
    pub session_locked: bool,
    pub idle_secs: u64,
}

impl Presence {
    pub fn is_active(&self) -> bool {
        !self.session_locked && self.idle_secs < ACTIVE_SECS
    }
}

pub fn should_show(s: &Settings, last_shown: Option<NaiveDate>, now: NaiveDateTime, p: Presence) -> bool {
    let earliest = parse_hm(&s.morning.earliest_time).unwrap_or(5 * 60);
    let minutes = now.hour() * 60 + now.minute();
    let weekday = now.date().weekday().num_days_from_sunday() as u8;
    s.morning.enabled
        && s.active_days.contains(&weekday)
        && last_shown.is_none_or(|d| d < now.date())
        && minutes >= earliest
        && p.is_active()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dt(s: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M").unwrap()
    }
    const ACTIVE: Presence = Presence { session_locked: false, idle_secs: 2 };
    const LOCKED: Presence = Presence { session_locked: true, idle_secs: 2 };
    const NOBODY: Presence = Presence { session_locked: false, idle_secs: 3600 };

    /// Simule le moteur : évalue la règle et enregistre la date si affiché.
    struct Sim {
        s: Settings,
        last: Option<NaiveDate>,
        shown: u32,
    }
    impl Sim {
        fn new() -> Self {
            Self { s: Settings::default(), last: None, shown: 0 }
        }
        fn tick(&mut self, now: &str, p: Presence) -> bool {
            let now = dt(now);
            let show = should_show(&self.s, self.last, now, p);
            if show {
                self.last = Some(now.date());
                self.shown += 1;
            }
            show
        }
    }

    #[test]
    fn case_a_startup_at_8() {
        let mut m = Sim::new();
        assert!(m.tick("2026-12-07 08:00", ACTIVE));
    }

    #[test]
    fn case_b_left_on_overnight_unlock_at_8() {
        let mut m = Sim::new();
        assert!(m.tick("2026-12-06 09:00", ACTIVE)); // veille
        assert!(!m.tick("2026-12-07 03:00", LOCKED)); // nuit, verrouillé
        assert!(!m.tick("2026-12-07 07:59", LOCKED));
        assert!(m.tick("2026-12-07 08:00", ACTIVE)); // déverrouillage
    }

    #[test]
    fn case_c_back_from_lunch() {
        let mut m = Sim::new();
        assert!(m.tick("2026-12-07 08:00", ACTIVE));
        assert!(!m.tick("2026-12-07 12:30", LOCKED));
        assert!(!m.tick("2026-12-07 14:00", ACTIVE));
    }

    #[test]
    fn case_d_restart_same_day_uses_persisted_date() {
        let mut m = Sim::new();
        assert!(m.tick("2026-12-07 08:00", ACTIVE));
        // Redémarrage : seule la date persistée survit.
        let persisted = m.last;
        let mut after = Sim::new();
        after.last = persisted;
        assert!(!after.tick("2026-12-07 15:00", ACTIVE));
    }

    #[test]
    fn case_e_session_open_all_night_first_activity_next_day() {
        let mut m = Sim::new();
        assert!(m.tick("2026-12-06 08:00", ACTIVE));
        assert!(!m.tick("2026-12-06 23:00", NOBODY));
        assert!(!m.tick("2026-12-07 06:30", NOBODY)); // personne
        assert!(m.tick("2026-12-07 07:45", ACTIVE)); // première activité
        assert_eq!(m.shown, 2);
    }

    #[test]
    fn case_f_wake_without_human_waits() {
        let mut m = Sim::new();
        assert!(!m.tick("2026-12-07 06:00", NOBODY)); // sortie de veille automatique
        assert!(!m.tick("2026-12-07 06:30", NOBODY));
        assert!(m.tick("2026-12-07 07:10", ACTIVE));
    }

    #[test]
    fn not_before_earliest_time_even_after_midnight_work() {
        let mut m = Sim::new();
        assert!(m.tick("2026-12-06 08:00", ACTIVE));
        assert!(!m.tick("2026-12-07 00:30", ACTIVE));
        assert!(!m.tick("2026-12-07 04:59", ACTIVE));
        assert!(m.tick("2026-12-07 05:00", ACTIVE));
    }

    #[test]
    fn works_again_next_day_and_respects_disable_and_days() {
        let mut m = Sim::new();
        assert!(m.tick("2026-12-07 08:00", ACTIVE));
        assert!(m.tick("2026-12-08 08:00", ACTIVE));
        m.s.morning.enabled = false;
        assert!(!m.tick("2026-12-09 08:00", ACTIVE));
        m.s.morning.enabled = true;
        m.s.active_days = vec![1, 2, 3, 4, 5];
        assert!(!m.tick("2026-12-12 08:00", ACTIVE)); // samedi
    }
}

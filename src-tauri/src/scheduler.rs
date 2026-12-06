//! Calcul pur des rappels dus (§8). Aucune dépendance au système :
//! l'heure est toujours passée en paramètre.
//!
//! Le moteur interroge `due_in(from, to]` à chaque tick avec
//! `from = max(dernier contrôle, maintenant − tolérance)` : un rappel plus
//! ancien que la tolérance (PC éteint, veille…) n'est jamais vu, donc
//! jamais rattrapé (§8.6).

use crate::model::{parse_hm, Settings};
use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime, NaiveTime};

/// Tolérance au-delà de laquelle un rappel est considéré manqué.
pub const GRACE: Duration = Duration::minutes(2);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Due {
    Interval,
    Fixed(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DueEvent {
    pub at: NaiveDateTime,
    pub kind: Due,
}

fn weekday(d: NaiveDate) -> u8 {
    d.weekday().num_days_from_sunday() as u8
}

fn at(d: NaiveDate, minutes: u32) -> NaiveDateTime {
    d.and_time(NaiveTime::from_hms_opt(minutes / 60, minutes % 60, 0).unwrap())
}

/// Tous les rappels dont l'heure est dans `(from, to]`, triés.
pub fn due_in(s: &Settings, from: NaiveDateTime, to: NaiveDateTime) -> Vec<DueEvent> {
    let mut out = Vec::new();
    if to <= from {
        return out;
    }
    let mut day = from.date();
    while day <= to.date() {
        let wd = weekday(day);
        let mut push = |t: NaiveDateTime, kind: Due| {
            if t > from && t <= to {
                out.push(DueEvent { at: t, kind });
            }
        };

        // Rappels par intervalle, alignés sur le début de la plage horaire.
        // Le premier tombe un intervalle après le début (le matin a son message).
        if s.interval_minutes > 0 && s.active_days.contains(&wd) {
            if let (Some(start), Some(end)) = (parse_hm(&s.window_start), parse_hm(&s.window_end)) {
                let mut t = start + s.interval_minutes;
                while start < end && t <= end {
                    push(at(day, t), Due::Interval);
                    t += s.interval_minutes;
                }
            }
        }

        // Rappels à heures fixes : indépendants de la plage et de l'intervalle.
        for f in s.fixed.iter().filter(|f| f.enabled) {
            let days = if f.days.is_empty() { &s.active_days } else { &f.days };
            if let (true, Some(t)) = (days.contains(&wd), parse_hm(&f.time)) {
                push(at(day, t), Due::Fixed(f.id.clone()));
            }
        }

        day = day.succ_opt().unwrap();
    }
    out.sort_by_key(|e| e.at);
    out
}

/// Parmi des rappels simultanés ou rapprochés, n'en garder qu'un seul :
/// le plus récent, en préférant un horaire fixe (texte choisi) à l'intervalle.
pub fn choose(events: &[DueEvent]) -> Option<DueEvent> {
    let last_at = events.last()?.at;
    let same: Vec<&DueEvent> = events.iter().filter(|e| e.at == last_at).collect();
    same.iter()
        .find(|e| matches!(e.kind, Due::Fixed(_)))
        .or(same.first())
        .map(|e| (*e).clone())
}

/// Prochain rappel prévu après `now` (affichage informatif dans le menu).
pub fn next_after(s: &Settings, now: NaiveDateTime) -> Option<NaiveDateTime> {
    due_in(s, now, now + Duration::days(8)).first().map(|e| e.at)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::FixedReminder;

    fn dt(s: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M").unwrap()
    }

    fn base() -> Settings {
        let mut s = Settings::default();
        s.fixed.clear();
        s
    }

    // 2026-12-07 est un lundi.
    #[test]
    fn hourly_inside_window_only() {
        let s = base();
        let ev = due_in(&s, dt("2026-12-07 00:00"), dt("2026-12-07 23:59"));
        let hours: Vec<_> = ev.iter().map(|e| e.at.format("%H:%M").to_string()).collect();
        assert_eq!(hours.first().unwrap(), "09:00");
        assert_eq!(hours.last().unwrap(), "19:00");
        assert_eq!(hours.len(), 11);
    }

    #[test]
    fn custom_interval_alignment() {
        let mut s = base();
        s.interval_minutes = 90;
        let ev = due_in(&s, dt("2026-12-07 00:00"), dt("2026-12-07 23:59"));
        let hours: Vec<_> = ev.iter().map(|e| e.at.format("%H:%M").to_string()).collect();
        assert_eq!(hours, ["09:30", "11:00", "12:30", "14:00", "15:30", "17:00", "18:30"]);
    }

    #[test]
    fn inactive_day_has_no_interval_reminder() {
        let mut s = base();
        s.active_days = vec![1, 2, 3, 4, 5]; // lun–ven
        // 2026-12-12 est un samedi.
        assert!(due_in(&s, dt("2026-12-12 00:00"), dt("2026-12-12 23:59")).is_empty());
    }

    #[test]
    fn fixed_reminder_is_independent_of_window_and_interval() {
        let mut s = base();
        s.interval_minutes = 0;
        s.fixed.push(FixedReminder { id: "soir".into(), time: "21:15".into(), ..Default::default() });
        let ev = due_in(&s, dt("2026-12-07 21:00"), dt("2026-12-07 21:30"));
        assert_eq!(ev, vec![DueEvent { at: dt("2026-12-07 21:15"), kind: Due::Fixed("soir".into()) }]);
    }

    #[test]
    fn fixed_reminder_own_days_and_disabled() {
        let mut s = base();
        s.fixed.push(FixedReminder { id: "a".into(), time: "10:10".into(), days: vec![5], ..Default::default() });
        s.fixed.push(FixedReminder { id: "b".into(), time: "10:20".into(), enabled: false, ..Default::default() });
        // Lundi : ni a (vendredi seulement), ni b (désactivé).
        assert!(due_in(&s, dt("2026-12-07 10:00"), dt("2026-12-07 10:30")).is_empty());
        // Vendredi 11 : a.
        assert_eq!(due_in(&s, dt("2026-12-11 10:00"), dt("2026-12-11 10:30")).len(), 1);
    }

    #[test]
    fn simultaneous_reminders_yield_one() {
        let mut s = base();
        s.fixed.push(FixedReminder { id: "midi".into(), time: "12:00".into(), ..Default::default() });
        let ev = due_in(&s, dt("2026-12-07 11:59"), dt("2026-12-07 12:01"));
        assert_eq!(ev.len(), 2);
        assert_eq!(choose(&ev).unwrap().kind, Due::Fixed("midi".into()));
    }

    #[test]
    fn missed_reminders_are_not_accumulated() {
        // PC en veille de 09:30 à 14:10 : le moteur ne regarde que la tolérance.
        let s = base();
        let now = dt("2026-12-07 14:10");
        let from = now - GRACE;
        assert!(due_in(&s, from, now).is_empty());
        // À 14:01, le rappel de 14:00 est encore dans la tolérance : un seul.
        let now = dt("2026-12-07 14:01");
        let ev = due_in(&s, now - GRACE, now);
        assert_eq!(ev.len(), 1);
    }

    #[test]
    fn crosses_midnight_and_next_after() {
        let s = base();
        assert_eq!(next_after(&s, dt("2026-12-07 19:30")), Some(dt("2026-12-08 09:00")));
        let mut off = base();
        off.interval_minutes = 0;
        assert_eq!(next_after(&off, dt("2026-12-07 10:00")), None);
    }
}

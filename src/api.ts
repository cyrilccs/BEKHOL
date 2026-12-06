import { invoke } from "@tauri-apps/api/core";

export interface Modes { light: boolean; text: boolean; system: boolean; sound: boolean }
export interface FixedReminder {
  id: string; label: string; time: string; enabled: boolean; days: number[];
  text: string | null; category: string | null;
}
export interface LightSettings {
  enabled: boolean; color: string; opacity: number; size: number; always_on_top: boolean; animate: boolean;
}
export interface Settings {
  schema_version: number; onboarding_done: boolean; language: string; theme: string; auto_start: boolean;
  reminders_enabled: boolean; modes: Modes; interval_minutes: number; window_start: string; window_end: string;
  active_days: number[]; duration_seconds: number; fixed: FixedReminder[];
  selection: string; selected_categories: string[];
  light: LightSettings;
  morning: { enabled: boolean; earliest_time: string; text: string | null };
  pause_when_fullscreen: boolean; away_minutes: number; kavana_options: string[] | null;
  hebrew_font: string; hebrew_scale: number; divine_name: string;
}
export interface Content {
  id: string; kind: string; title: string | null; text_he: string | null; text_fr: string | null; text_en: string | null;
  reference: string | null; source_url: string | null; categories: string[]; is_excerpt: boolean;
  is_builtin: boolean; enabled: boolean; favorite: boolean;
}
export interface Reminder {
  title: string | null; text_he: string | null; text: string | null; reference: string | null;
  source_url: string | null; is_excerpt: boolean; duration: number; morning: boolean; sound: boolean;
}
export interface AppInfo {
  version: string; lang: string; system_lang: string; morning_default: string; data_dir: string; paused_until: number | null;
}

export const api = {
  getSettings: () => invoke<Settings>("get_settings"),
  getDefaultSettings: () => invoke<Settings>("get_default_settings"),
  saveSettings: (settings: Settings) => invoke<void>("save_settings", { settings }),
  finishOnboarding: (settings: Settings) => invoke<void>("finish_onboarding", { settings }),
  getLibrary: () => invoke<Content[]>("get_library"),
  savePersonalText: (text: Content) => invoke<Content>("save_personal_text", { text }),
  deletePersonalText: (id: string) => invoke<void>("delete_personal_text", { id }),
  setFavorite: (id: string, favorite: boolean) => invoke<void>("set_favorite", { id, favorite }),
  setTextEnabled: (id: string, enabled: boolean) => invoke<void>("set_text_enabled", { id, enabled }),
  restoreBuiltin: () => invoke<void>("restore_builtin"),
  pickText: (kind: "verse" | "thanks" | "reminder") => invoke<Content | null>("pick_text", { kind }),
  getKavana: () => invoke<{ prompt: string; options: string[] }>("get_kavana"),
  getReminder: () => invoke<Reminder | null>("get_reminder"),
  showReminderNow: () => invoke<void>("show_reminder_now"),
  openView: (view: string) => invoke<void>("open_view", { view }),
  lightMenu: (right: boolean) => invoke<void>("light_menu", { right }),
  appInfo: () => invoke<AppInfo>("app_info"),
  resume: () => invoke<void>("resume"),
  previewReminder: (settings: Settings) => invoke<void>("preview_reminder", { settings }),
  fitReminder: (delta: number) => invoke<boolean>("fit_reminder", { delta }),
  getTehilim: () => invoke<{ last: number | null; favorites: number[] }>("get_tehilim"),
  setTehilim: (tehilim: { last: number | null; favorites: number[] }) => invoke<void>("set_tehilim", { tehilim }),
};

export function applyTheme(theme: string) {
  document.documentElement.dataset.theme = theme === "light" || theme === "dark" ? theme : "";
}

// Interface language. Rust resolves the setting ("auto" follows the operating
// system: French and Hebrew systems get their language, all others English)
// and returns it in app_info. To add a language: copy en.ts, translate it,
// register it below and in src-tauri/src/i18n.rs.
import { en, type Dict } from "./en";
import { fr } from "./fr";
import { he } from "./he";

export type Lang = "en" | "fr" | "he";
export const DICTS: Record<Lang, Dict> = { en, fr, he };
export const LANGS = Object.keys(DICTS) as Lang[];
const LOCALES: Record<Lang, string> = { en: "en-US", fr: "fr-FR", he: "he-IL" };

export let lang: Lang = "en";
/** Strings of the current language (live binding: always up to date). */
export let T: Dict = en;

export function setLang(l: string) {
  lang = (LANGS as string[]).includes(l) ? (l as Lang) : "en";
  T = DICTS[lang];
  document.documentElement.lang = lang;
  document.documentElement.dir = lang === "he" ? "rtl" : "ltr";
}

export const locale = () => LOCALES[lang];

/** Resolves a language setting ("auto" → the system language). */
export const resolveLang = (setting: string, system: string): Lang =>
  (LANGS as string[]).includes(setting) ? (setting as Lang) : (LANGS as string[]).includes(system) ? (system as Lang) : "en";

/**
 * The text shown under the Hebrew, in the interface language.
 * Mirror of `content::local_text` in Rust. In Hebrew, a text that has Hebrew
 * needs no translation.
 */
export function localText(c: { text_he: string | null; text_fr: string | null; text_en: string | null }): string | null {
  if (lang === "he" && c.text_he) return null;
  return lang === "en" ? (c.text_en ?? c.text_fr) : (c.text_fr ?? c.text_en);
}

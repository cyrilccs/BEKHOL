// Polices hébraïques (embarquées, hors ligne, licence OFL) et nettoyage des textes Sefaria.
import "@fontsource/frank-ruhl-libre/hebrew-400.css";
import "@fontsource/david-libre/hebrew-400.css";
import "@fontsource/noto-serif-hebrew/hebrew-400.css";
import type { Settings } from "./api";
import { T } from "./i18n";

export const HEBREW_FONTS: Record<string, { label: () => string; css: string }> = {
  "frank-ruhl": { label: () => "Frank Ruhl Libre", css: '"Frank Ruhl Libre", "David", serif' },
  david: { label: () => "David Libre", css: '"David Libre", "David", serif' },
  noto: { label: () => "Noto Serif Hebrew", css: '"Noto Serif Hebrew", "David", serif' },
  system: { label: () => T.settings.systemFont, css: '"Segoe UI", "David", "Times New Roman", sans-serif' },
};

export function applyHebrew(s: Pick<Settings, "hebrew_font" | "hebrew_scale">) {
  const root = document.documentElement.style;
  root.setProperty("--font-he", (HEBREW_FONTS[s.hebrew_font] ?? HEBREW_FONTS["frank-ruhl"]).css);
  root.setProperty("--he-scale", String(s.hebrew_scale || 1));
}

const MARKS = "֑-ׇ";
const TETRAGRAMMATON = new RegExp(`י[${MARKS}]*ה[${MARKS}]*ו[${MARKS}]*ה[${MARKS}]*`, "g");

/** Texte massorétique Sefaria → Nikoud seul (sans Teamim), Nom divin selon la préférence. */
export function cleanHebrew(t: string, divineName: string): string {
  t = t
    .replace(/<[^>]+>/g, "")
    .replace(/&[a-z]+;/g, " ")
    .replace(/\{[^}]*\}/g, "")
    .replace(/[֑-ֽ֯׀׃]/g, "") // Teamim, meteg, paseq, sof pasouk
    .replace(/ׇ/g, "ָ"); // qamats qatan → qamats (affiché par toutes les polices)
  if (divineName !== "full") t = t.replace(TETRAGRAMMATON, "ה׳");
  return t.replace(/\s+/g, " ").trim();
}

/** Traduction Sefaria → texte brut, sans notes de bas de page. */
export function cleanTranslation(t: string): string {
  return t
    .replace(/<sup[^>]*>.*?<\/sup>\s*<i class="footnote">.*?<\/i>/g, "")
    .replace(/<i class="footnote">.*?<\/i>/g, "")
    .replace(/<[^>]+>/g, "")
    .replace(/&nbsp;|&thinsp;/g, " ")
    .replace(/\s+/g, " ")
    .trim();
}

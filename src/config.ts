// Nom et couleurs centralisés (spec §5.3). Miroir de src-tauri/src/brand.rs.
export const BRAND = {
  name: "BEKHOL",
  nameHe: "בכל",
  verseHe: "בכל דרכיך דעהו",
  colors: {
    gold: "#D4AF69",
    goldLight: "#F4DDA3",
    warmWhite: "#FAF8F3",
    anthracite: "#252525",
    softGrey: "#A0A0A0",
  },
} as const;

// Spiritual categories (§11.1). Their names are in src/i18n/*.ts.
export const CATEGORY_IDS = [
  "hakarat-hatov", "toda", "kavana", "lechem-chamayim", "emouna", "bitahon",
  "midot", "hessed", "parnassa", "simha", "hachgaha-pratit", "chalom-bayit",
];

export const REPO_URL = "https://github.com/cyrilccs/BEKHOL";

// Téhilim : nombre de versets par chapitre (numérotation hébraïque, titre compris).
export const TEHILIM_LENGTHS = [6,12,9,9,13,11,18,10,21,18,7,9,6,7,5,11,15,51,15,10,14,32,6,10,22,12,14,9,11,13,25,11,22,23,28,13,40,23,14,18,14,12,5,27,18,12,10,15,21,23,21,11,7,9,24,14,12,12,18,14,9,13,12,11,14,20,8,36,37,6,24,20,28,23,11,13,21,72,13,20,17,8,19,13,14,17,7,19,53,17,16,16,5,23,11,13,12,9,9,5,8,29,22,35,45,48,43,14,31,7,10,10,9,8,18,19,2,29,176,7,8,9,4,8,5,6,5,6,8,8,3,18,3,3,21,26,9,8,24,14,10,8,12,15,21,10,20,14,9,6];

// Editorial suggestions (§16.2), not religious prescriptions. Theme names in src/i18n/*.ts.
export const TEHILIM_THEMES = [23, 27, 90, 100, 121, 130, 145, 150];

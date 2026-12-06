# Built-in content: sources and licenses

| File | Content | Source | License |
|---|---|---|---|
| verses.json | 10 Pesukim, Hebrew text with Nikud (without Te'amim, Divine Name abbreviated ה׳; excerpts marked `is_excerpt`) | “Miqra according to the Masorah”, via Sefaria | CC-BY-SA 4.0 — attribution: Miqra according to the Masorah / Sefaria |
| verses.json | English and French translations, titles, references | Written for BEKHOL | Project property (MIT) |
| gratitude.json, moments.json, kavana.json | Suggested personal texts, in English, French and Hebrew | Written for BEKHOL | Project property (MIT) |

Each text is stored with one entry per interface language (`"en"`, `"fr"`, `"he"`).
A missing language falls back to English, then French.

Tehillim are not redistributed: they are loaded on demand from Sefaria's public API when the user
opens a chapter, and are not stored. Hebrew: “Miqra according to the Masorah” (CC-BY-SA);
English: *The Holy Scriptures: A New Translation* (JPS 1917, public domain);
French: Bible du Rabbinat, 1899 (public domain). No translation is loaded in the Hebrew interface.

## Embedded fonts

Frank Ruhl Libre, David Libre, Noto Serif Hebrew: SIL Open Font License 1.1
(@fontsource packages, Hebrew subset).

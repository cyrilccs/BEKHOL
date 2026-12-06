// Lecture des Téhilim (§16). Les textes sont chargés à la demande depuis Sefaria
// et ne sont pas enregistrés : seuls le dernier chapitre lu et les favoris le sont.
import { openUrl } from "@tauri-apps/plugin-opener";
import { api, type Settings } from "../api";
import { TEHILIM_LENGTHS, TEHILIM_THEMES } from "../config";
import { esc } from "../dom";
import { T, lang } from "../i18n";
import { cleanHebrew, cleanTranslation } from "../hebrew";

const HE_VERSION = "Miqra according to the Masorah";
// Public-domain translation per interface language (none in Hebrew).
const TR_VERSIONS: Record<string, string> = {
  fr: "french|Bible du Rabbinat 1899 [fr]",
  en: "english|The Holy Scriptures: A New Translation (JPS 1917)",
};
const SHORT = TEHILIM_LENGTHS.map((n, i) => [i + 1, n]).filter(([, n]) => n <= 8).map(([c]) => c);

// Cache de la session uniquement (rien sur le disque).
const cache = new Map<string, { he: string[]; fr: string[] }>();
let mode = "both"; // both | he | tr
let readScale = 1;

async function fetchChapter(n: number) {
  const key = `${lang}:${n}`;
  if (cache.has(key)) return cache.get(key)!;
  const tr = TR_VERSIONS[lang];
  const q = [`hebrew|${HE_VERSION}`, ...(tr ? [tr] : [])].map((v) => `version=${encodeURIComponent(v)}`).join("&");
  const res = await fetch(`https://www.sefaria.org/api/v3/texts/Psalms.${n}?${q}`);
  if (!res.ok) throw new Error(`Sefaria: HTTP ${res.status}`);
  const data = await res.json();
  const find = (title: string) => (data.versions as { versionTitle: string; text: string[] }[]).find((v) => v.versionTitle === title)?.text ?? [];
  const chapter = { he: find(HE_VERSION), fr: tr ? find(tr.split("|")[1]) : [] };
  cache.set(key, chapter);
  return chapter;
}

export async function tehilimView(root: HTMLElement) {
  const [state, settings] = await Promise.all([api.getTehilim(), api.getSettings()]);
  const save = () => api.setTehilim(state);

  root.innerHTML = `
    <section class="fade">
      <h1>${T.tehilim.title}</h1>
      <div class="tehilim-bar">
        <label class="row">${T.tehilim.chapter} <input type="number" min="1" max="150" id="num" value="${state.last ?? 1}"/></label>
        <button class="primary" data-a="go">${T.tehilim.read}</button>
        <button data-a="random">${T.tehilim.random}</button>
        <button data-a="short">${T.tehilim.short}</button>
        ${state.last ? `<button data-a="continue">${T.tehilim.continue(state.last)}</button>` : ""}
      </div>
      <div id="reader"></div>
      <div id="home">
        <h2>${T.tehilim.byTheme}</h2>
        <div class="themes">${TEHILIM_THEMES.map((n) => `<button data-ch="${n}"><b>${T.tehilim.name(n)}</b><span class="muted">${T.tehilim.themes[n]}</span></button>`).join("")}</div>
        <h2>${T.tehilim.favorites}</h2>
        <div class="row" id="favs">${state.favorites.length
          ? state.favorites.map((n) => `<button data-ch="${n}">${T.tehilim.name(n)}</button>`).join("")
          : `<p class="muted">${T.tehilim.noFavorites}</p>`}</div>
        <p class="muted" style="margin-top:20px">${T.tehilim.note}</p>
      </div>
    </section>`;

  const num = root.querySelector<HTMLInputElement>("#num")!;
  const open = (n: number) => read(root, Math.min(150, Math.max(1, n)), state, settings, save);
  const on = (a: string, f: () => void) => {
    const b = root.querySelector<HTMLElement>(`[data-a=${a}]`);
    if (b) b.onclick = f;
  };
  on("go", () => open(+num.value || 1));
  num.onkeydown = (e) => e.key === "Enter" && open(+num.value || 1);
  on("random", () => open(1 + Math.floor(Math.random() * 150)));
  on("short", () => open(SHORT[Math.floor(Math.random() * SHORT.length)]));
  on("continue", () => open(state.last!));
  root.querySelectorAll<HTMLElement>("[data-ch]").forEach((b) => (b.onclick = () => open(+b.dataset.ch!)));
}

async function read(
  root: HTMLElement, n: number, state: { last: number | null; favorites: number[] }, settings: Settings, save: () => void,
) {
  root.querySelector<HTMLInputElement>("#num")!.value = String(n);
  root.querySelector<HTMLElement>("#home")!.hidden = true;
  const box = root.querySelector<HTMLElement>("#reader")!;
  box.innerHTML = `<p class="muted">${T.tehilim.loading(n)}</p>`;
  let ch;
  try {
    ch = await fetchChapter(n);
  } catch {
    box.innerHTML = `<div class="panel"><p>${T.tehilim.failed(n)}</p>
      <p class="muted">${T.tehilim.checkNet}</p>
      <button data-a="retry">${T.tehilim.retry}</button></div>`;
    box.querySelector<HTMLElement>("[data-a=retry]")!.onclick = () => read(root, n, state, settings, save);
    return;
  }
  state.last = n;
  save();
  const fav = state.favorites.includes(n);
  const hasTr = ch.fr.length > 0;
  const shown = hasTr ? mode : "he";
  const verses = ch.he.map((he, i) => `
    <div class="v"><span class="n">${i + 1}</span><div>
      <div class="he" lang="he">${esc(cleanHebrew(he, settings.divine_name))}</div>
      ${hasTr ? `<div class="tr" dir="ltr">${esc(cleanTranslation(ch.fr[i] ?? ""))}</div>` : ""}</div></div>`).join("");

  box.innerHTML = `
    <div class="row" style="justify-content:space-between">
      <h2 style="margin:0">${T.tehilim.name(n)}${lang === "he" ? "" : ` <span class="he" style="font-size:1em">· תהלים</span>`}</h2>
      <div class="row">
        ${hasTr ? `<select id="mode" aria-label="${T.tehilim.display}">
          <option value="both" ${mode === "both" ? "selected" : ""}>${T.tehilim.both}</option>
          <option value="he" ${mode === "he" ? "selected" : ""}>${T.tehilim.heOnly}</option>
          <option value="tr" ${mode === "tr" ? "selected" : ""}>${T.tehilim.trOnly}</option>
        </select>` : ""}
        <button data-a="smaller" aria-label="${T.tehilim.smaller}">A−</button>
        <button data-a="bigger" aria-label="${T.tehilim.bigger}">A+</button>
        <button data-a="fav" aria-pressed="${fav}">${fav ? "★" : "☆"}</button>
        <button data-a="focus" title="${T.tehilim.focus}">⛶</button>
      </div>
    </div>
    <div class="psalm ${shown === "he" ? "only-he" : shown === "tr" ? "only-tr" : ""}" style="--read-scale:${readScale}">${verses}</div>
    <div class="actions">
      ${n > 1 ? `<button data-a="prev">${lang === "he" ? "→" : "←"} ${T.tehilim.name(n - 1)}</button>` : ""}
      ${n < 150 ? `<button data-a="next">${T.tehilim.name(n + 1)} ${lang === "he" ? "←" : "→"}</button>` : ""}
      <button data-a="src">${T.common.openSefaria}</button>
      <button data-a="home">${T.common.back}</button>
    </div>
    <p class="attribution">${T.tehilim.attribution}</p>`;

  const psalm = box.querySelector<HTMLElement>(".psalm")!;
  const on = (a: string, f: () => void) => {
    const b = box.querySelector<HTMLElement>(`[data-a=${a}]`);
    if (b) b.onclick = f;
  };
  const modeSelect = box.querySelector<HTMLSelectElement>("#mode");
  if (modeSelect) modeSelect.onchange = (e) => {
    mode = (e.target as HTMLSelectElement).value;
    psalm.className = `psalm ${mode === "he" ? "only-he" : mode === "tr" ? "only-tr" : ""}`;
  };
  const scale = (d: number) => {
    readScale = Math.min(2, Math.max(0.7, +(readScale + d).toFixed(2)));
    psalm.style.setProperty("--read-scale", String(readScale));
  };
  on("smaller", () => scale(-0.1));
  on("bigger", () => scale(0.1));
  on("fav", () => {
    state.favorites = fav ? state.favorites.filter((x) => x !== n) : [...state.favorites, n].sort((a, b) => a - b);
    save();
    read(root, n, state, settings, save);
  });
  on("focus", () => document.body.classList.toggle("focus"));
  on("prev", () => read(root, n - 1, state, settings, save));
  on("next", () => read(root, n + 1, state, settings, save));
  on("src", () => openUrl(`https://www.sefaria.org/Psalms.${n}`));
  on("home", () => {
    document.body.classList.remove("focus");
    tehilimView(root);
  });
  root.scrollTop = 0;
}

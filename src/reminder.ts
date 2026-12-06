import "./styles.css";
import "./reminder.css";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { openUrl } from "@tauri-apps/plugin-opener";
import { api, applyTheme, type Reminder } from "./api";
import { chime } from "./chime";
import { esc } from "./dom";
import { applyHebrew } from "./hebrew";
import { T, setLang } from "./i18n";

const win = getCurrentWindow();
let timer: number | undefined;
let remaining = 0;

function render(r: Reminder) {
  document.body.innerHTML = `
    <div class="card" role="status" aria-live="polite">
      <div class="head"><span>${esc(r.title ?? "BEKHOL")}</span>
        <button class="close" aria-label="${T.common.close}" title="${T.common.close}">✕</button></div>
      <div class="body">
        ${r.text_he ? `<div class="he" lang="he">${esc(r.text_he)}</div>` : ""}
        ${r.text ? `<div class="fr" dir="auto">${esc(r.text)}</div>` : ""}
      </div>
      <div class="foot">
        <span>${esc(r.reference ?? "")}${r.is_excerpt ? T.common.excerpt : ""}</span>
        ${r.source_url ? `<button class="link" data-src>Sefaria ↗</button>` : ""}
      </div>
      <div class="bar"></div>
    </div>`;
  document.querySelector(".close")!.addEventListener("click", () => win.close());
  document.querySelector("[data-src]")?.addEventListener("click", () => openUrl(r.source_url!));
  if (r.sound) chime();
  fitHeight();
  startCountdown(r.duration);
}

// La fenêtre prend la hauteur du texte (bordure de la carte comprise).
function fitHeight() {
  const card = document.querySelector<HTMLElement>(".card")!;
  const body = card.querySelector<HTMLElement>(".body")!;
  const extra = card.offsetHeight - body.clientHeight;
  requestAnimationFrame(() => api.fitReminder(body.scrollHeight + extra + 14));
}

// Fermeture automatique ; le survol suspend le compte à rebours.
function startCountdown(seconds: number) {
  remaining = seconds * 1000;
  clearInterval(timer);
  const bar = document.querySelector<HTMLElement>(".bar")!;
  let hovered = false;
  document.body.onmouseenter = () => (hovered = true);
  document.body.onmouseleave = () => (hovered = false);
  const total = remaining;
  timer = window.setInterval(() => {
    if (hovered) return;
    remaining -= 250;
    bar.style.transform = `scaleX(${Math.max(0, remaining / total)})`;
    if (remaining <= 0) win.close();
  }, 250);
}

api.getSettings().then((s) => {
  applyTheme(s.theme);
  applyHebrew(s);
  document.fonts.ready.then(() => document.querySelector(".card") && fitHeight());
});
api.appInfo().then((i) => {
  setLang(i.lang);
  api.getReminder().then((r) => (r ? render(r) : win.close()));
  listen<Reminder>("reminder", (e) => render(e.payload));
});

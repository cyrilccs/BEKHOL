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
      <div class="body"><div class="content">
        ${r.text_he ? `<div class="he" lang="he">${esc(r.text_he)}</div>` : ""}
        ${r.text ? `<div class="fr" dir="auto">${esc(r.text)}</div>` : ""}
      </div></div>
      <div class="foot">
        <span>${esc(r.reference ?? "")}${r.is_excerpt ? T.common.excerpt : ""}</span>
        ${r.source_url ? `<button class="link" data-src>Sefaria ↗</button>` : ""}
      </div>
      <div class="bar"></div>
    </div>`;
  document.querySelector(".close")!.addEventListener("click", () => win.close());
  document.querySelector("[data-src]")?.addEventListener("click", () => openUrl(r.source_url!));
  if (r.sound) chime();
  // Refait la mesure dès que le texte change de taille (police hébraïque
  // chargée en retard, échelle appliquée après coup…).
  observer?.disconnect();
  observer = new ResizeObserver(() => fitHeight());
  observer.observe(document.querySelector(".content")!);
  fitHeight();
  startCountdown(r.duration);
}

let observer: ResizeObserver | undefined;
let resizing = false;
const SLACK = 6;

// La fenêtre prend la hauteur du texte.
// On mesure ce qui manque (ou dépasse) dans la page et on demande l'écart :
// chaque redimensionnement relance la mesure jusqu'à ce que tout tienne.
function fitHeight() {
  const card = document.querySelector<HTMLElement>(".card");
  if (!card || resizing) return;
  const body = card.querySelector<HTMLElement>(".body")!;
  const content = card.querySelector<HTMLElement>(".content")!;
  // + marge : voyelles et cantillation dépassent la boîte du texte.
  const full = window.innerHeight + Math.ceil(content.getBoundingClientRect().height) - body.clientHeight + SLACK;
  const delta = full - window.innerHeight;
  if (delta <= 0) card.classList.remove("scroll");
  if (Math.abs(delta) < 2) return;
  resizing = true;
  api.fitReminder(delta)
    .then((changed) => {
      resizing = false;
      if (changed) requestAnimationFrame(fitHeight);
      // Hauteur maximale atteinte : le texte restant défile.
      else if (delta > 0) card.classList.add("scroll");
    })
    .catch(() => (resizing = false));
}
window.addEventListener("resize", () => fitHeight());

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
  fitHeight();
});
api.appInfo().then((i) => {
  setLang(i.lang);
  api.getReminder().then((r) => (r ? render(r) : win.close()));
  listen<Reminder>("reminder", (e) => render(e.payload));
});

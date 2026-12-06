import "./light.css";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { api, type LightSettings } from "./api";
import { chime } from "./chime";

const stage = document.createElement("div");
stage.className = "stage";
stage.innerHTML = `
  <div class="halo h1"></div><div class="halo h2"></div><div class="halo h3"></div>
  <div class="light" role="button" tabindex="0"></div>`;
document.body.append(stage);
const light = stage.querySelector<HTMLElement>(".light")!;
// The always-open light stays small: no dictionaries here, just its label.
const LABEL: Record<string, string> = { en: "BEKHOL — open the menu", fr: "BEKHOL — ouvrir le menu", he: "BEKHOL — פתיחת התפריט" };
api.appInfo().then((i) => {
  document.documentElement.lang = i.lang;
  light.setAttribute("aria-label", LABEL[i.lang] ?? LABEL.en);
});

function apply(l: LightSettings) {
  const s = stage.style;
  s.setProperty("--size", `${l.size}px`);
  s.setProperty("--color", l.color);
  s.setProperty("--opacity", String(l.opacity));
  stage.classList.toggle("still", !l.animate);
}

api.getSettings().then((s) => apply(s.light));
listen<LightSettings>("light-settings", (e) => apply(e.payload));

let pulseTimer: number | undefined;
listen<{ seconds: number; animate: boolean; sound: boolean }>("pulse", (e) => {
  stage.classList.toggle("still", !e.payload.animate);
  stage.classList.add("reminding");
  if (e.payload.sound) chime();
  clearTimeout(pulseTimer);
  pulseTimer = window.setTimeout(() => stage.classList.remove("reminding"), e.payload.seconds * 1000);
});

// Clic = menu ; glisser = déplacer ; clic droit = paramètres / quitter (§14).
let down: { x: number; y: number } | null = null;
light.addEventListener("mousedown", (e) => {
  if (e.button === 0) down = { x: e.screenX, y: e.screenY };
});
window.addEventListener("mousemove", (e) => {
  if (down && Math.hypot(e.screenX - down.x, e.screenY - down.y) > 3) {
    down = null;
    getCurrentWindow().startDragging();
  }
});
light.addEventListener("mouseup", (e) => {
  if (e.button === 0 && down) {
    down = null;
    stage.classList.remove("reminding");
    api.lightMenu(false);
  }
});
light.addEventListener("keydown", (e) => {
  if (e.key === "Enter" || e.key === " ") api.lightMenu(false);
});
window.addEventListener("contextmenu", (e) => {
  e.preventDefault();
  api.lightMenu(true);
});

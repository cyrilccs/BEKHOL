import "./styles.css";
import "./main.css";
import { listen } from "@tauri-apps/api/event";
import { api, applyTheme } from "./api";
import { verseView, thanksView, kavanaView, favoritesView } from "./views/reading";
import { textsView } from "./views/texts";
import { settingsView } from "./views/settings";
import { onboardingView } from "./views/onboarding";
import { helpView, aboutView } from "./views/info";
import { tehilimView } from "./views/tehilim";
import { applyHebrew } from "./hebrew";
import { T, setLang } from "./i18n";

type View = (root: HTMLElement) => void | Promise<void>;
const views: Record<string, View> = {
  verse: verseView,
  tehilim: tehilimView,
  thanks: thanksView,
  kavana: kavanaView,
  favorites: favoritesView,
  texts: textsView,
  settings: settingsView,
  help: helpView,
  about: aboutView,
  onboarding: onboardingView,
};
const title = (id: string) => T.nav[id as keyof typeof T.nav];

/** Builds the navigation; called again when the language changes. */
function renderShell() {
  document.body.innerHTML = `
  <nav aria-label="${T.nav.label}">
    <div class="brand"><img src="/logo.svg" alt="" /><b>BEKHOL</b></div>
    ${["verse", "tehilim", "thanks", "kavana", "favorites"].map(link).join("")}
    <div class="sep"></div>
    ${["texts", "settings", "help", "about"].map(link).join("")}
  </nav>
  <main id="view" tabindex="-1"></main>`;
}

function link(id: string) {
  return `<a href="#${id}">${title(id)}</a>`;
}

async function route() {
  const id = location.hash.slice(1) in views ? location.hash.slice(1) : "verse";
  document.body.classList.toggle("focus", id === "onboarding");
  document.getElementById("view")!.scrollTop = 0;
  document.querySelectorAll("nav a").forEach((a) =>
    a.getAttribute("href") === `#${id}` ? a.setAttribute("aria-current", "page") : a.removeAttribute("aria-current"),
  );
  document.title = `${title(id)} — BEKHOL`;
  const root = document.getElementById("view")!;
  root.innerHTML = "";
  root.scrollTop = 0;
  await views[id](root);
  root.focus();
}

window.addEventListener("hashchange", route);
listen<string>("navigate", (e) => {
  if (location.hash === `#${e.payload}`) route();
  else location.hash = e.payload;
});
Promise.all([api.getSettings(), api.appInfo()]).then(([s, info]) => {
  applyTheme(s.theme);
  applyHebrew(s);
  setLang(info.lang);
  renderShell();
  route();
});

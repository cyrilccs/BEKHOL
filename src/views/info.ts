// Aide (§22) et À propos (§23).
import { openUrl } from "@tauri-apps/plugin-opener";
import { api } from "../api";
import { BRAND, REPO_URL } from "../config";
import { T, lang } from "../i18n";

function bindLinks(root: HTMLElement) {
  root.querySelectorAll<HTMLAnchorElement>("a[data-ext]").forEach((a) =>
    a.addEventListener("click", (e) => {
      e.preventDefault();
      openUrl(a.href);
    }),
  );
}

const URLS = [
  ["https://www.sefaria.org/Proverbs.3.6"],
  ["https://www.sefaria.org/Pirkei_Avot.2.12"],
  ["https://www.sefaria.org/Mishneh_Torah,_Human_Dispositions.3.3"],
  ["https://www.sefaria.org/Shulchan_Arukh,_Orach_Chayim.231"],
  ["https://www.sefaria.org/Mesillat_Yesharim.1"],
  ["https://www.sefaria.org/Tanya,_Part_I;_Likkutei_Amarim.7", "https://www.sefaria.org/Tanya,_Part_I;_Likkutei_Amarim.36"],
];
// Original Hebrew of the first two sources (shown in every language).
const SOURCE_HE = ["בכל דרכיך דעהו", "וכל מעשיך יהיו לשם שמים"];

const src = (i: number) => {
  const [title, text] = T.help.sources[i];
  const he = lang === "he" ? null : SOURCE_HE[i];
  return `
  <div class="item"><h3>${title}</h3>
    ${he ? `<p class="he" lang="he">${he}</p>` : ""}<p>${text}</p>
    ${URLS[i].map((u) => `<a data-ext href="${u}">${T.common.readSefaria}</a>`).join(" · ")}</div>`;
};

export function helpView(root: HTMLElement) {
  const h = T.help;
  root.innerHTML = `
  <section class="fade">
    <h1>${h.title}</h1>
    <div class="panel"><h2>${h.whyTitle}</h2>${h.why.map((p) => `<p>${p}</p>`).join("")}</div>
    <div class="panel"><h2>${h.howTitle}</h2>${h.how.map((p) => `<p>${p}</p>`).join("")}</div>
    <h2>${h.sourcesTitle}</h2>
    ${URLS.map((_, i) => src(i)).join("")}
    <h2 style="margin-top:24px">${h.faqTitle}</h2>
    ${h.faq.map(([q, a]) => `<details class="item"><summary><b>${q}</b></summary><p style="margin-top:8px">${a}</p></details>`).join("")}
    <p class="muted">${h.disclaimer}</p>
  </section>`;
  bindLinks(root);
}

export async function aboutView(root: HTMLElement) {
  const info = await api.appInfo();
  const a = T.about;
  // Seul endroit où figurent l'auteur et la dédicace (§3).
  root.innerHTML = `
  <section class="fade" style="text-align:center;padding-top:20px">
    <img src="/logo.svg" alt="" style="width:80px;height:80px" />
    <h1 style="margin-top:14px;letter-spacing:.14em">${BRAND.name} — <span class="he" style="font-size:1em">${BRAND.nameHe}</span></h1>
    <p class="muted">${a.version(info.version)}</p>
    <p class="he" lang="he">${BRAND.verseHe}</p>
    <p>${a.tagline}</p>
    <p>${a.free}</p>
    <div class="panel" style="max-width:440px;margin:24px auto">
      <p>${a.by}</p>
      ${lang === "he" ? "" : `<p>${a.dedication}</p>`}
      <p class="he" lang="he">לעילוי נשמת קלוד מאיר בן אסתר ז״ל</p>
    </div>
    <div style="text-align:start" class="panel">
      <h2>${a.licenses}</h2>
      <p>${a.mit}</p>
      <p>${a.source} <a data-ext href="${REPO_URL}" dir="ltr">${REPO_URL.replace("https://", "")}</a></p>
      <p>${a.builtWith}</p>
      <p>${a.texts}</p>
      <p>${a.fonts}</p>
    </div>
  </section>`;
  bindLinks(root);
}

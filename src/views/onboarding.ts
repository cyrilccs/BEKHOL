// Assistant de première utilisation (§21).
import { getCurrentWindow } from "@tauri-apps/api/window";
import { api, type Settings } from "../api";
import { BRAND } from "../config";
import { esc } from "../dom";
import { DICTS, LANGS, T, resolveLang, setLang } from "../i18n";

export async function onboardingView(root: HTMLElement) {
  const [s, info] = await Promise.all([api.getSettings(), api.appInfo()]);
  const o = () => T.onboarding;
  // Default texts in the chosen language, to tell a customized text from the default one.
  let morningDefault = info.morning_default;
  let step = 0;
  let morningChoice: "default" | "custom" | "off" = s.morning.enabled ? (s.morning.text ? "custom" : "default") : "off";

  const steps: { body: () => string; read?: () => void; optional?: boolean }[] = [
    {
      body: () => `
        <img class="logo" src="/logo.svg" alt="" />
        <h1 style="margin-top:16px;letter-spacing:.14em">${BRAND.name} — <span class="he" style="font-size:1em">${BRAND.nameHe}</span></h1>
        <p class="he" lang="he">${BRAND.verseHe}</p>
        ${T.brandVerse !== BRAND.verseHe ? `<p>${T.brandVerse}</p>` : ""}`,
    },
    {
      body: () => `
        <h2>${o().whyTitle}</h2>
        ${o().why.map((p) => `<p style="text-align:start">${p}</p>`).join("")}`,
    },
    {
      body: () => `
        <h2>${o().language}</h2>
        <div class="choice">${[["auto", T.settings.languageAuto(DICTS[resolveLang("auto", info.system_lang)].langName)],
          ...LANGS.map((l) => [l, DICTS[l].langName])]
          .map(([v, l]) => `<label><input type="radio" name="lang" value="${v}" ${(LANGS.includes(s.language as never) ? s.language : "auto") === v ? "checked" : ""}/> ${l}</label>`)
          .join("")}</div>`,
    },
    {
      optional: true,
      body: () => `
        <h2>${o().remindersTitle}</h2>
        <div class="choice">
          <label><input type="checkbox" id="m-light" ${s.modes.light ? "checked" : ""}/> ${T.settings.modeLight}</label>
          <label><input type="checkbox" id="m-text" ${s.modes.text ? "checked" : ""}/> ${o().textMode}</label>
          <label><input type="checkbox" id="m-system" ${s.modes.system ? "checked" : ""}/> ${T.settings.modeSystem}</label>
          <label><input type="checkbox" id="m-sound" ${s.modes.sound ? "checked" : ""}/> ${o().soundOptional}</label>
          <label class="row">${o().frequency}
            <select id="freq">${[30, 60, 90, 120, 180, 0]
              .map((v) => `<option value="${v}" ${s.interval_minutes === v ? "selected" : ""}>${o().frequencies[v]}</option>`).join("")}</select></label>
          <p class="muted">${o().between(s.window_start, s.window_end)}</p>
        </div>`,
      read: () => {
        const c = (id: string) => (document.getElementById(id) as HTMLInputElement).checked;
        s.modes = { light: c("m-light"), text: c("m-text"), system: c("m-system"), sound: c("m-sound") };
        s.interval_minutes = +(document.getElementById("freq") as HTMLSelectElement).value;
      },
    },
    {
      optional: true,
      body: () => `
        <h2>${T.settings.morning}</h2>
        <p>${o().morningIntro}</p>
        <div class="choice">
          <label><input type="radio" name="mc" value="default" ${morningChoice === "default" ? "checked" : ""}/> ${o().morningDefault}</label>
          <label><input type="radio" name="mc" value="custom" ${morningChoice === "custom" ? "checked" : ""}/> ${o().morningCustom}</label>
          <label><input type="radio" name="mc" value="off" ${morningChoice === "off" ? "checked" : ""}/> ${o().morningOff}</label>
          <textarea id="mt" rows="7" dir="auto">${esc(s.morning.text ?? morningDefault)}</textarea>
        </div>`,
      read: () => {
        morningChoice = (document.querySelector("input[name=mc]:checked") as HTMLInputElement).value as typeof morningChoice;
        const text = (document.getElementById("mt") as HTMLTextAreaElement).value.trim();
        s.morning.enabled = morningChoice !== "off";
        s.morning.text = morningChoice === "custom" && text && text !== morningDefault ? text : null;
      },
    },
    {
      optional: true,
      body: () => `
        <h2>${o().startTitle}</h2>
        <div class="choice"><label><input type="checkbox" id="auto" ${s.auto_start ? "checked" : ""}/> ${T.settings.autoStart}</label></div>
        <p class="muted">${o().trayNote}</p>`,
      read: () => (s.auto_start = (document.getElementById("auto") as HTMLInputElement).checked),
    },
    {
      body: () => `
        <h2>${o().tryTitle}</h2>
        <p>${o().tryText}</p>
        <div class="actions"><button id="try">${o().tryButton}</button></div>
        <p class="muted" style="margin-top:20px">${o().tryHint}</p>`,
    },
  ];

  const save = async (settings: Settings) => {
    await api.finishOnboarding(settings);
  };

  function render() {
    const st = steps[step];
    const last = step === steps.length - 1;
    root.innerHTML = `
      <section class="steps fade">
        ${st.body()}
        <div class="actions" style="margin-top:28px">
          ${step > 0 ? `<button data-a="back">${T.common.back}</button>` : ""}
          ${st.optional ? `<button data-a="skip">${o().skip}</button>` : ""}
          <button class="primary" data-a="next">${last ? o().start : o().next}</button>
        </div>
        <div class="dots" aria-hidden="true">${steps.map((_, i) => `<i class="${i === step ? "on" : ""}"></i>`).join("")}</div>
        <p class="muted" style="margin-top:6px">${o().step(step + 1, steps.length)}</p>
      </section>`;
    const on = (a: string, f: () => void) => {
      const b = root.querySelector<HTMLElement>(`[data-a=${a}]`);
      if (b) b.onclick = f;
    };
    on("back", () => { step--; render(); });
    on("skip", () => { step++; render(); });
    on("next", async () => {
      st.read?.();
      if (last) {
        await save(s);
        await getCurrentWindow().close();
      } else {
        step++;
        render();
      }
    });
    // The chosen language applies at once: the wizard is shown again in it.
    root.querySelectorAll<HTMLInputElement>("input[name=lang]").forEach((r) => (r.onchange = async () => {
      s.language = r.value;
      await api.saveSettings(s); // Rust then serves moments, morning text and menus in this language
      const [fresh, freshInfo] = await Promise.all([api.getSettings(), api.appInfo()]);
      s.fixed = fresh.fixed;
      morningDefault = freshInfo.morning_default;
      setLang(freshInfo.lang);
      document.title = `${T.nav.onboarding} — BEKHOL`;
      render();
    }));
    const tryBtn = document.getElementById("try");
    if (tryBtn) tryBtn.onclick = async () => {
      // Le choix des modes est enregistré pour que l'aperçu soit fidèle.
      await save(s);
      await api.showReminderNow();
    };
    root.querySelector<HTMLElement>("[data-a=next]")!.focus();
  }
  render();
}

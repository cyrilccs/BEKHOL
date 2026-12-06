// Paramètres (§24), organisés par catégories.
import { api, applyTheme, type FixedReminder, type Settings } from "../api";
import { CATEGORY_IDS } from "../config";
import { esc } from "../dom";
import { toast } from "./reading";
import { HEBREW_FONTS, applyHebrew } from "../hebrew";
import { DICTS, LANGS, T, lang, locale, resolveLang } from "../i18n";

const INTERVALS = [15, 30, 45, 60, 90, 120, 180];

export function daysPicker(name: string, days: number[]): string {
  return `<span class="days">${T.days.map((d, i) =>
    `<label><input type="checkbox" data-days="${name}" value="${i}" ${days.includes(i) ? "checked" : ""}/>${d}</label>`).join("")}</span>`;
}

function readDays(root: ParentNode, name: string): number[] {
  return [...root.querySelectorAll<HTMLInputElement>(`[data-days="${name}"]:checked`)].map((i) => +i.value);
}

const check = (k: string, v: boolean, label: string) =>
  `<label class="row"><input type="checkbox" data-k="${k}" ${v ? "checked" : ""}/> ${label}</label>`;

export async function settingsView(root: HTMLElement) {
  const [s, info, defaults] = await Promise.all([api.getSettings(), api.appInfo(), api.getDefaultSettings()]);
  const customInterval = !INTERVALS.includes(s.interval_minutes) && s.interval_minutes > 0;
  const paused = info.paused_until && info.paused_until * 1000 > Date.now();

  const st = T.settings;
  const opts = (pairs: [string, string][], cur: string) =>
    pairs.map(([v, l]) => `<option value="${v}" ${cur === v ? "selected" : ""}>${l}</option>`).join("");
  const until = info.paused_until && info.paused_until < 1e15
    ? new Date(info.paused_until * 1000).toLocaleString(locale(), { weekday: "long", hour: "2-digit", minute: "2-digit" })
    : "";

  root.innerHTML = `
  <section class="fade">
    <h1>${st.title}</h1>
    ${paused ? `<div class="panel row" style="justify-content:space-between"><span>${st.pausedUntil(until)}</span>
      <button data-a="resume">${st.resume}</button></div>` : ""}

    <div class="panel"><h2>${st.general}</h2>
      <label class="field"><span>${st.language}</span><select data-k="language">
        ${opts([["auto", st.languageAuto(DICTS[resolveLang("auto", info.system_lang)].langName)],
          ...LANGS.map((l): [string, string] => [l, DICTS[l].langName])], LANGS.includes(s.language as never) ? s.language : "auto")}</select></label>
      <label class="field"><span>${st.theme}</span><select data-k="theme">
        ${opts(["system", "light", "dark"].map((v): [string, string] => [v, st.themes[v]]), s.theme)}</select></label>
      <div class="field"><span>${st.startup}</span>${check("auto_start", s.auto_start, st.autoStart)}</div>
      <p class="muted">${st.background}</p>
    </div>

    <div class="panel"><h2>${st.reminders}</h2>
      <div class="field"><span>${st.automatic}</span>${check("reminders_enabled", s.reminders_enabled, st.enabled)}</div>
      <div class="field"><span>${st.form}</span><div>
        ${check("modes.light", s.modes.light, st.modeLight)}
        ${check("modes.text", s.modes.text, st.modeText)}
        ${check("modes.system", s.modes.system, st.modeSystem)}
        ${check("modes.sound", s.modes.sound, st.modeSound)}
        <p class="muted">${st.silent}</p></div></div>
      <label class="field"><span>${st.frequency}</span><span class="row"><select data-k="interval">
        <option value="0" ${s.interval_minutes === 0 ? "selected" : ""}>${st.noInterval}</option>
        ${INTERVALS.map((m) => `<option value="${m}" ${s.interval_minutes === m ? "selected" : ""}>${st.interval(m)}</option>`).join("")}
        <option value="custom" ${customInterval ? "selected" : ""}>${st.custom}</option></select>
        <input type="number" min="5" max="720" data-k="interval_custom" value="${s.interval_minutes}" ${customInterval ? "" : "hidden"} style="width:80px" aria-label="${st.minutes}"/> </span></label>
      <div class="field"><span>${st.window}</span><span class="row">${st.from} <input type="time" data-k="window_start" value="${s.window_start}"/> ${st.to} <input type="time" data-k="window_end" value="${s.window_end}"/></span></div>
      <div class="field"><span>${st.activeDays}</span>${daysPicker("active", s.active_days)}</div>
      <label class="field"><span>${st.duration}</span><span class="row"><input type="number" min="5" max="120" data-k="duration_seconds" value="${s.duration_seconds}" style="width:80px"/> ${st.seconds}</span></label>
    </div>

    <div class="panel"><h2>${st.fixedTitle}</h2>
      <p class="muted">${st.fixedNote}</p>
      <div id="fixed"></div>
      <div class="actions"><button data-a="add-fixed">${st.addFixed}</button>
        <button data-a="reset-moments">${st.resetMoments}</button></div>
    </div>

    <div class="panel"><h2>${st.morning}</h2>
      <div class="field"><span>${st.morning}</span>${check("morning.enabled", s.morning.enabled, st.morningOnce)}</div>
      <label class="field"><span>${st.notBefore}</span><input type="time" data-k="morning.earliest_time" value="${s.morning.earliest_time}"/></label>
      <label class="field"><span>${st.text}</span><textarea data-k="morning.text" rows="6" dir="auto">${esc(s.morning.text ?? info.morning_default)}</textarea></label>
      <div class="actions"><button data-a="reset-morning">${st.resetMorning}</button></div>
    </div>

    <div class="panel"><h2>${st.lightTitle}</h2>
      <div class="field"><span>${st.light}</span>${check("light.enabled", s.light.enabled, st.lightShow)}</div>
      <label class="field"><span>${st.color}</span><input type="color" data-k="light.color" value="${s.light.color}"/></label>
      <label class="field"><span>${st.size}</span><input type="range" min="16" max="72" data-k="light.size" value="${s.light.size}"/></label>
      <label class="field"><span>${st.opacity}</span><input type="range" min="0.15" max="1" step="0.05" data-k="light.opacity" value="${s.light.opacity}"/></label>
      <div class="field"><span>${st.options}</span><div>
        ${check("light.always_on_top", s.light.always_on_top, st.onTop)}
        ${check("light.animate", s.light.animate, st.pulse)}</div></div>
      <p class="muted">${st.lightMove}</p>
    </div>

    <div class="panel"><h2>${st.hebrewTitle}</h2>
      <label class="field"><span>${st.font}</span><select data-k="hebrew_font">
        ${Object.entries(HEBREW_FONTS).map(([k, f]) => `<option value="${k}" ${s.hebrew_font === k ? "selected" : ""}>${f.label()}</option>`).join("")}</select></label>
      <label class="field"><span>${st.size}</span><input type="range" min="0.8" max="1.6" step="0.05" data-k="hebrew_scale" value="${s.hebrew_scale}"/></label>
      <label class="field"><span>${st.divineName}</span><select data-k="divine_name">
        <option value="abbrev" ${s.divine_name !== "full" ? "selected" : ""}>${st.divineAbbrev}</option>
        <option value="full" ${s.divine_name === "full" ? "selected" : ""}>${st.divineFull}</option></select></label>
      <div class="item" style="text-align:center"><div class="he" lang="he">בְּכָל־דְּרָכֶיךָ דָעֵהוּ וְהוּא יְיַשֵּׁר אֹרְחֹתֶיךָ</div></div>
    </div>

    <div class="panel"><h2>${st.selectionTitle}</h2>
      <label class="field"><span>${st.method}</span><select data-k="selection">
        ${opts(["random", "sequential", "favorites", "personal", "categories"].map((v): [string, string] => [v, st.methods[v]]), s.selection)}</select></label>
      <div class="field"><span>${st.categories}</span><div class="cats">${CATEGORY_IDS
        .map((k) => `<label><input type="checkbox" data-cat value="${k}" ${s.selected_categories.includes(k) ? "checked" : ""}/> ${T.categories[k]}</label>`).join("")}</div></div>
      <p class="muted">${st.noRepeat}</p>
    </div>

    <div class="panel"><h2>${st.focusTitle}</h2>
      <div class="field"><span>${st.fullscreen}</span>${check("pause_when_fullscreen", s.pause_when_fullscreen, st.fullscreenNote)}</div>
      <label class="field"><span>${st.away}</span><span class="row">${st.awayBefore} <input type="number" min="1" max="120" data-k="away_minutes" value="${s.away_minutes}" style="width:70px"/> ${st.awayAfter}</span></label>
      <p class="muted">${st.focusNote}</p>
    </div>

    <div class="panel"><h2>${st.data}</h2>
      <p class="muted">${st.dataNote}<br/><code dir="ltr">${esc(info.data_dir)}</code></p>
      <div class="actions"><button data-a="reset-all">${st.resetAll}</button></div>
    </div>

    <div class="actions" style="position:sticky;bottom:0;background:var(--bg);padding:12px 0">
      <button class="primary" data-a="save">${T.common.save}</button>
      <button data-a="test">${st.test}</button>
    </div>
  </section>`;

  renderFixed(root, s.fixed);

  const q = <T extends HTMLElement = HTMLInputElement>(k: string) => root.querySelector<T>(`[data-k="${k}"]`)!;
  const interval = q<HTMLSelectElement>("interval");
  interval.onchange = () => (q("interval_custom").hidden = interval.value !== "custom");
  q<HTMLSelectElement>("theme").onchange = (e) => applyTheme((e.target as HTMLSelectElement).value);
  const heb = () => applyHebrew({ hebrew_font: q<HTMLSelectElement>("hebrew_font").value, hebrew_scale: +q("hebrew_scale").value });
  q<HTMLSelectElement>("hebrew_font").onchange = heb;
  q("hebrew_scale").oninput = heb;

  const btn = (a: string, f: () => void) => {
    const b = root.querySelector<HTMLElement>(`[data-a="${a}"]`);
    if (b) b.onclick = f;
  };
  btn("resume", async () => { await api.resume(); settingsView(root); });
  btn("add-fixed", () => {
    const list = readFixed(root);
    list.push({ id: "", label: T.settings.newFixed, time: "09:00", enabled: true, days: [], text: null, category: null });
    renderFixed(root, list);
  });
  btn("reset-moments", () => {
    const own = readFixed(root).filter((f) => !f.id.startsWith("moment-"));
    renderFixed(root, [...defaults.fixed, ...own]);
  });
  btn("reset-morning", () => (q<HTMLTextAreaElement>("morning.text").value = info.morning_default));
  btn("reset-all", async () => {
    await api.saveSettings(defaults);
    applyTheme(defaults.theme);
    applyHebrew(defaults);
    toast(T.settings.resetDone);
    if (resolveLang(defaults.language, info.system_lang) !== lang) location.reload();
    else settingsView(root);
  });
  // Aperçu avec les réglages affichés, même non enregistrés.
  btn("test", () => api.previewReminder(collect(root, s, info.morning_default)).catch((e) => toast(String(e))));
  btn("save", async () => {
    const next = collect(root, s, info.morning_default);
    try {
      await api.saveSettings(next);
      // A new language: the whole window (navigation included) is redrawn.
      if (resolveLang(next.language, info.system_lang) !== lang) return location.reload();
      toast(T.settings.savedDone);
    } catch (e) {
      toast(String(e));
    }
  });
}

function collect(root: HTMLElement, s: Settings, morningDefault: string): Settings {
  const q = <T extends HTMLElement = HTMLInputElement>(k: string) => root.querySelector<T>(`[data-k="${k}"]`)!;
  const on = (k: string) => q(k).checked;
  const iv = q<HTMLSelectElement>("interval").value;
  const morningText = q<HTMLTextAreaElement>("morning.text").value.trim();
  return {
    ...s,
    language: q<HTMLSelectElement>("language").value,
    theme: q<HTMLSelectElement>("theme").value,
    auto_start: on("auto_start"),
    reminders_enabled: on("reminders_enabled"),
    modes: { light: on("modes.light"), text: on("modes.text"), system: on("modes.system"), sound: on("modes.sound") },
    interval_minutes: iv === "custom" ? Math.max(5, +q("interval_custom").value || 60) : +iv,
    window_start: q("window_start").value || "08:00",
    window_end: q("window_end").value || "19:00",
    active_days: readDays(root, "active"),
    duration_seconds: Math.max(5, +q("duration_seconds").value || 15),
    fixed: readFixed(root),
    morning: {
      enabled: on("morning.enabled"),
      earliest_time: q("morning.earliest_time").value || "05:00",
      text: morningText && morningText !== morningDefault ? morningText : null,
    },
    light: {
      enabled: on("light.enabled"),
      color: q("light.color").value,
      size: +q("light.size").value,
      opacity: +q("light.opacity").value,
      always_on_top: on("light.always_on_top"),
      animate: on("light.animate"),
    },
    selection: q<HTMLSelectElement>("selection").value,
    selected_categories: [...root.querySelectorAll<HTMLInputElement>("[data-cat]:checked")].map((i) => i.value),
    pause_when_fullscreen: on("pause_when_fullscreen"),
    away_minutes: Math.max(1, +q("away_minutes").value || 5),
    hebrew_font: q<HTMLSelectElement>("hebrew_font").value,
    hebrew_scale: +q("hebrew_scale").value || 1,
    divine_name: q<HTMLSelectElement>("divine_name").value,
  };
}

function renderFixed(root: HTMLElement, list: FixedReminder[]) {
  const box = root.querySelector<HTMLElement>("#fixed")!;
  box.innerHTML = list.length ? "" : `<p class="muted">${T.settings.noFixed}</p>`;
  list.forEach((f, i) => {
    const el = document.createElement("div");
    el.className = `item fixed${f.enabled ? "" : " disabled"}`;
    el.dataset.id = f.id;
    el.innerHTML = `
      <div class="row">
        <input type="checkbox" data-f="enabled" ${f.enabled ? "checked" : ""} aria-label="${T.common.enabled}"/>
        <input type="time" data-f="time" value="${f.time}"/>
        <input data-f="label" value="${esc(f.label)}" style="flex:1" aria-label="${T.settings.fixedName}" dir="auto"/>
        <button class="link" data-f="del">${T.common.delete}</button>
      </div>
      <textarea data-f="text" rows="2" placeholder="${T.settings.fixedText}" style="margin-top:8px" dir="auto">${esc(f.text ?? "")}</textarea>
      <div class="row" style="margin-top:6px">
        <select data-f="category" aria-label="${T.settings.category}"><option value="">${T.settings.allCategories}</option>
          ${CATEGORY_IDS.map((k) => `<option value="${k}" ${f.category === k ? "selected" : ""}>${T.categories[k]}</option>`).join("")}</select>
        <span class="muted">${T.settings.fixedDays}</span>${daysPicker(`fixed-${i}`, f.days)}
      </div>`;
    el.querySelector<HTMLInputElement>("[data-f=enabled]")!.onchange = (e) =>
      el.classList.toggle("disabled", !(e.target as HTMLInputElement).checked);
    el.querySelector<HTMLElement>("[data-f=del]")!.onclick = () => el.remove();
    box.append(el);
  });
}

function readFixed(root: HTMLElement): FixedReminder[] {
  return [...root.querySelectorAll<HTMLElement>("#fixed .fixed")].map((el) => {
    const v = (k: string) => el.querySelector<HTMLInputElement>(`[data-f=${k}]`)!;
    const name = el.querySelector<HTMLInputElement>("[data-days]")?.dataset.days ?? "";
    return {
      id: el.dataset.id ?? "",
      enabled: v("enabled").checked,
      time: v("time").value || "12:00",
      label: v("label").value.trim(),
      text: v("text").value.trim() || null,
      category: v("category").value || null,
      days: readDays(el, name),
    };
  });
}

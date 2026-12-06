// Bibliothèque et textes personnels (§11, §13).
import { api, type Content } from "../api";
import { CATEGORY_IDS } from "../config";
import { T } from "../i18n";
import { esc } from "../dom";
import { contentBlock, toast } from "./reading";

type Filter = "all" | "builtin" | "personal";
let filter: Filter = "all";

export async function textsView(root: HTMLElement) {
  const lib = await api.getLibrary();
  const shown = lib.filter((c) => filter === "all" || (filter === "builtin") === c.is_builtin);
  root.innerHTML = `
    <section class="fade">
      <h1>${T.nav.texts}</h1>
      <div class="row" style="justify-content:space-between;margin-bottom:14px">
        <div class="row" role="radiogroup" aria-label="${T.texts.filter}">
          ${(["all", "builtin", "personal"] as Filter[])
            .map((f) => `<label><input type="radio" name="f" value="${f}" ${f === filter ? "checked" : ""}/> ${
              { all: T.texts.all, builtin: T.texts.builtin, personal: T.texts.personal }[f]}</label>`)
            .join(" ")}
        </div>
        <button class="primary" data-a="new">${T.texts.add}</button>
      </div>
      <div id="editor"></div>
      <div id="list"></div>
      <div class="actions"><button data-a="restore">${T.texts.restore}</button></div>
      <p class="muted">${T.texts.note}</p>
    </section>`;

  root.querySelectorAll<HTMLInputElement>("input[name=f]").forEach((r) => (r.onchange = () => {
    filter = r.value as Filter;
    textsView(root);
  }));
  root.querySelector<HTMLElement>("[data-a=new]")!.onclick = () => openEditor(root, null);
  root.querySelector<HTMLElement>("[data-a=restore]")!.onclick = async () => {
    await api.restoreBuiltin();
    toast(T.texts.restored);
    textsView(root);
  };

  const list = root.querySelector("#list")!;
  if (!shown.length) list.innerHTML = `<p class="muted">${T.texts.empty}</p>`;
  for (const c of shown) {
    const el = document.createElement("div");
    el.className = `item${c.enabled ? "" : " disabled"}`;
    el.innerHTML = `
      ${c.title ? `<h3>${esc(c.title)}</h3>` : ""}
      ${contentBlock(c)}
      <div class="row" style="margin-top:8px">
        <label><input type="checkbox" data-a="enabled" ${c.enabled ? "checked" : ""}/> ${T.common.enabled}</label>
        <button class="link" data-a="fav">${c.favorite ? T.common.favorite : T.common.favoriteOff}</button>
        ${c.is_builtin ? "" : `<button class="link" data-a="edit">${T.common.edit}</button>`}
        <button class="link" data-a="dup">${T.common.duplicate}</button>
        ${c.is_builtin ? `<span class="tag">${T.common.builtin}</span>` : `<button class="link" data-a="del">${T.common.delete}</button>`}
      </div>`;
    el.querySelector<HTMLInputElement>("[data-a=enabled]")!.onchange = async (e) => {
      await api.setTextEnabled(c.id, (e.target as HTMLInputElement).checked);
      el.classList.toggle("disabled");
    };
    el.querySelector<HTMLElement>("[data-a=fav]")!.onclick = async () => {
      await api.setFavorite(c.id, !c.favorite);
      textsView(root);
    };
    el.querySelector<HTMLElement>("[data-a=edit]")?.addEventListener("click", () => openEditor(root, c));
    el.querySelector<HTMLElement>("[data-a=dup]")!.onclick = () =>
      openEditor(root, { ...c, id: "", is_builtin: false, title: c.title ? `${c.title}${T.common.copySuffix}` : null });
    el.querySelector<HTMLElement>("[data-a=del]")?.addEventListener("click", async () => {
      if (!el.querySelector(".confirm")) {
        el.insertAdjacentHTML("beforeend", `<div class="row confirm" style="margin-top:6px">${T.texts.confirmDelete}
          <button data-a="yes">${T.common.delete}</button><button data-a="no">${T.common.cancel}</button></div>`);
        el.querySelector<HTMLElement>("[data-a=no]")!.onclick = () => el.querySelector(".confirm")!.remove();
        el.querySelector<HTMLElement>("[data-a=yes]")!.onclick = async () => {
          await api.deletePersonalText(c.id);
          textsView(root);
        };
      }
    });
    list.append(el);
  }
}

function openEditor(root: HTMLElement, c: Content | null) {
  const t: Content = c ?? {
    id: "", kind: "personal", title: null, text_he: null, text_fr: null, text_en: null, reference: null,
    source_url: null, categories: [], is_excerpt: false, is_builtin: false, enabled: true, favorite: false,
  };
  const box = root.querySelector<HTMLElement>("#editor")!;
  const v = (x: string | null) => esc(x ?? "");
  box.innerHTML = `
    <div class="panel">
      <h2>${t.id ? T.texts.editTitle : T.texts.newTitle}</h2>
      <label class="field"><span>${T.texts.title}</span><input name="title" value="${v(t.title)}" dir="auto" /></label>
      <label class="field"><span>${T.texts.hebrew}</span>
        <textarea name="text_he" rows="2" dir="rtl" lang="he" class="he" style="font-size:1.2em">${v(t.text_he)}</textarea></label>
      <label class="field"><span>${T.texts.french}</span><textarea name="text_fr" rows="3" lang="fr" dir="ltr">${v(t.text_fr)}</textarea></label>
      <label class="field"><span>${T.texts.english}</span><textarea name="text_en" rows="2" lang="en" dir="ltr">${v(t.text_en)}</textarea></label>
      <label class="field"><span>${T.texts.reference}</span><input name="reference" value="${v(t.reference)}" placeholder="${T.texts.referenceHint}" dir="auto" /></label>
      <label class="field"><span>${T.texts.source}</span><input name="source_url" value="${v(t.source_url)}" placeholder="https://www.sefaria.org/…" dir="ltr" /></label>
      <label class="field"><span>${T.texts.excerpt}</span><input type="checkbox" name="is_excerpt" ${t.is_excerpt ? "checked" : ""}/></label>
      <div class="field"><span>${T.texts.categories}</span><div class="cats">${CATEGORY_IDS
        .map((k) => `<label><input type="checkbox" name="cat" value="${k}" ${t.categories.includes(k) ? "checked" : ""}/> ${T.categories[k]}</label>`)
        .join("")}</div></div>
      <div class="field"><span>${T.texts.preview}</span><div class="item" id="preview"></div></div>
      <p class="muted" id="err" role="alert"></p>
      <div class="actions"><button class="primary" data-a="save">${T.common.save}</button><button data-a="cancel">${T.common.cancel}</button></div>
    </div>`;

  const read = (): Content => {
    const val = (n: string) => {
      const s = box.querySelector<HTMLInputElement | HTMLTextAreaElement>(`[name=${n}]`)!.value.trim();
      return s || null;
    };
    return {
      ...t,
      title: val("title"), text_he: val("text_he"), text_fr: val("text_fr"), text_en: val("text_en"),
      reference: val("reference"), source_url: val("source_url"),
      is_excerpt: box.querySelector<HTMLInputElement>("[name=is_excerpt]")!.checked,
      categories: [...box.querySelectorAll<HTMLInputElement>("[name=cat]:checked")].map((i) => i.value),
    };
  };
  const preview = () => (box.querySelector("#preview")!.innerHTML = contentBlock(read()));
  box.oninput = preview;
  preview();
  box.querySelector<HTMLElement>("[data-a=cancel]")!.onclick = () => (box.innerHTML = "");
  box.querySelector<HTMLElement>("[data-a=save]")!.onclick = async () => {
    try {
      await api.savePersonalText(read());
      filter = filter === "builtin" ? "all" : filter;
      toast(T.texts.savedText);
      textsView(root);
    } catch (e) {
      box.querySelector("#err")!.textContent = String(e);
    }
  };
  box.scrollIntoView({ behavior: "smooth" });
  box.querySelector<HTMLElement>("[name=title]")!.focus();
}

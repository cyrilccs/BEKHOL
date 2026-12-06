// Lecture : Passouk (§15), Merci (§17), Kavana (§18), Favoris.
import { getCurrentWindow } from "@tauri-apps/api/window";
import { openUrl } from "@tauri-apps/plugin-opener";
import { api, type Content } from "../api";
import { esc, dirOf } from "../dom";
import { T, localText } from "../i18n";

export function contentBlock(c: Content): string {
  const cats = c.categories.map((k) => `<span class="tag">${esc(T.categories[k] ?? k)}</span>`).join("");
  const fr = localText(c);
  return `
    ${c.text_he ? `<div class="he" lang="he">${esc(c.text_he)}</div>` : ""}
    ${fr ? `<div class="fr" dir="${dirOf(fr)}">${esc(fr)}</div>` : ""}
    ${c.reference ? `<p class="muted" style="margin-top:12px">${esc(c.reference)}${c.is_excerpt ? T.common.excerpt : ""}</p>` : ""}
    <div>${cats}</div>`;
}

export function toast(msg: string) {
  const t = document.createElement("div");
  t.className = "toast";
  t.setAttribute("role", "status");
  t.textContent = msg;
  document.body.append(t);
  setTimeout(() => t.remove(), 2200);
}

function plainText(c: Content): string {
  return [c.text_he, localText(c), c.reference].filter(Boolean).join("\n");
}

async function showOne(root: HTMLElement, kind: "verse" | "thanks", again: string, given?: Content) {
  const c = given ?? (await api.pickText(kind));
  if (!c) {
    root.innerHTML = `<p class="muted">${T.reading.noText}</p>`;
    return;
  }
  root.innerHTML = `
    <section class="reading fade">
      ${contentBlock(c)}
      <div class="actions">
        <button class="primary" data-a="again">${again}</button>
        <button data-a="fav" aria-pressed="${c.favorite}">${c.favorite ? T.common.favorite : T.common.addFavorite}</button>
        <button data-a="copy">${T.common.copy}</button>
        ${c.source_url ? `<button data-a="src">${T.common.openSefaria}</button>` : ""}
        <button data-a="close">${T.common.close}</button>
      </div>
    </section>`;
  root.querySelector<HTMLElement>("[data-a=again]")!.onclick = () => showOne(root, kind, again);
  root.querySelector<HTMLElement>("[data-a=fav]")!.onclick = async () => {
    c.favorite = !c.favorite;
    await api.setFavorite(c.id, c.favorite);
    showOne(root, kind, again, c);
  };
  root.querySelector<HTMLElement>("[data-a=copy]")!.onclick = async () => {
    await navigator.clipboard.writeText(plainText(c));
    toast(T.common.copied);
  };
  const src = root.querySelector<HTMLElement>("[data-a=src]");
  if (src) src.onclick = () => openUrl(c.source_url!);
  root.querySelector<HTMLElement>("[data-a=close]")!.onclick = () => getCurrentWindow().close();
}

export const verseView = (root: HTMLElement) => showOne(root, "verse", T.reading.anotherVerse);
export const thanksView = (root: HTMLElement) => showOne(root, "thanks", T.reading.anotherThanks);

export async function kavanaView(root: HTMLElement) {
  const k = await api.getKavana();
  root.innerHTML = `
    <section class="fade">
      <p class="prompt">${esc(k.prompt)}</p>
      <ul class="kavana-list">${k.options.map((o) => `<li>${esc(o)}</li>`).join("")}</ul>
      <div class="actions" style="justify-content:center">
        <button data-a="edit">${T.reading.customize}</button>
        <button data-a="close">${T.common.close}</button>
      </div>
      <div id="edit" hidden class="panel" style="margin-top:20px">
        <h2>${T.reading.mine}</h2>
        <textarea rows="9">${esc(k.options.join("\n"))}</textarea>
        <div class="actions">
          <button class="primary" data-a="save">${T.common.save}</button>
          <button data-a="reset">${T.reading.reset}</button>
        </div>
      </div>
    </section>`;
  const edit = root.querySelector<HTMLElement>("#edit")!;
  root.querySelector<HTMLElement>("[data-a=edit]")!.onclick = () => (edit.hidden = !edit.hidden);
  root.querySelector<HTMLElement>("[data-a=close]")!.onclick = () => getCurrentWindow().close();
  const save = async (options: string[] | null) => {
    const s = await api.getSettings();
    s.kavana_options = options;
    await api.saveSettings(s);
    toast(T.common.saved);
    kavanaView(root);
  };
  root.querySelector<HTMLElement>("[data-a=save]")!.onclick = () => {
    const lines = edit.querySelector("textarea")!.value.split("\n").map((l) => l.trim()).filter(Boolean);
    save(lines.length ? lines : null);
  };
  root.querySelector<HTMLElement>("[data-a=reset]")!.onclick = () => save(null);
}

export async function favoritesView(root: HTMLElement) {
  const favs = (await api.getLibrary()).filter((c) => c.favorite);
  root.innerHTML = `<section class="fade"><h1>${T.nav.favorites}</h1>
    ${favs.length ? "" : `<p class="muted">${T.reading.noFavorites}</p>`}
    <div id="list"></div></section>`;
  const list = root.querySelector("#list")!;
  for (const c of favs) {
    const el = document.createElement("div");
    el.className = "item";
    el.innerHTML = `${contentBlock(c)}<div class="actions"><button data-a="rm">${T.reading.removeFavorite}</button></div>`;
    el.querySelector<HTMLElement>("[data-a=rm]")!.onclick = async () => {
      await api.setFavorite(c.id, false);
      el.remove();
    };
    list.append(el);
  }
}

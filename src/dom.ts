// Petits utilitaires DOM, sans framework.
export function esc(s: string): string {
  return s.replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]!);
}

export function $(sel: string, root: ParentNode = document): HTMLElement {
  return root.querySelector<HTMLElement>(sel)!;
}

/** Détecte la direction d'un texte libre (hébreu → RTL). */
export function dirOf(s: string | null | undefined): "rtl" | "ltr" {
  return s && /[֐-׿]/.test(s) && !/[A-Za-zÀ-ÿ]/.test(s.slice(0, 20)) ? "rtl" : "ltr";
}

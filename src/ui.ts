// Petits utilitaires d'interface (sans framework). Tout texte venant d'Internet passe par
// textContent (via `h`), jamais par innerHTML.

export type Child = Node | string | number | null | false | undefined;

export function h<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  props: Record<string, unknown> = {},
  ...children: (Child | Child[])[]
): HTMLElementTagNameMap[K] {
  const el = document.createElement(tag);
  for (const [k, v] of Object.entries(props)) {
    if (v == null || v === false) continue;
    if (k === "class") el.className = String(v);
    else if (k.startsWith("on") && typeof v === "function") el.addEventListener(k.slice(2).toLowerCase(), v as EventListener);
    else if (k === "style" || k.startsWith("aria-") || k.startsWith("data-")) el.setAttribute(k, String(v));
    else if (k in el && k !== "list" && k !== "form") (el as unknown as Record<string, unknown>)[k] = v;
    else el.setAttribute(k, v === true ? "" : String(v)); // `list` et `form` sont en lecture seule
  }
  for (const c of children.flat()) {
    if (c == null || c === false) continue;
    el.append(c instanceof Node ? c : String(c));
  }
  return el;
}

export function clear(el: HTMLElement) {
  el.replaceChildren();
}

export function errText(e: unknown): string {
  return typeof e === "string" ? e : e instanceof Error ? e.message : JSON.stringify(e);
}

export const fmtNum = (n: number) =>
  n >= 1e6 ? `${(n / 1e6).toFixed(1)} M` : n >= 1e3 ? `${(n / 1e3).toFixed(0)} k` : String(n);

export const fmtSize = (b: number) =>
  b >= 1048576 ? `${(b / 1048576).toFixed(1)} Mo` : `${Math.max(1, Math.round(b / 1024))} ko`;

export const badge = (text: string, cls = "") => h("span", { class: `badge ${cls}` }, text);

export function toast(kind: "ok" | "err" | "info", text: string, ms = 5500) {
  let box = document.getElementById("toasts");
  if (!box) {
    box = h("div", { id: "toasts" });
    document.body.append(box);
  }
  const t = h("div", { class: `toast ${kind}`, role: "status" }, text);
  box.append(t);
  setTimeout(() => t.remove(), ms);
}

export interface ModalHandle {
  body: HTMLElement;
  close(): void;
}

export function modal(title: string, wide = false): ModalHandle {
  const body = h("div", { class: "modal-body" });
  const close = () => {
    overlay.remove();
    document.removeEventListener("keydown", onKey);
  };
  const onKey = (e: KeyboardEvent) => e.key === "Escape" && close();
  const overlay = h(
    "div",
    { class: "overlay", onclick: (e: Event) => e.target === overlay && close() },
    h(
      "div",
      { class: `modal${wide ? " wide" : ""}`, role: "dialog", "aria-label": title },
      h("div", { class: "modal-head" }, h("h2", {}, title), h("button", { class: "btn ghost", onclick: close, "aria-label": "Fermer" }, "✕")),
      body,
    ),
  );
  document.addEventListener("keydown", onKey);
  document.body.append(overlay);
  return { body, close };
}

export function confirmDialog(title: string, text: string, okLabel: string, danger = false): Promise<boolean> {
  return new Promise((resolve) => {
    const m = modal(title);
    const done = (v: boolean) => {
      m.close();
      resolve(v);
    };
    m.body.append(
      h("p", {}, text),
      h(
        "div",
        { class: "row end" },
        h("button", { class: "btn ghost", onclick: () => done(false) }, "Annuler"),
        h("button", { class: `btn ${danger ? "danger" : "primary"}`, onclick: () => done(true) }, okLabel),
      ),
    );
  });
}

const ICONS: Record<string, string> = {
  search: '<path d="M11 4a7 7 0 1 0 4.2 12.6l4.1 4.1 1.4-1.4-4.1-4.1A7 7 0 0 0 11 4Zm0 2a5 5 0 1 1 0 10 5 5 0 0 1 0-10Z"/>',
  mods: '<path d="M4 4h7v7H4V4Zm9 0h7v7h-7V4ZM4 13h7v7H4v-7Zm9 0h7v7h-7v-7Z"/>',
  packs: '<path d="M12 2 3 6.5v11L12 22l9-4.5v-11L12 2Zm0 2.2 5.8 2.9L12 10 6.2 7.1 12 4.2ZM5 8.7l6 3v7.6l-6-3V8.7Zm8 10.6v-7.6l6-3v7.6l-6 3Z"/>',
  add: '<path d="M11 4h2v7h7v2h-7v7h-2v-7H4v-2h7V4Z"/>',
  settings:
    '<path d="M12 8.5a3.5 3.5 0 1 0 0 7 3.5 3.5 0 0 0 0-7Zm8.4 5.2-.1-.9 1.8-1.4-1.8-3.1-2.2.8a7 7 0 0 0-1.5-.9L16.3 5h-3.6l-.3 2.2a7 7 0 0 0-1.5.9l-2.2-.8-1.8 3.1 1.8 1.4-.1.9.1.9-1.8 1.4 1.8 3.1 2.2-.8c.5.4 1 .7 1.5.9l.3 2.2h3.6l.3-2.2c.5-.2 1-.5 1.5-.9l2.2.8 1.8-3.1-1.8-1.4.1-.9Z"/>',
  play: '<path d="M8 5v14l11-7L8 5Z"/>',
};

export function icon(name: keyof typeof ICONS): HTMLElement {
  const s = h("span", { class: "ico" });
  s.innerHTML = `<svg viewBox="0 0 24 24" width="18" height="18" fill="currentColor" aria-hidden="true">${ICONS[name]}</svg>`;
  return s;
}

export function promptDialog(title: string, label: string, initial: string, okLabel = "Valider"): Promise<string | null> {
  return new Promise((resolve) => {
    const m = modal(title);
    const input = h("input", { type: "text", value: initial, "aria-label": label });
    const done = (v: string | null) => {
      m.close();
      resolve(v);
    };
    input.addEventListener("keydown", (e) => e.key === "Enter" && done(input.value.trim() || null));
    m.body.append(
      h("label", {}, label, input),
      h(
        "div",
        { class: "row end" },
        h("button", { class: "btn ghost", onclick: () => done(null) }, "Annuler"),
        h("button", { class: "btn primary", onclick: () => done(input.value.trim() || null) }, okLabel),
      ),
    );
    input.focus();
    input.select();
  });
}

/** Ajoute des enfants en ignorant `false`/`null`/`undefined` (pratique pour les `cond && element`). */
export function add(el: HTMLElement, ...c: (Child | Child[])[]) {
  for (const x of c.flat()) if (x != null && x !== false) el.append(typeof x === "number" ? String(x) : x);
}

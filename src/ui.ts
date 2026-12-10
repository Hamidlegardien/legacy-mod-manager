// Petits utilitaires d'interface (sans framework). Tout texte venant d'Internet passe par
// textContent (via `h`), jamais par innerHTML.

import {
  AlertTriangle, Blocks, Check, CircleCheck, Copy, Download, ExternalLink, Eye, FileUp, FolderOpen, Hammer, Flame, Feather, Inbox, Info, Layers,
  Minus, Monitor, Moon, Package, Pencil, Play, Plus, Rocket, Search, Settings, Shapes, Sparkles, Square, Sun, Trash2, Undo2, Upload, X, createElement,
} from "lucide";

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

const TOAST_ICON = { ok: "ok", err: "warn", info: "info" } as const;

export function toastBox(): HTMLElement {
  let box = document.getElementById("toasts");
  if (!box) {
    box = h("div", { id: "toasts" });
    document.body.append(box);
  }
  return box;
}

export function toast(kind: "ok" | "err" | "info", text: string, ms = 5500) {
  const box = toastBox();
  const t = h("div", { class: `toast ${kind}`, role: kind === "err" ? "alert" : "status" }, icon(TOAST_ICON[kind], 20), h("span", { class: "toast-text" }, text));
  box.append(t);
  // Sortie en fondu avant le retrait.
  setTimeout(() => {
    t.classList.add("leaving");
    setTimeout(() => t.remove(), 220);
  }, ms);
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
      h("div", { class: "modal-head" }, h("h2", {}, title), h("button", { class: "btn ghost icon-btn", onclick: close, "aria-label": "Fermer", title: "Fermer" }, icon("close"))),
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

// Une seule bibliothèque d'icônes (Lucide, en SVG). On n'importe que celles qu'on utilise.
const ICONS = {
  search: Search, mods: Blocks, packs: Layers, add: Upload, settings: Settings, play: Play, close: X, minimize: Minus, maximize: Square, restore: Copy,
  download: Download, ok: CircleCheck, warn: AlertTriangle, info: Info, trash: Trash2, edit: Pencil, folder: FolderOpen, external: ExternalLink,
  sun: Sun, moon: Moon, system: Monitor, package: Package, sparkles: Sparkles, inbox: Inbox, rocket: Rocket, undo: Undo2, plus: Plus, file: FileUp,
  check: Check, eye: Eye, forge: Hammer, neoforge: Flame, fabric: Feather, quilt: Shapes,
};
export type IconName = keyof typeof ICONS;

export function icon(name: IconName, size = 18): HTMLElement {
  const s = h("span", { class: "ico" });
  s.append(createElement(ICONS[name], { width: size, height: size, "stroke-width": 1.8, "aria-hidden": "true" }));
  return s;
}

/** Zone vide sympathique : icône dans une bulle de verre, un titre et une phrase. */
export function emptyState(name: IconName, title: string, text = ""): HTMLElement {
  return h("div", { class: "empty" }, h("div", { class: "empty-ico" }, icon(name, 28)), h("strong", {}, title), text && h("p", { class: "muted" }, text));
}

/** Squelettes de chargement (cartes de verre qui brillent). */
export function skeletons(count = 4): HTMLElement[] {
  return Array.from({ length: count }, () =>
    h("div", { class: "skel-card", "aria-hidden": "true" }, h("div", { class: "skel skel-ico" }), h("div", { class: "skel-lines" }, h("div", { class: "skel" }), h("div", { class: "skel short" }), h("div", { class: "skel" }))),
  );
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

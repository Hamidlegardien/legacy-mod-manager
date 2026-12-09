// Thème de l'interface : Sombre, Clair (« Glace ») ou Système. Préférence gardée dans localStorage
// (réglage purement visuel, sans lien avec les réglages Rust).
import { api } from "./api";

export type ThemePref = "dark" | "light" | "system";

const KEY = "lmm.theme";
const media = window.matchMedia("(prefers-color-scheme: dark)");

export function getThemePref(): ThemePref {
  const v = localStorage.getItem(KEY);
  return v === "dark" || v === "light" ? v : "system";
}

const isDark = (pref: ThemePref) => (pref === "system" ? media.matches : pref === "dark");

/** Pose le thème sur <html> puis (re)règle le flou Windows. Sans flou (navigateur, Windows 10 ancien), le fond reste opaque. */
export function applyTheme(pref: ThemePref = getThemePref()) {
  const dark = isDark(pref);
  const root = document.documentElement;
  root.dataset.theme = dark ? "dark" : "light";
  api
    .applyWindowEffect(dark)
    .then((fx) => (root.dataset.fx = fx))
    .catch(() => (root.dataset.fx = "none"));
}

export function setThemePref(pref: ThemePref) {
  localStorage.setItem(KEY, pref);
  applyTheme(pref);
}

export function initTheme() {
  applyTheme();
  media.addEventListener("change", () => getThemePref() === "system" && applyTheme());
}

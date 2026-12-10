import { getCurrentWebview } from "@tauri-apps/api/webview";
import { getCurrentWindow } from "@tauri-apps/api/window";
import "./styles/theme.css";
import "./styles/app.css";
import logo from "../assets/logo.svg";
import { api } from "./api";
import { drop, refresh, setNavigator, startProgressListener, state, type ViewId } from "./state";
import { checkOnStart } from "./update";
import { initTheme } from "./theme";
import { errText, h, icon, toast } from "./ui";
import { manualView } from "./views/manual";
import { modpacksView } from "./views/modpacks";
import { myModsView } from "./views/mymods";
import { searchView } from "./views/search";
import { settingsView } from "./views/settings";
import { runSetup } from "./views/setup";

const NAV: { id: ViewId; label: string; ico: Parameters<typeof icon>[0]; render: (root: HTMLElement) => void }[] = [
  { id: "search", label: "Rechercher", ico: "search", render: searchView },
  { id: "mods", label: "Mes mods", ico: "mods", render: myModsView },
  { id: "packs", label: "Modpacks", ico: "packs", render: modpacksView },
  { id: "manual", label: "Ajouter manuellement", ico: "add", render: manualView },
  { id: "settings", label: "Réglages", ico: "settings", render: settingsView },
];

const app = document.getElementById("app") as HTMLElement;
const DRAG = { "data-tauri-drag-region": "" };

/** Barre de titre en verre (la fenêtre n'a plus de cadre système) : logo, nom, réduire / agrandir / fermer. */
function titlebar(): HTMLElement {
  const win = getCurrentWindow();
  const maxBtn = h("button", { class: "tb-btn", onclick: () => void win.toggleMaximize() });
  const syncMax = async () => {
    const maximized = await win.isMaximized();
    const label = maximized ? "Restaurer" : "Agrandir";
    maxBtn.replaceChildren(icon(maximized ? "restore" : "maximize", 14));
    maxBtn.setAttribute("aria-label", label);
    maxBtn.title = label;
  };
  void syncMax();
  void win.onResized(() => void syncMax());
  return h(
    "header",
    { class: "titlebar", ...DRAG },
    h("div", { class: "tb-brand", ...DRAG }, h("img", { src: logo, alt: "", ...DRAG }), h("span", DRAG, "Legacy ", h("b", DRAG, "Mods"))),
    h("div", { class: "tb-spacer", ...DRAG }),
    h("button", { class: "tb-btn", "aria-label": "Réduire", title: "Réduire", onclick: () => void win.minimize() }, icon("minimize", 14)),
    maxBtn,
    h("button", { class: "tb-btn close", "aria-label": "Fermer", title: "Fermer", onclick: () => void win.close() }, icon("close", 16)),
  );
}

function shell() {
  const content = h("main", { class: "content" });
  const nav = h("nav", { class: "sidebar", "aria-label": "Navigation" });

  async function show(id: ViewId) {
    drop.handler = null;
    await refresh().catch((e) => toast("err", errText(e)));
    nav.replaceChildren(
      ...NAV.map((n) => h("button", { class: `nav-item${n.id === id ? " active" : ""}`, "aria-current": n.id === id ? "page" : null, onclick: () => void show(n.id) }, icon(n.ico), n.label)),
      h("div", { class: "grow" }),
      h("div", { class: "muted small-text" }, state.settings.mode === "modpack" ? "Mode modpack" : "Mode manuel"),
      state.settings.launcher_path && h("button", { class: "btn", onclick: () => api.launchLauncher().catch((e) => toast("err", errText(e))) }, icon("rocket"), "Ouvrir Legacy Launcher"),
    );
    content.replaceChildren();
    NAV.find((n) => n.id === id)?.render(content);
    content.scrollTop = 0;
  }

  setNavigator((v) => void show(v));
  app.replaceChildren(h("div", { class: "layout" }, nav, content));
  void show("search");
}

async function boot() {
  initTheme();
  document.body.prepend(h("div", { class: "bg", "aria-hidden": "true" }, h("i"), h("i"), h("i")), titlebar());
  startProgressListener();
  // Glisser-déposer de fichiers (fourni par Tauri : on récupère les chemins réels).
  void getCurrentWebview().onDragDropEvent((e) => {
    const t = e.payload.type;
    document.body.classList.toggle("dragging", t === "enter" || t === "over");
    if (t === "drop") drop.handler?.(e.payload.paths);
  });
  try {
    await refresh();
  } catch (e) {
    toast("err", errText(e));
  }
  if (!state.settings.setup_done) await runSetup(app, shell);
  else shell();
  void checkOnStart();
}

void boot();

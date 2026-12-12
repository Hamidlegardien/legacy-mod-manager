import { getVersion } from "@tauri-apps/api/app";
import { open } from "@tauri-apps/plugin-dialog";
import { api, type Settings } from "../api";
import { refresh, state } from "../state";
import { autoCheck, manualCheck, setAutoCheck } from "../update";
import { getThemePref, setThemePref, type ThemePref } from "../theme";
import { errText, h, icon, toast, type IconName } from "../ui";

/** Sélecteur Sombre / Clair / Système (réglage purement visuel, gardé dans localStorage). */
function themeSelector(): HTMLElement {
  const options: [ThemePref, string, IconName][] = [["dark", "Sombre", "moon"], ["light", "Clair", "sun"], ["system", "Système", "system"]];
  const wrap = h("div", { class: "seg", role: "group", "aria-label": "Thème de l'interface" });
  const draw = () =>
    wrap.replaceChildren(
      ...options.map(([value, label, ico]) =>
        h("button", { type: "button", "aria-pressed": getThemePref() === value ? "true" : "false", onclick: () => (setThemePref(value), draw()) }, icon(ico, 16), label),
      ),
    );
  draw();
  return wrap;
}

export const SUBFOLDER_TEXT: Record<Settings["subfolders"], string> = {
  off: "Pas de séparation : un seul dossier mods pour tout.",
  family: "Un dossier par famille de versions (ex. Forge-1.12, Fabric-1.19).",
  version: "Un dossier par version (ex. Forge 1.12.2).",
};

export function pathField(label: string, value: string, opts: { directory?: boolean; exe?: boolean } = {}) {
  const input = h("input", { type: "text", value, spellcheck: false });
  const browse = h(
    "button",
    {
      class: "btn",
      type: "button",
      onclick: async () => {
        const p = await open(opts.exe ? { multiple: false, filters: [{ name: "Programme", extensions: ["exe"] }] } : { directory: true, multiple: false });
        if (typeof p === "string") input.value = p;
      },
    },
    "Parcourir…",
  );
  return { input, el: h("label", {}, label, h("div", { class: "row nowrap" }, input, browse)) };
}

export function subfoldersSelect(value: Settings["subfolders"]) {
  const sel = h(
    "select",
    {},
    ...(Object.keys(SUBFOLDER_TEXT) as Settings["subfolders"][]).map((k) => h("option", { value: k, selected: k === value }, SUBFOLDER_TEXT[k])),
  );
  return sel;
}

export function settingsView(root: HTMLElement) {
  const s = state.settings;
  const mc = pathField("Dossier .minecraft de Legacy Launcher", s.minecraft_dir);
  const sub = subfoldersSelect(s.subfolders);
  const override = pathField("Chemin du dossier mods (laisse vide pour le choix automatique)", s.mods_dir_override);
  const launcher = pathField("Chemin de Legacy Launcher (.exe, optionnel)", s.launcher_path, { exe: true });
  const mode = h(
    "select",
    {},
    h("option", { value: "manual", selected: s.mode === "manual" }, "Manuel : les mods vont directement dans le dossier mods"),
    h("option", { value: "modpack", selected: s.mode === "modpack" }, "Modpack : les mods vont dans des modpacks gérés par l'appli"),
  );
  const key = h("input", { type: "password", value: s.curseforge_key, autocomplete: "off", placeholder: "Clé API CurseForge (optionnelle)" });
  const versionSel = h("select", {}, ...state.installed.map((v) => h("option", { value: v.id }, v.id)));

  async function save() {
    try {
      const next: Settings = {
        ...state.settings,
        minecraft_dir: mc.input.value.trim(),
        subfolders: sub.value as Settings["subfolders"],
        mods_dir_override: override.input.value.trim(),
        launcher_path: launcher.input.value.trim(),
        mode: mode.value as Settings["mode"],
        curseforge_key: key.value.trim(),
      };
      await api.saveSettings(next);
      await refresh();
      toast("ok", "Réglages enregistrés.");
    } catch (e) {
      toast("err", errText(e));
    }
  }

  root.append(
    h("h1", {}, "Réglages"),
    updatePanel(),
    h("section", { class: "panel" }, h("h3", {}, "Apparence"), h("p", { class: "muted" }, "Sombre (Aurore Émeraude), clair (Glace) ou le thème de Windows."), themeSelector()),
    h(
      "section",
      { class: "panel" },
      h("h3", {}, "Legacy Launcher"),
      mc.el,
      h("p", { class: "muted" }, "Si Legacy Launcher est installé, ce dossier et les sous-dossiers sont lus automatiquement dans ses réglages. Pour forcer un autre dossier de mods, utilise le champ « Chemin du dossier mods »."),
      h("div", { class: "row" }, h("button", { class: "btn", onclick: async () => { const d = await api.detectMinecraftDir(); if (d) mc.input.value = d; else toast("info", "Aucun dossier détecté : indique-le à la main."); } }, "Détecter automatiquement")),
      h("label", {}, "Option « Sous-dossiers » de Legacy Launcher (Paramètres → Minecraft → Game folder)", sub),
      h("p", { class: "muted" }, "Mets ici le même réglage que dans le launcher. Les dossiers séparés se trouvent dans .minecraft/home/<nom>."),
      override.el,
      state.installed.length > 0 &&
        h(
          "div",
          { class: "row" },
          h("label", {}, "Remplir avec le dossier mods d'une version installée : ", versionSel),
          h("button", { class: "btn", onclick: async () => { try { override.input.value = await api.modsDirForVersion(versionSel.value); } catch (e) { toast("err", errText(e)); } } }, "Utiliser"),
        ),
      launcher.el,
    ),
    h(
      "section",
      { class: "panel" },
      h("h3", {}, "Mode d'utilisation"),
      mode,
      h("h3", {}, "CurseForge"),
      h("p", { class: "muted" }, "Sans clé, CurseForge est désactivé (Modrinth marche sans clé). La clé reste sur ton ordinateur."),
      key,
      h("div", { class: "row" }, h("button", { class: "btn", onclick: () => api.openExternal("https://console.curseforge.com/").catch((e) => toast("err", errText(e))) }, "Obtenir une clé")),
    ),
    h(
      "div",
      { class: "row end" },
      h("button", { class: "btn ghost", onclick: () => api.openFolder("app").catch((e) => toast("err", errText(e))) }, "Ouvrir le dossier des données"),
      h("button", { class: "btn primary", onclick: () => void save() }, icon("check", 16), "Enregistrer"),
    ),
  );
}

/** Version installée, vérification manuelle et choix de la vérification au démarrage. */
function updatePanel(): HTMLElement {
  const ver = h("span", { class: "muted" }, "");
  void getVersion().then((v) => (ver.textContent = `Version installée : ${v}`));
  const auto = h("input", { type: "checkbox", checked: autoCheck(), onchange: () => setAutoCheck(auto.checked) }) as HTMLInputElement;
  const btn = h("button", { class: "btn", onclick: async () => { btn.disabled = true; await manualCheck(); btn.disabled = false; } }, icon("download", 16), "Rechercher une mise à jour");
  return h(
    "section",
    { class: "panel" },
    h("h3", {}, "Mises à jour"),
    h("p", { class: "muted" }, "Les mises à jour viennent des Releases GitHub du projet. Rien n'est installé sans ton accord."),
    ver,
    h("label", { class: "row" }, auto, "Vérifier au démarrage"),
    h("div", { class: "row" }, btn),
  );
}

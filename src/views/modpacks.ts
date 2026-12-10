import { open, save } from "@tauri-apps/plugin-dialog";
import { api, type LoaderId, type Modpack } from "../api";
import { COMMON_MC, loaderBadge, loaderCards, loaderHelpBox, loaderName, recommend, showInstallLoaderHelp } from "../loaders";
import { pathField } from "./settings";
import { navigate, refresh, saveCtx, state } from "../state";
import { add, badge, confirmDialog, emptyState, errText, h, icon, modal, promptDialog, toast } from "../ui";

export function modpacksView(root: HTMLElement) {
  const host = h("div");

  const rerender = async () => {
    await refresh();
    draw();
  };

  function draw() {
    const { active, packs, settings } = state;
    host.replaceChildren();
    add(
      host,
      settings.mode !== "modpack" &&
        h(
          "div",
          { class: "warn" },
          "Tu es en mode manuel : les mods vont directement dans le dossier mods. Passe en mode modpack pour installer des mods dans un modpack. ",
          h(
            "button",
            {
              class: "btn small",
              onclick: async () => {
                await api.saveSettings({ ...settings, mode: "modpack" });
                void rerender();
              },
            },
            "Passer en mode modpack",
          ),
        ),
      active &&
        h(
          "div",
          { class: "panel accent" },
          h("strong", {}, `Modpack actif : ${active.modpack}`),
          h("p", { class: "muted" }, "Ses mods sont actuellement copiés dans le dossier du jeu. Tes mods d'origine sont sauvegardés."),
          h(
            "button",
            {
              class: "btn",
              onclick: async () => {
                if (!(await confirmDialog("Restaurer mes mods d'origine", "Les mods du modpack seront retirés du dossier du jeu et tes mods d'avant seront remis en place.", "Restaurer"))) return;
                try {
                  await api.restoreOriginalMods();
                  toast("ok", "Mods d'origine restaurés.");
                  void rerender();
                } catch (e) {
                  toast("err", errText(e));
                }
              },
            },
            "Restaurer mes mods d'origine",
          ),
        ),
      packs.length
        ? h("div", { class: "packs" }, ...packs.map(card))
        : emptyState("packs", "Aucun modpack pour le moment", "Un modpack, c'est une liste de mods prête à jouer. Crée le tien avec « Nouveau modpack » ou importe-en un."),
    );
  }

  function card(p: Modpack): HTMLElement {
    const isActive = state.active?.modpack === p.name;
    const use = (view: "search" | "mods") => {
      state.ctx.pack = p.name;
      saveCtx();
      navigate(view);
    };
    const run = (fn: () => Promise<unknown>) => async () => {
      try {
        await fn();
        await rerender();
      } catch (e) {
        toast("err", errText(e));
      }
    };
    return h(
      "article",
      { class: `pack${isActive ? " active" : ""}` },
      h("div", { class: "pack-head" }, h("strong", { class: "pack-name" }, p.name), isActive && badge("actif", "match")),
      h(
        "div",
        { class: "row" },
        badge(`Minecraft ${p.mc_version}`),
        loaderBadge(p.loader),
        p.loader_version && badge(`${loaderName(p.loader)} ${p.loader_version}`),
        badge(`${p.mods.length} mod${p.mods.length > 1 ? "s" : ""}`),
      ),
      h("button", { class: "btn primary big", onclick: () => void playDialog(p) }, icon("play"), "Jouer avec ce modpack"),
      h(
        "div",
        { class: "row" },
        h("button", { class: "btn small", onclick: () => use("search") }, icon("plus", 15), "Ajouter des mods"),
        h("button", { class: "btn small", onclick: () => use("mods") }, icon("mods", 15), "Voir les mods"),
      ),
      h(
        "div",
        { class: "row pack-tools" },
        h("button", { class: "btn ghost small", onclick: async () => { const n = await promptDialog("Renommer", "Nouveau nom", p.name); if (n) await run(() => api.renameModpack(p.name, n))(); } }, "Renommer"),
        h("button", { class: "btn ghost small", onclick: async () => { const n = await promptDialog("Dupliquer", "Nom de la copie", `${p.name} (copie)`); if (n) await run(() => api.duplicateModpack(p.name, n))(); } }, "Dupliquer"),
        h("button", { class: "btn ghost small", onclick: () => exportDialog(p) }, "Exporter"),
        h("button", { class: "btn danger small", onclick: async () => { if (await confirmDialog("Supprimer le modpack", `Supprimer « ${p.name} » et tous ses mods ? Cette action est définitive.`, "Supprimer", true)) await run(() => api.deleteModpack(p.name))(); } }, "Supprimer"),
      ),
    );
  }

  function createDialog() {
    const m = modal("Nouveau modpack", true);
    let n = state.packs.length + 1;
    while (state.packs.some((p) => p.name === `Modpack ${n}`)) n++;
    let loader: LoaderId | null = null;
    const name = h("input", { type: "text", value: `Modpack ${n}` });
    const mc = h("input", { type: "text", list: "mc-new", placeholder: "ex. 1.20.1" });
    const lv = h("input", { type: "text", list: "lv-new", placeholder: "optionnel, ex. 47.2.0" });
    const holder = h("div");
    const drawCards = () => holder.replaceChildren(loaderCards(loader, () => mc.value.trim(), (l) => (loader = l)));
    drawCards();
    m.body.append(
      h("datalist", { id: "mc-new" }, ...[...new Set([...state.installed.map((v) => v.mc_version), ...COMMON_MC])].map((v) => h("option", { value: v }))),
      h("datalist", { id: "lv-new" }, ...state.installed.filter((v) => v.loader_version).map((v) => h("option", { value: v.loader_version! }))),
      h("label", {}, "Nom du modpack", name),
      h("label", {}, "Version de Minecraft (obligatoire)", mc),
      h("h3", {}, "Quel mod loader veux-tu utiliser ?"),
      holder,
      h("div", { class: "row" }, h("button", { class: "btn magic", type: "button", onclick: () => { const r = recommend(mc.value.trim()); loader = r.loader; drawCards(); toast("info", r.why, 8000); } }, icon("sparkles"), "Je ne sais pas, choisis pour moi")),
      loaderHelpBox(),
      h("label", {}, "Version du loader", lv),
      h(
        "div",
        { class: "row end" },
        h("button", { class: "btn ghost", onclick: m.close }, "Annuler"),
        h(
          "button",
          {
            class: "btn primary",
            onclick: async () => {
              if (!loader) return toast("err", "Choisis un loader.");
              try {
                const p = await api.createModpack(name.value, mc.value, loader, lv.value.trim() || null);
                state.ctx.pack = p.name;
                saveCtx();
                m.close();
                toast("ok", `Modpack « ${p.name} » créé.`);
                void rerender();
              } catch (e) {
                toast("err", errText(e));
              }
            },
          },
          "Créer",
        ),
      ),
    );
  }

  async function playDialog(p: Modpack) {
    let t;
    try {
      t = await api.getPlayTarget(p.name);
    } catch (e) {
      return toast("err", errText(e));
    }
    const m = modal(`Jouer avec « ${p.name} »`, true);
    const field = pathField("Dossier mods visé (modifiable)", t.dir, { directory: true });
    const dir = field.input;
    const wanted = t.version_hint ?? `${loaderName(p.loader)} ${p.mc_version}`;
    add(m.body,
      h(
        "p",
        {},
        t.method === "A"
          ? "Les Sous-dossiers de Legacy Launcher sont activés : les mods seront copiés dans le dossier séparé de cette version, sans toucher aux autres."
          : "Les Sous-dossiers sont désactivés : tes mods actuels seront mis à l'abri dans une sauvegarde, puis remplacés par ceux du modpack. Tu pourras revenir en arrière en un clic.",
      ),
      field.el,
      !t.loader_installed &&
        h("div", { class: "warn" }, `${loaderName(p.loader)} ${p.mc_version} n'est pas installé dans Legacy Launcher. `, h("button", { class: "btn small", onclick: () => showInstallLoaderHelp(p.loader, p.mc_version, state.settings.minecraft_dir) }, "Comment l'installer ?")),
      h("p", { class: "muted" }, "Minecraft doit être fermé. Les fichiers déjà présents ne sont jamais supprimés : ils sont déplacés dans une sauvegarde."),
      h(
        "div",
        { class: "row end" },
        h("button", { class: "btn ghost", onclick: m.close }, "Annuler"),
        h(
          "button",
          {
            class: "btn primary",
            onclick: async () => {
              let done;
              try {
                done = await api.playModpack(p.name, dir.value.trim());
              } catch (e) {
                return toast("err", errText(e), 9000);
              }
              m.body.replaceChildren(
                h("h3", {}, "C'est prêt !"),
                h("p", {}, `${done.files.length} mod(s) copiés dans :`),
                h("p", { class: "muted" }, done.target_dir),
                h("p", {}, "Dans Legacy Launcher, choisis cette version puis lance le jeu :"),
                h("p", {}, h("strong", {}, wanted)),
                h(
                  "div",
                  { class: "row end" },
                  state.settings.launcher_path && h("button", { class: "btn", onclick: () => api.launchLauncher().catch((e) => toast("err", errText(e))) }, "Ouvrir Legacy Launcher"),
                  h("button", { class: "btn primary", onclick: () => (m.close(), void rerender()) }, "Fermer"),
                ),
              );
            },
          },
          "Copier les mods",
        ),
      ),
    );
  }

  function exportDialog(p: Modpack) {
    const m = modal(`Exporter « ${p.name} »`);
    const go = (format: "zip" | "json") => async () => {
      const path = await save({ defaultPath: `${p.name}.${format}`, filters: [{ name: format.toUpperCase(), extensions: [format] }] });
      if (!path) return;
      try {
        await api.exportModpack(p.name, path, format);
        m.close();
        toast("ok", "Modpack exporté.");
      } catch (e) {
        toast("err", errText(e));
      }
    };
    m.body.append(
      h("p", {}, ".zip contient les mods (à partager tel quel). .json ne contient que la liste : les mods sont retéléchargés à l'import."),
      h("div", { class: "row end" }, h("button", { class: "btn", onclick: go("json") }, "Liste (.json)"), h("button", { class: "btn primary", onclick: go("zip") }, "Avec les mods (.zip)")),
    );
  }

  async function importPack() {
    const path = await open({ multiple: false, filters: [{ name: "Modpack", extensions: ["zip", "json", "mrpack"] }] });
    if (typeof path !== "string") return;
    toast("info", "Import en cours…");
    try {
      const r = await api.importModpack(path);
      toast("ok", `Modpack « ${r.modpack.name} » importé (${r.modpack.mods.length} mod(s)).`);
      if (r.warnings.length) {
        const m = modal("Import terminé avec des avertissements");
        m.body.append(h("ul", {}, ...r.warnings.map((w) => h("li", {}, w))), h("div", { class: "row end" }, h("button", { class: "btn primary", onclick: m.close }, "OK")));
      }
      void rerender();
    } catch (e) {
      toast("err", errText(e), 9000);
    }
  }

  draw();
  void rerender();
  add(root, 
    h("div", { class: "row between" }, h("h1", {}, "Modpacks"), h("div", { class: "row" }, h("button", { class: "btn", onclick: () => void importPack() }, icon("download", 16), "Importer"), h("button", { class: "btn primary", onclick: createDialog }, icon("plus", 16), "Nouveau modpack"))),
    host,
  );
}

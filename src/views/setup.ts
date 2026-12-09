// Assistant de premier lancement.
import { api, type Settings } from "../api";
import { loaderName } from "../loaders";
import { refresh, state } from "../state";
import { badge, errText, h, icon, toast } from "../ui";
import { pathField, subfoldersSelect } from "./settings";

export async function runSetup(root: HTMLElement, onDone: () => void) {
  await refresh();
  const draft: Settings = { ...state.settings };
  draft.minecraft_dir ||= (await api.detectMinecraftDir()) ?? "";
  let step = 0;

  const draw = () => {
    root.replaceChildren(h("div", { class: "setup" }, h("section", { class: "panel" }, h("p", { class: "muted" }, `Étape ${step + 1} sur 3`), steps[step]())));
  };
  const next = () => ((step += 1), draw());

  const steps: (() => HTMLElement)[] = [
    () => {
      const mc = pathField("Dossier .minecraft de Legacy Launcher", draft.minecraft_dir);
      const sub = subfoldersSelect(draft.subfolders);
      const found = h("div");
      const scan = async () => {
        try {
          await api.saveSettings({ ...draft, minecraft_dir: mc.input.value.trim() });
          const vs = await api.listInstalledVersions();
          found.replaceChildren(
            vs.length
              ? h("div", {}, h("p", {}, `${vs.length} version(s) trouvée(s) :`), h("div", { class: "row" }, ...vs.map((v) => badge(`${v.id}${v.loader ? ` (${loaderName(v.loader)})` : ""}`))))
              : h("p", { class: "warn" }, "Aucune version trouvée dans ce dossier. Vérifie le chemin (dans Legacy Launcher, l'icône dossier du menu principal ouvre le bon)."),
          );
        } catch (e) {
          toast("err", errText(e));
        }
      };
      return h(
        "div",
        {},
        h("h1", {}, "Bienvenue dans Legacy Mod Manager"),
        h("p", {}, "Cette appli télécharge les mods pour toi et les range au bon endroit pour Legacy Launcher. Commençons par retrouver ton dossier de jeu."),
        mc.el,
        h("div", { class: "row" }, h("button", { class: "btn", onclick: () => void scan() }, "Vérifier ce dossier")),
        found,
        h("label", {}, "Option « Sous-dossiers » dans Legacy Launcher", sub),
        h("div", { class: "row end" }, h("button", { class: "btn primary", onclick: () => { draft.minecraft_dir = mc.input.value.trim(); draft.subfolders = sub.value as Settings["subfolders"]; next(); } }, "Continuer")),
      );
    },
    () =>
      h(
        "div",
        {},
        h("h1", {}, "Comment veux-tu ranger tes mods ?"),
        h(
          "div",
          { class: "loader-cards" },
          h("button", { class: "loader-card", onclick: () => ((draft.mode = "manual"), next()) }, h("span", { class: "lc-ico" }, icon("mods", 22)), h("strong", {}, "Manuel"), h("span", { class: "lc-text" }, "Les mods vont directement dans le dossier mods de Legacy Launcher. Simple et rapide.")),
          h("button", { class: "loader-card", onclick: () => ((draft.mode = "modpack"), next()) }, h("span", { class: "lc-ico" }, icon("packs", 22)), h("strong", {}, "Modpack"), h("span", { class: "lc-text" }, "Tu crées des modpacks (ex. « Modpack 1 », « Modpack 2 ») et tu changes de jeu modé en un clic.")),
        ),
        h("p", { class: "muted" }, "Tu pourras changer ce choix dans les Réglages."),
      ),
    () => {
      const key = h("input", { type: "password", autocomplete: "off", placeholder: "Clé API CurseForge (optionnelle)" });
      return h(
        "div",
        {},
        h("h1", {}, "CurseForge (optionnel)"),
        h("p", {}, "Modrinth marche tout de suite, sans rien faire. Pour chercher aussi sur CurseForge, il faut une clé API gratuite."),
        key,
        h("div", { class: "row" }, h("button", { class: "btn", onclick: () => api.openExternal("https://console.curseforge.com/").catch((e) => toast("err", errText(e))) }, "Obtenir une clé")),
        h(
          "div",
          { class: "row end" },
          h(
            "button",
            {
              class: "btn primary",
              onclick: async () => {
                try {
                  await api.saveSettings({ ...draft, curseforge_key: key.value.trim(), setup_done: true });
                  await refresh();
                  onDone();
                } catch (e) {
                  toast("err", errText(e));
                }
              },
            },
            "Terminer",
          ),
        ),
      );
    },
  ];
  draw();
}

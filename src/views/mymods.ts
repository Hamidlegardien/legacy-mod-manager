import { api, type LocalMod } from "../api";
import { loaderBadge } from "../loaders";
import { currentTarget, filters, state } from "../state";
import { add, badge, confirmDialog, emptyState, errText, fmtSize, h, icon, skeletons, toast } from "../ui";
import { targetPanel } from "./target";

export function myModsView(root: HTMLElement) {
  const panelHost = h("div");
  const list = h("div", { class: "table" });

  async function load() {
    const f = filters();
    if (state.settings.mode === "modpack" && !f.pack) return list.replaceChildren();
    list.replaceChildren(...skeletons(3));
    const target = currentTarget();
    let mods: LocalMod[];
    try {
      mods = await api.listMods(target);
    } catch (e) {
      return list.replaceChildren(h("p", { class: "warn" }, errText(e)));
    }
    if (!mods.length) return list.replaceChildren(emptyState("mods", "Aucun mod ici pour le moment", "Utilise l'onglet « Rechercher » pour en installer."));
    list.replaceChildren(
      ...mods.map((m) =>
        h(
          "div",
          { class: `mod-row${m.enabled ? "" : " off"}` },
          h("input", {
            type: "checkbox",
            checked: m.enabled,
            "aria-label": `Activer ${m.file_name}`,
            onchange: (e: Event) =>
              api
                .toggleMod(target, m.file_name, (e.target as HTMLInputElement).checked)
                .then(load)
                .catch((err) => toast("err", errText(err))),
          }),
          h(
            "div",
            { class: "grow" },
            h("strong", {}, m.info?.name ?? m.managed?.name ?? m.file_name),
            h("div", { class: "muted" }, `${m.file_name} · ${fmtSize(m.size)}${m.info?.version ? ` · v${m.info.version}` : ""}`),
          ),
          ...(m.info?.loaders ?? []).map((l) => loaderBadge(l)),
          m.managed ? badge("installé par l'appli", "match") : badge("ajouté à la main"),
          h(
            "button",
            {
              class: "btn danger small",
              onclick: async () => {
                const text = m.managed ? `Supprimer ${m.file_name} ?` : `${m.file_name} n'a pas été installé par cette application. Le supprimer quand même ?`;
                if (!(await confirmDialog("Supprimer ce mod", text, "Supprimer", true))) return;
                try {
                  await api.deleteMod(target, m.file_name);
                  void load();
                } catch (err) {
                  toast("err", errText(err));
                }
              },
            },
            icon("trash", 15),
            "Supprimer",
          ),
        ),
      ),
    );
  }

  const redraw = () => {
    panelHost.replaceChildren(targetPanelCompact());
    void load();
  };

  // En mode manuel on n'a besoin que du dossier ; en mode modpack, du choix du modpack.
  function targetPanelCompact(): HTMLElement {
    const { pack } = filters();
    if (state.settings.mode === "modpack") return targetPanel(redraw);
    const dir = state.settings.mods_dir_override || `${state.settings.minecraft_dir}\\mods`;
    return h(
      "section",
      { class: "panel" },
      h("div", { class: "row between" }, h("span", {}, "Dossier mods de Legacy Launcher : ", h("code", {}, dir)), h("button", { class: "btn", onclick: () => api.openFolder("mods").catch((e) => toast("err", errText(e))) }, "Ouvrir le dossier")),
      pack && null,
    );
  }

  redraw();
  const { pack } = filters();
  add(root, 
    h("h1", {}, "Mes mods"),
    panelHost,
    pack && h("div", { class: "row end" }, h("button", { class: "btn", onclick: () => api.openFolder("modpack", pack.name).catch((e) => toast("err", errText(e))) }, "Ouvrir le dossier du modpack")),
    list,
  );
}

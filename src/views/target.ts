// Panneau « Que veux-tu installer, et pour quoi ? » partagé par plusieurs vues.
import { badge, h, icon, toast } from "../ui";
import { COMMON_MC, hasInstalled, loaderBadge, loaderCards, loaderHelpBox, loaderName, recommend, showInstallLoaderHelp } from "../loaders";
import { filters, navigate, saveCtx, state } from "../state";

export function targetPanel(onChange: () => void, hits: () => { loaders: string[] }[] = () => []): HTMLElement {
  const box = h("section", { class: "panel" });
  const f = filters();

  if (state.settings.mode === "modpack") {
    if (!state.packs.length) {
      box.append(
        h("p", {}, "Tu es en mode modpack : crée d'abord un modpack pour y ajouter des mods."),
        h("button", { class: "btn primary", onclick: () => navigate("packs") }, "Créer un modpack"),
      );
      return box;
    }
    const sel = h(
      "select",
      {
        "aria-label": "Modpack",
        onchange: () => {
          state.ctx.pack = sel.value;
          saveCtx();
          onChange();
        },
      },
      ...state.packs.map((p) => h("option", { value: p.name, selected: p.name === state.ctx.pack }, p.name)),
    );
    box.append(
      h(
        "div",
        { class: "row" },
        h("label", {}, "Modpack : ", sel),
        f.pack && [badge(`Minecraft ${f.mc}`, "pill"), f.loader && loaderBadge(f.loader, true), h("span", { class: "muted" }, "fixés par le modpack")],
      ),
    );
  } else {
    const mcInput = h("input", {
      type: "text",
      list: "mc-versions",
      value: state.ctx.mc,
      placeholder: "ex. 1.20.1",
      "aria-label": "Version de Minecraft",
      onchange: () => {
        state.ctx.mc = mcInput.value.trim();
        saveCtx();
        onChange();
      },
    });
    const versions = [...new Set([...state.installed.map((v) => v.mc_version), ...COMMON_MC])];
    box.append(
      h("datalist", { id: "mc-versions" }, ...versions.map((v) => h("option", { value: v }))),
      h("h3", {}, "Quel mod loader veux-tu utiliser ?"),
      h("div", { class: "row" }, h("label", {}, "Version de Minecraft : ", mcInput)),
      loaderCards(state.ctx.loader, () => state.ctx.mc, (l) => {
        state.ctx.loader = l;
        saveCtx();
        onChange();
      }),
      h(
        "div",
        { class: "row" },
        h(
          "button",
          {
            class: "btn magic",
            type: "button",
            onclick: () => {
              const r = recommend(state.ctx.mc, hits());
              state.ctx.loader = r.loader;
              saveCtx();
              toast("info", r.why, 8000);
              onChange();
            },
          },
          icon("sparkles"),
          "Je ne sais pas, choisis pour moi",
        ),
      ),
      loaderHelpBox(),
    );
  }

  const loader = f.loader;
  if (loader && f.mc && state.installed.length && !hasInstalled(state.installed, loader, f.mc)) {
    box.append(
      h(
        "div",
        { class: "warn" },
        `${loaderName(loader)} pour Minecraft ${f.mc} ne semble pas installé dans Legacy Launcher. `,
        h("button", { class: "btn small", onclick: () => showInstallLoaderHelp(loader, f.mc, state.settings.minecraft_dir) }, "Comment l'installer ?"),
      ),
    );
  }
  return box;
}

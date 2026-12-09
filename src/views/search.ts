import { api, type ModHit, type SourceId } from "../api";
import { loaderBadge, loaderName } from "../loaders";
import { filters, navigate, state } from "../state";
import { add, emptyState, errText, fmtNum, h, icon, skeletons, toast } from "../ui";
import { openModDialog, sourceBadge } from "./moddialog";
import { targetPanel } from "./target";

const PAGE = 20;

function hitCard(hit: ModHit): HTMLElement {
  const { loader } = filters();
  const compatible = !loader || hit.loaders.length === 0 || hit.loaders.includes(loader);
  const open = () => compatible && openModDialog(hit);
  return h(
    "article",
    {
      class: `hit${compatible ? "" : " disabled"}`,
      tabindex: compatible ? "0" : "-1",
      role: "button",
      "aria-disabled": compatible ? "false" : "true",
      onclick: open,
      onkeydown: (e: KeyboardEvent) => e.key === "Enter" && open(),
    },
    hit.icon_url ? h("img", { src: hit.icon_url, alt: "", loading: "lazy" }) : h("div", { class: "icon-ph" }),
    h(
      "div",
      { class: "hit-main" },
      h("div", { class: "row" }, h("strong", {}, hit.name), sourceBadge(hit.source), h("span", { class: "muted" }, hit.author ? `par ${hit.author}` : "")),
      h("p", {}, hit.description),
      h(
        "div",
        { class: "row" },
        ...hit.loaders.map((l) => loaderBadge(l, l === loader)),
        h("span", { class: "muted" }, `${fmtNum(hit.downloads)} téléchargements`),
      ),
      !compatible && loader && h("p", { class: "why" }, `Ce mod n'existe pas pour ${loaderName(loader)} (disponible : ${hit.loaders.map(loaderName).join(", ")}).`),
    ),
  );
}

export function searchView(root: HTMLElement) {
  let hits: ModHit[] = [];
  let offset = 0;
  const panelHost = h("div");
  const results = h("div", { class: "results" });
  const moreHost = h("div", { class: "row center" });
  const cfEnabled = !!state.settings.curseforge_key.trim();

  const queryInput = h("input", {
    type: "search",
    placeholder: "Rechercher un mod (ex. Sodium, JEI, Create…)",
    "aria-label": "Recherche",
    onkeydown: (e: KeyboardEvent) => e.key === "Enter" && void run(false),
  });
  const sourceSel = h(
    "select",
    { "aria-label": "Source" },
    h("option", { value: "all" }, "Toutes les sources"),
    h("option", { value: "modrinth" }, "Modrinth"),
    h("option", { value: "curseforge" }, "CurseForge"),
  );

  const draw = () => {
    const { loader } = filters();
    const sorted = [...hits].sort((a, b) => Number(!(!loader || !a.loaders.length || a.loaders.includes(loader))) - Number(!(!loader || !b.loaders.length || b.loaders.includes(loader))));
    results.replaceChildren(...sorted.map(hitCard));
    if (!hits.length) results.replaceChildren(emptyState("search", "Cherche ton premier mod", "Tape un nom (Sodium, JEI, Create…) puis appuie sur Entrée."));
  };

  const redrawPanel = () => {
    panelHost.replaceChildren(
      targetPanel(
        () => {
          redrawPanel();
          if (hits.length) void run(false);
          else draw();
        },
        () => hits,
      ),
    );
  };

  async function run(append: boolean) {
    const f = filters();
    if (state.settings.mode === "modpack" && !f.pack) return toast("err", "Choisis ou crée d'abord un modpack.");
    const choice = sourceSel.value;
    if (choice === "curseforge" && !cfEnabled) {
      return toast("info", "CurseForge est désactivé : ajoute ta clé API dans Réglages (le README explique comment l'obtenir).", 8000);
    }
    const sources: SourceId[] = choice === "all" ? (cfEnabled ? ["modrinth", "curseforge"] : ["modrinth"]) : [choice as SourceId];
    offset = append ? offset + PAGE : 0;
    moreHost.replaceChildren(h("span", { class: "muted" }, "Recherche…"));
    if (!append) results.replaceChildren(...skeletons(5));
    const settled = await Promise.allSettled(
      sources.map((s) => api.searchMods(s, { query: queryInput.value.trim(), mc_version: f.mc || null, loader: null, offset })),
    );
    const lists: ModHit[][] = [];
    for (const r of settled) {
      if (r.status === "fulfilled") lists.push(r.value);
      else toast("err", errText(r.reason));
    }
    const merged: ModHit[] = [];
    for (let i = 0; lists.some((l) => i < l.length); i++) for (const l of lists) if (l[i]) merged.push(l[i]);
    hits = append ? [...hits, ...merged] : merged;
    draw();
    if (!hits.length) results.replaceChildren(emptyState("inbox", "Aucun résultat", "Essaie un autre nom, ou change la source."));
    moreHost.replaceChildren(
      merged.length ? h("button", { class: "btn", onclick: () => void run(true) }, "Charger plus") : h("span", { class: "muted" }, hits.length ? "Fin des résultats." : ""),
    );
  }

  redrawPanel();
  draw();
  add(root, 
    h("h1", {}, "Rechercher des mods"),
    panelHost,
    h("div", { class: "searchbar" }, icon("search", 20), queryInput, sourceSel, h("button", { class: "btn primary", onclick: () => void run(false) }, "Rechercher")),
    !cfEnabled &&
      h(
        "p",
        { class: "muted" },
        "CurseForge est désactivé (clé API absente). ",
        h("a", { href: "#", onclick: (e: Event) => (e.preventDefault(), navigate("settings")) }, "Ajouter une clé"),
      ),
    results,
    moreHost,
  );
}

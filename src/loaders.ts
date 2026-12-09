// Informations pédagogiques sur les mod loaders + composants de choix.
import type { InstalledVersion, LoaderId } from "./api";
import { api } from "./api";
import { badge, h, icon, modal, toast, errText } from "./ui";

export interface LoaderInfo {
  id: LoaderId;
  name: string;
  blurb: string;
  installerUrl: string;
}

export const LOADERS: LoaderInfo[] = [
  { id: "forge", name: "Forge", blurb: "Le plus ancien, énormément de gros mods (surtout jusqu'à la 1.20.1).", installerUrl: "https://files.minecraftforge.net/" },
  { id: "neoforge", name: "NeoForge", blurb: "Le successeur de Forge, utilisé par la plupart des gros mods récents (1.20.2+).", installerUrl: "https://neoforged.net/" },
  { id: "fabric", name: "Fabric", blurb: "Léger et rapide, idéal pour les mods d'optimisation et les petites améliorations.", installerUrl: "https://fabricmc.net/use/installer/" },
  { id: "quilt", name: "Quilt", blurb: "Compatible avec la plupart des mods Fabric.", installerUrl: "https://quiltmc.org/en/install/" },
];

export const loaderName = (id: string) => LOADERS.find((l) => l.id === id)?.name ?? id;

/** Pastille de loader à sa couleur (Forge orange, Fabric sable…). `match` = c'est le loader choisi. */
export const loaderBadge = (id: string, match = false) => badge(loaderName(id), `ld ld-${id}${match ? " match" : ""}`);

export const COMMON_MC = ["1.21.4", "1.21.1", "1.20.6", "1.20.4", "1.20.2", "1.20.1", "1.19.4", "1.19.2", "1.18.2", "1.17.1", "1.16.5", "1.14.4", "1.12.2", "1.8.9"];

/** « 1.20.1 » -> [1, 20, 1] */
export const mcNum = (v: string) => v.split(".").map((n) => parseInt(n, 10) || 0);

export function mcAtLeast(v: string, min: string): boolean {
  const [a, b] = [mcNum(v), mcNum(min)];
  for (let i = 0; i < 3; i++) if ((a[i] ?? 0) !== (b[i] ?? 0)) return (a[i] ?? 0) > (b[i] ?? 0);
  return true;
}

/** Ce loader existe-t-il pour cette version de Minecraft ? */
export function loaderExistsFor(l: LoaderId, mc: string): boolean {
  if (!mc) return true;
  if (l === "forge") return true;
  if (l === "neoforge") return mcAtLeast(mc, "1.20.1");
  return mcAtLeast(mc, "1.14");
}

/** Option « Je ne sais pas, choisis pour moi ». */
export function recommend(mc: string, hits: { loaders: string[] }[] = []): { loader: LoaderId; why: string } {
  const candidates = LOADERS.filter((l) => loaderExistsFor(l.id, mc)).map((l) => l.id);
  const fav: LoaderId = mc && mcAtLeast(mc, "1.20.2") ? "neoforge" : "forge";
  const counts = new Map<LoaderId, number>();
  for (const hit of hits) for (const l of candidates) if (hit.loaders.includes(l)) counts.set(l, (counts.get(l) ?? 0) + 1);
  const best = [...counts.entries()].sort((a, b) => b[1] - a[1])[0];
  if (best && best[1] > 0) {
    return { loader: best[0], why: `${loaderName(best[0])} est supporté par le plus de mods dans ta recherche (${best[1]}).` };
  }
  const loader = candidates.includes(fav) ? fav : (candidates[0] ?? "fabric");
  return { loader, why: `${loaderName(loader)} est le choix le plus courant pour Minecraft ${mc || "cette version"}.` };
}

export function loaderCards(selected: LoaderId | null, mc: () => string, onPick: (l: LoaderId) => void): HTMLElement {
  const wrap = h("div", { class: "loader-cards" });
  const render = (sel: LoaderId | null) => {
    wrap.replaceChildren(
      ...LOADERS.map((l) => {
        const ok = loaderExistsFor(l.id, mc());
        return h(
          "button",
          {
            class: `loader-card${sel === l.id ? " selected" : ""}${ok ? "" : " unlikely"}`,
            type: "button",
            "aria-pressed": sel === l.id ? "true" : "false",
            style: `--c: var(--${l.id})`,
            onclick: () => {
              onPick(l.id);
              render(l.id);
            },
          },
          h("span", { class: "lc-ico" }, icon(l.id, 22)),
          h("strong", {}, l.name),
          h("span", { class: "lc-text" }, l.blurb),
          !ok && h("em", {}, `Pas de ${l.name} pour la ${mc()}.`),
        );
      }),
    );
  };
  render(selected);
  return wrap;
}

export function loaderHelpBox(): HTMLElement {
  return h(
    "details",
    { class: "help-box" },
    h("summary", {}, "C'est quoi un loader ?"),
    h(
      "p",
      {},
      "Un loader est un petit programme à installer dans Minecraft pour qu'il sache charger des mods. Un mod ne marche qu'avec le loader pour lequel il a été fait : un mod Fabric ne marche pas avec Forge, et inversement. Choisis un seul loader par installation du jeu.",
    ),
  );
}

/** Explique comment installer un loader absent de Legacy Launcher. */
export function showInstallLoaderHelp(loader: LoaderId, mc: string, gameDir: string) {
  const info = LOADERS.find((l) => l.id === loader);
  if (!info) return;
  const m = modal(`Installer ${info.name} pour Minecraft ${mc}`);
  m.body.append(
    h("p", {}, `${info.name} n'est pas encore installé pour la ${mc} dans Legacy Launcher. Voici comment faire :`),
    h(
      "ol",
      {},
      h("li", {}, "Ouvre le site officiel (bouton ci-dessous) et télécharge l'installeur."),
      h("li", {}, `Lance-le et choisis Minecraft ${mc} (et la dernière version de ${info.name}).`),
      h("li", {}, `Indique le même dossier de jeu que Legacy Launcher : ${gameDir || "(voir Réglages)"}.`),
      h("li", {}, "Relance Legacy Launcher : la nouvelle version apparaît dans la liste des versions."),
    ),
    h(
      "div",
      { class: "row end" },
      h(
        "button",
        {
          class: "btn primary",
          onclick: () => api.openExternal(info.installerUrl).catch((e) => toast("err", errText(e))),
        },
        `Ouvrir le site de ${info.name}`,
      ),
    ),
  );
}

export function hasInstalled(installed: InstalledVersion[], loader: LoaderId, mc: string): boolean {
  return installed.some((v) => v.loader === loader && v.mc_version === mc);
}

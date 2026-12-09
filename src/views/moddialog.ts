// Fenêtre d'un mod : choix de la version de Minecraft, du loader, de la version du mod, puis installation
// (avec dépendances et progression).
import { api, type LoaderId, type ModHit, type ModVersion, type ResolvedDep } from "../api";
import { COMMON_MC, LOADERS, loaderBadge, loaderName } from "../loaders";
import { currentTarget, filters, navigate, onProgress, state } from "../state";
import { badge, errText, fmtSize, h, icon, modal, skeletons, toast, type Child, type ModalHandle } from "../ui";

const CHANNEL: Record<string, string> = { release: "stable", beta: "bêta", alpha: "alpha" };
const openPage = (url: string) => api.openExternal(url).catch((e) => toast("err", errText(e)));

export function sourceBadge(s: string) {
  return badge(s === "modrinth" ? "Modrinth" : "CurseForge", `src-${s}`);
}

/** CurseForge : l'auteur interdit les outils tiers. On n'essaie pas de contourner. */
function manualDialog(v: ModVersion, name: string) {
  const url = v.manual_url ?? "";
  const m = modal("Téléchargement manuel requis");
  m.body.append(
    h("p", {}, `L'auteur de « ${name} » interdit le téléchargement par des outils tiers. Il faut récupérer le fichier toi-même :`),
    h(
      "ol",
      {},
      h("li", {}, "Ouvre la page du mod (bouton ci-dessous) et télécharge le fichier."),
      h("li", {}, `Le fichier s'appelle ${v.file.filename}.`),
      h("li", {}, "Reviens ici, onglet « Ajouter manuellement », et glisse le fichier dans la zone prévue."),
    ),
    h(
      "div",
      { class: "row end" },
      h("button", { class: "btn", onclick: () => (m.close(), navigate("manual")) }, "Aller à « Ajouter manuellement »"),
      h("button", { class: "btn primary", onclick: () => openPage(url) }, "Ouvrir la page du mod"),
    ),
  );
  openPage(url);
}

function progressRow(label: string, id: string) {
  const fill = h("div", { class: "fill" });
  const status = h("span", { class: "muted" }, "En attente");
  const el = h("div", { class: "prog" }, h("div", { class: "row between" }, h("span", {}, label), status), h("div", { class: "bar" }, fill));
  return {
    el,
    start() {
      status.textContent = "Téléchargement…";
      return onProgress(id, (done, total) => {
        const p = total ? Math.min(100, (done * 100) / total) : 0;
        fill.style.width = `${p}%`;
        status.textContent = total ? `${Math.round(p)} %` : fmtSize(done);
      });
    },
    finish(ok: boolean, text: string) {
      status.textContent = text;
      el.classList.add(ok ? "ok" : "err");
      if (ok) fill.style.width = "100%";
    },
  };
}

function askDependencies(m: ModalHandle, deps: ResolvedDep[]): Promise<ResolvedDep[] | null> {
  return new Promise((resolve) => {
    const boxes: [HTMLInputElement, ResolvedDep][] = [];
    const rows = deps.map((d) => {
      const installable = !!d.version && !d.version.manual_url;
      const cb = h("input", { type: "checkbox", checked: installable, disabled: !installable });
      if (installable) boxes.push([cb, d]);
      const note = !d.version
        ? "aucune version compatible : à ajouter à la main"
        : d.version.manual_url
          ? "téléchargement manuel requis"
          : `${d.version.version_number}`;
      return h(
        "label",
        { class: "dep" },
        cb,
        h("span", {}, d.project.name),
        h("span", { class: "muted" }, note),
        d.version?.manual_url && h("button", { class: "btn small", type: "button", onclick: () => openPage(d.version!.manual_url!) }, "Ouvrir la page"),
      );
    });
    m.body.replaceChildren(
      h("p", {}, "Ce mod a besoin d'autres mods pour fonctionner :"),
      ...rows,
      h(
        "div",
        { class: "row end" },
        h("button", { class: "btn ghost", onclick: () => resolve(null) }, "Annuler"),
        h("button", { class: "btn primary", onclick: () => resolve(boxes.filter(([c]) => c.checked).map(([, d]) => d)) }, "Installer"),
      ),
    );
  });
}

async function installFlow(m: ModalHandle, hit: ModHit, version: ModVersion, mc: string, loader: LoaderId) {
  const target = currentTarget();
  m.body.replaceChildren(h("p", { class: "muted" }, "Recherche des dépendances…"));
  let deps: ResolvedDep[] = [];
  try {
    deps = await api.getRequiredDependencies(version, mc, loader);
    const installed = new Set((await api.listMods(target).catch(() => [])).map((x) => x.managed?.project_id));
    deps = deps.filter((d) => !installed.has(d.project.id));
  } catch (e) {
    toast("err", `Dépendances non vérifiées : ${errText(e)}`);
  }
  let chosen: ResolvedDep[] = [];
  if (deps.length) {
    const answer = await askDependencies(m, deps);
    if (!answer) return m.close();
    chosen = answer;
  }
  const items = [...chosen.map((d) => ({ v: d.version!, name: d.project.name })), { v: version, name: hit.name }];
  const rows = items.map((it) => progressRow(it.name, it.v.id));
  m.body.replaceChildren(h("h3", {}, "Installation"), ...rows.map((r) => r.el));
  let failed = false;
  for (const [i, it] of items.entries()) {
    const off = rows[i].start();
    try {
      await api.installMod(it.v, it.name, target);
      rows[i].finish(true, "Installé");
    } catch (e) {
      rows[i].finish(false, errText(e));
      failed = true;
    } finally {
      off();
    }
  }
  m.body.append(
    h("div", { class: "row end" }, h("button", { class: "btn primary", onclick: m.close }, "Fermer")),
  );
  toast(failed ? "err" : "ok", failed ? "Certains fichiers n'ont pas pu être installés." : `${hit.name} installé.`);
}

export function openModDialog(hit: ModHit) {
  const f = filters();
  if (state.settings.mode === "modpack" && !f.pack) return toast("err", "Choisis ou crée d'abord un modpack.");
  let mc = f.mc;
  let loader: LoaderId | null = f.loader;
  let versions: ModVersion[] = [];
  let chosen = 0;
  const m = modal(hit.name, true);

  const versionsBox = h("div");
  const actions = h("div", { class: "row end" });
  const renderActions = () => {
    const v = versions[chosen];
    actions.replaceChildren(
      h("button", { class: "btn ghost", onclick: () => openPage(hit.page_url) }, icon("external", 16), "Voir la page"),
      h(
        "button",
        {
          class: "btn primary",
          disabled: !v || !loader,
          onclick: () => (v!.manual_url ? manualDialog(v!, hit.name) : void installFlow(m, hit, v!, mc, loader!)),
        },
        icon(v?.manual_url ? "external" : "download", 16),
        v?.manual_url ? "Téléchargement manuel requis" : "Installer",
      ),
    );
  };

  const renderVersions = () => {
    if (!versions.length) return;
    const sel = h(
      "select",
      { "aria-label": "Version du mod", onchange: () => ((chosen = Number(sel.value)), renderVersions(), renderActions()) },
      ...versions.map((v, i) =>
        h("option", { value: String(i), selected: i === chosen }, `${v.version_number} — ${CHANNEL[v.channel] ?? v.channel} — MC ${v.mc_versions.slice(0, 3).join(", ")}`),
      ),
    );
    const v = versions[chosen];
    versionsBox.replaceChildren(
      sel,
      h(
        "p",
        { class: "muted" },
        `${v.file.filename} · ${fmtSize(v.file.size)} · ${v.date.slice(0, 10)} `,
        badge(CHANNEL[v.channel] ?? v.channel, `ch-${v.channel}`),
        v.manual_url && badge("téléchargement manuel", "warn-badge"),
      ),
    );
  };

  const load = async () => {
    versions = [];
    chosen = 0;
    renderActions();
    if (!mc || !loader) {
      versionsBox.replaceChildren(h("p", { class: "warn" }, "Choisis une version de Minecraft et un loader pour voir les versions compatibles."));
      return;
    }
    versionsBox.replaceChildren(...skeletons(1));
    try {
      versions = await api.getModVersions(hit.source, hit.id, mc, loader);
    } catch (e) {
      versionsBox.replaceChildren(h("p", { class: "warn" }, errText(e)));
      return;
    }
    if (!versions.length) versionsBox.replaceChildren(h("p", { class: "warn" }, `Aucune version de ce mod pour Minecraft ${mc} avec ${loaderName(loader)}.`));
    renderVersions();
    renderActions();
  };

  // Trois étapes numérotées : Minecraft → loader → version du mod. Avec un modpack, les deux premières sont fixées.
  const step = (n: number, title: string, ...body: Child[]) =>
    h("div", { class: "step" }, h("span", { class: "step-n" }, String(n)), h("div", { class: "step-body" }, h("strong", {}, title), ...body));
  const controls = f.pack
    ? [
        step(1, "Version de Minecraft", badge(`Minecraft ${mc}`), h("span", { class: "muted" }, `fixée par le modpack « ${f.pack.name} »`)),
        step(2, "Loader", loader ? loaderBadge(loader, true) : badge("—"), h("span", { class: "muted" }, "fixé par le modpack")),
      ]
    : [
        step(1, "Version de Minecraft", h("input", { type: "text", list: "mc-versions", value: mc, "aria-label": "Version de Minecraft", placeholder: "ex. 1.20.1", onchange: (e: Event) => ((mc = (e.target as HTMLInputElement).value.trim()), void load()) })),
        step(
          2,
          "Loader",
          h(
            "select",
            { "aria-label": "Loader", onchange: (e: Event) => ((loader = ((e.target as HTMLSelectElement).value || null) as LoaderId | null), void load()) },
            h("option", { value: "" }, "—"),
            ...LOADERS.map((l) => h("option", { value: l.id, selected: l.id === loader }, l.name)),
          ),
        ),
        h("datalist", { id: "mc-versions-dlg" }, ...COMMON_MC.map((v) => h("option", { value: v }))),
      ];

  m.body.append(
    h("div", { class: "row" }, sourceBadge(hit.source), h("span", { class: "muted" }, hit.author ? `par ${hit.author}` : "")),
    h("p", {}, hit.description),
    ...controls,
    step(3, "Version du mod", versionsBox),
    actions,
  );
  void load();
}

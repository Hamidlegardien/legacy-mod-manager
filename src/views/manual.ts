import { open } from "@tauri-apps/plugin-dialog";
import { api, type JarReport, type LoaderId, type Target } from "../api";
import { loaderBadge, loaderName } from "../loaders";
import { drop, filters, state } from "../state";
import { confirmDialog, errText, fmtSize, h, icon, toast } from "../ui";

const ARCHIVES = [".zip", ".json", ".mrpack"];
const ext = (p: string) => p.slice(p.lastIndexOf(".")).toLowerCase();

export function manualView(root: HTMLElement) {
  let reports: JarReport[] = [];
  // Destination : "mods" ou le nom d'un modpack (préfixe « pack:»).
  const f = filters();
  let dest = f.pack ? `pack:${f.pack.name}` : "mods";

  const list = h("div");
  const targetLoader = (): LoaderId | null => (dest.startsWith("pack:") ? (state.packs.find((p) => p.name === dest.slice(5))?.loader ?? null) : state.ctx.loader);
  const target = (): Target => (dest.startsWith("pack:") ? { kind: "modpack", modpack: dest.slice(5) } : { kind: "mods" });

  function warning(r: JarReport): string | null {
    if (r.error) return r.error;
    const want = targetLoader();
    if (!r.info || !want) return null;
    if (!r.info.loaders.length) return "Aucune information de loader dans ce fichier : vérifie qu'il s'agit bien d'un mod.";
    if (!r.info.loaders.includes(want)) return `Ce mod est fait pour ${r.info.loaders.map(loaderName).join(" / ")}, pas pour ${loaderName(want)}.`;
    return null;
  }

  function draw() {
    if (!reports.length) return list.replaceChildren();
    list.replaceChildren(
      ...reports.map((r) => {
        const w = warning(r);
        return h(
          "div",
          { class: "mod-row" },
          h(
            "div",
            { class: "grow" },
            h("strong", {}, r.info?.name ?? r.file_name),
            h("div", { class: "muted" }, `${r.file_name} · ${fmtSize(r.size)}${r.info?.version ? ` · v${r.info.version}` : ""}`),
            w && h("div", { class: "why" }, w),
          ),
          ...(r.info?.loaders ?? []).map((l) => loaderBadge(l)),
          h(
            "button",
            {
              class: "btn small",
              onclick: async () => {
                try {
                  const id = await api.identifyJar(r.path);
                  if (!id) return toast("info", "Ce fichier n'est pas connu de Modrinth.");
                  toast("ok", `Reconnu sur Modrinth (version ${id.version_number}).`);
                  await api.openExternal(`https://modrinth.com/project/${id.project_id}`);
                } catch (e) {
                  toast("err", errText(e));
                }
              },
            },
            "Identifier (Modrinth)",
          ),
          h("button", { class: "btn ghost icon-btn", "aria-label": "Retirer de la liste", title: "Retirer de la liste", onclick: () => ((reports = reports.filter((x) => x !== r)), draw()) }, icon("close", 16)),
        );
      }),
      h(
        "div",
        { class: "row end" },
        h(
          "button",
          {
            class: "btn primary",
            onclick: async () => {
              const ok = reports.filter((r) => !r.error);
              if (!ok.length) return;
              const warned = ok.filter((r) => warning(r));
              if (warned.length && !(await confirmDialog("Fichiers à vérifier", `${warned.length} fichier(s) ne semblent pas compatibles avec la cible. Les ajouter quand même ?`, "Ajouter"))) return;
              try {
                const done = await api.addLocalJars(ok.map((r) => r.path), target());
                toast("ok", `${done.length} mod(s) ajouté(s).`);
                reports = [];
                draw();
              } catch (e) {
                toast("err", errText(e), 9000);
              }
            },
          },
          "Ajouter à la destination",
        ),
      ),
    );
  }

  async function handle(paths: string[]) {
    const jars = paths.filter((p) => ext(p) === ".jar");
    const archives = paths.filter((p) => ARCHIVES.includes(ext(p)));
    if (paths.length && !jars.length && !archives.length) toast("err", "Seuls les fichiers .jar (ou un modpack .zip/.json/.mrpack) sont acceptés.");
    for (const a of archives) {
      if (!(await confirmDialog("Importer un modpack", `« ${a.split(/[\\/]/).pop()} » est une archive de modpack. L'importer comme nouveau modpack ?`, "Importer"))) continue;
      try {
        const r = await api.importModpack(a);
        toast("ok", `Modpack « ${r.modpack.name} » importé.`);
        r.warnings.forEach((w) => toast("info", w, 9000));
      } catch (e) {
        toast("err", errText(e), 9000);
      }
    }
    if (jars.length) {
      const fresh = (await api.inspectJars(jars)).filter((r) => !reports.some((x) => x.path === r.path));
      reports = [...reports, ...fresh];
      draw();
    }
  }

  const browse = async () => {
    const p = await open({ multiple: true, filters: [{ name: "Mods", extensions: ["jar", "zip", "mrpack", "json"] }] });
    if (p) void handle(Array.isArray(p) ? p : [p]);
  };

  drop.handler = (paths) => void handle(paths);

  const destSel = h(
    "select",
    { "aria-label": "Destination", onchange: () => ((dest = destSel.value), draw()) },
    h("option", { value: "mods", selected: dest === "mods" }, "Dossier mods de Legacy Launcher"),
    ...state.packs.map((p) => h("option", { value: `pack:${p.name}`, selected: dest === `pack:${p.name}` }, `Modpack : ${p.name} (${p.mc_version}, ${loaderName(p.loader)})`)),
  );

  root.append(
    h("h1", {}, "Ajouter des mods manuellement"),
    h(
      "div",
      { class: "dropzone", tabindex: "0", role: "button", onclick: () => void browse(), onkeydown: (e: KeyboardEvent) => e.key === "Enter" && void browse() },
      h("div", { class: "dz-ico" }, icon("add", 30)),
      h("strong", {}, "Glisse tes fichiers .jar ici"),
      h("span", { class: "muted" }, "ou clique pour les choisir. Un modpack (.zip, .json, .mrpack) peut aussi être déposé ici."),
    ),
    h("div", { class: "row" }, h("label", {}, "Destination : ", destSel)),
    list,
  );
  draw();
}

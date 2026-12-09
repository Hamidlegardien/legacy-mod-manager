// État partagé de l'interface.
import { listen } from "@tauri-apps/api/event";
import { api, type ActiveState, type InstalledVersion, type LoaderId, type Modpack, type Settings, type Target } from "./api";

export type ViewId = "search" | "mods" | "packs" | "manual" | "settings";

interface Ctx {
  mc: string;
  loader: LoaderId | null;
  pack: string | null;
}

function loadCtx(): Ctx {
  try {
    return { mc: "", loader: null, pack: null, ...JSON.parse(localStorage.getItem("ctx") ?? "{}") };
  } catch {
    return { mc: "", loader: null, pack: null };
  }
}

export const state = {
  settings: {} as Settings,
  installed: [] as InstalledVersion[],
  packs: [] as Modpack[],
  active: null as ActiveState | null,
  ctx: loadCtx(),
};

export const saveCtx = () => localStorage.setItem("ctx", JSON.stringify(state.ctx));

export async function refresh() {
  state.settings = await api.getSettings();
  const [installed, packs, active] = await Promise.all([
    api.listInstalledVersions().catch(() => []),
    api.listModpacks().catch(() => []),
    api.getActiveModpack().catch(() => null),
  ]);
  Object.assign(state, { installed, packs, active });
  if (!state.packs.some((p) => p.name === state.ctx.pack)) state.ctx.pack = state.packs[0]?.name ?? null;
}

export const selectedPack = () => state.packs.find((p) => p.name === state.ctx.pack) ?? null;

/** Version de Minecraft + loader visés : ceux du modpack en mode modpack, sinon ceux choisis par l'utilisateur. */
export function filters(): { mc: string; loader: LoaderId | null; pack: Modpack | null } {
  const pack = state.settings.mode === "modpack" ? selectedPack() : null;
  return pack ? { mc: pack.mc_version, loader: pack.loader, pack } : { mc: state.ctx.mc, loader: state.ctx.loader, pack: null };
}

export function currentTarget(): Target {
  const { pack } = filters();
  return pack ? { kind: "modpack", modpack: pack.name } : { kind: "mods" };
}

let navigator: (v: ViewId) => void = () => {};
export const setNavigator = (fn: (v: ViewId) => void) => (navigator = fn);
export const navigate = (v: ViewId) => navigator(v);

// --- Progression des téléchargements (événement « download-progress ») ---
type ProgressCb = (done: number, total: number) => void;
const listeners = new Map<string, ProgressCb>();

export function onProgress(id: string, cb: ProgressCb): () => void {
  listeners.set(id, cb);
  return () => listeners.delete(id);
}

export function startProgressListener() {
  void listen<{ id: string; done: number; total: number }>("download-progress", (e) => {
    listeners.get(e.payload.id)?.(e.payload.done, e.payload.total);
  });
}

/** Gestionnaire de fichiers glissés dans la fenêtre (défini par la vue « Ajouter manuellement »). */
export const drop: { handler: ((paths: string[]) => void) | null } = { handler: null };

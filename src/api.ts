// Couche d'accès aux commandes Rust (Tauri). Les arguments de premier niveau sont en camelCase,
// les champs des objets restent en snake_case (serde).
import { invoke } from "@tauri-apps/api/core";

export type LoaderId = "forge" | "neoforge" | "fabric" | "quilt";
export type SourceId = "modrinth" | "curseforge";

export interface Settings {
  setup_done: boolean;
  minecraft_dir: string;
  mode: "manual" | "modpack";
  subfolders: "off" | "family" | "version";
  mods_dir_override: string;
  curseforge_key: string;
  launcher_path: string;
}

export interface InstalledVersion {
  id: string;
  mc_version: string;
  loader: LoaderId | null;
  loader_version: string | null;
}

export interface ModHit {
  source: SourceId;
  id: string;
  name: string;
  author: string;
  description: string;
  downloads: number;
  icon_url: string | null;
  loaders: string[];
  page_url: string;
}

export interface ModVersion {
  source: SourceId;
  project_id: string;
  id: string;
  name: string;
  version_number: string;
  channel: string;
  mc_versions: string[];
  loaders: string[];
  date: string;
  file: { filename: string; url: string | null; size: number; sha1: string | null; sha512: string | null };
  dependencies: { project_id: string; required: boolean }[];
  manual_url: string | null;
}

export interface ResolvedDep {
  project: ModHit;
  version: ModVersion | null;
}

export interface PackMod {
  source: string;
  project_id: string;
  name: string;
  version_id: string;
  version_number: string;
  filename: string;
  sha1: string | null;
}

export interface Modpack {
  name: string;
  mc_version: string;
  loader: LoaderId;
  loader_version: string | null;
  created: number;
  mods: PackMod[];
}

export interface Target {
  kind: "mods" | "modpack";
  modpack?: string | null;
}

export interface JarInfo {
  name: string | null;
  version: string | null;
  mod_id: string | null;
  loaders: string[];
  forge_or_neoforge: boolean;
}

export interface LocalMod {
  file_name: string;
  enabled: boolean;
  size: number;
  info: JarInfo | null;
  managed: PackMod | null;
}

export interface JarReport {
  path: string;
  file_name: string;
  size: number;
  info: JarInfo | null;
  error: string | null;
}

export interface PlayTarget {
  dir: string;
  method: "A" | "B";
  version_hint: string | null;
  loader_installed: boolean;
}

export interface ActiveState {
  modpack: string;
  target_dir: string;
  backup_dir: string;
  files: string[];
}

export interface SearchQuery {
  query: string;
  mc_version: string | null;
  loader: LoaderId | null;
  offset: number;
}

export interface UpdateInfo {
  version: string;
  notes: string;
}

export const api = {
  getSettings: () => invoke<Settings>("get_settings"),
  saveSettings: (settings: Settings) => invoke<void>("save_settings", { settings }),
  detectMinecraftDir: () => invoke<string | null>("detect_minecraft_dir"),
  listInstalledVersions: () => invoke<InstalledVersion[]>("list_installed_versions"),
  modsDirForVersion: (versionId: string) => invoke<string>("mods_dir_for_version", { versionId }),
  minecraftRunning: () => invoke<boolean>("minecraft_running"),
  openExternal: (url: string) => invoke<void>("open_external", { url }),
  openFolder: (which: "mods" | "minecraft" | "app" | "modpack", modpack?: string) =>
    invoke<void>("open_folder", { which, modpack: modpack ?? null }),
  launchLauncher: () => invoke<void>("launch_launcher"),
  checkUpdate: () => invoke<UpdateInfo | null>("check_update"),
  installUpdate: () => invoke<void>("install_update"),
  applyWindowEffect: (dark: boolean) => invoke<"mica" | "acrylic" | "none">("apply_window_effect", { dark }),

  searchMods: (source: SourceId, query: SearchQuery) => invoke<ModHit[]>("search_mods", { source, query }),
  getModVersions: (source: SourceId, projectId: string, mcVersion: string | null, loader: LoaderId | null) =>
    invoke<ModVersion[]>("get_mod_versions", { source, projectId, mcVersion, loader }),
  getRequiredDependencies: (version: ModVersion, mcVersion: string | null, loader: LoaderId | null) =>
    invoke<ResolvedDep[]>("get_required_dependencies", { version, mcVersion, loader }),
  installMod: (version: ModVersion, name: string, target: Target) =>
    invoke<string>("install_mod", { version, name, target }),
  listMods: (target: Target) => invoke<LocalMod[]>("list_mods", { target }),
  toggleMod: (target: Target, fileName: string, enabled: boolean) =>
    invoke<string>("toggle_mod", { target, fileName, enabled }),
  deleteMod: (target: Target, fileName: string) => invoke<void>("delete_mod", { target, fileName }),

  listModpacks: () => invoke<Modpack[]>("list_modpacks"),
  createModpack: (name: string, mcVersion: string, loader: LoaderId, loaderVersion: string | null) =>
    invoke<Modpack>("create_modpack", { name, mcVersion, loader, loaderVersion }),
  renameModpack: (old: string, newName: string) => invoke<void>("rename_modpack", { old, new: newName }),
  duplicateModpack: (name: string, newName: string) => invoke<void>("duplicate_modpack", { name, newName }),
  deleteModpack: (name: string) => invoke<void>("delete_modpack", { name }),
  getPlayTarget: (name: string) => invoke<PlayTarget>("get_play_target", { name }),
  playModpack: (name: string, targetDir: string) => invoke<ActiveState>("play_modpack", { name, targetDir }),
  getActiveModpack: () => invoke<ActiveState | null>("get_active_modpack"),
  restoreOriginalMods: () => invoke<string | null>("restore_original_mods"),
  exportModpack: (name: string, path: string, format: "zip" | "json") =>
    invoke<void>("export_modpack", { name, path, format }),
  importModpack: (path: string) => invoke<{ modpack: Modpack; warnings: string[] }>("import_modpack", { path }),

  inspectJars: (paths: string[]) => invoke<JarReport[]>("inspect_jars", { paths }),
  identifyJar: (path: string) =>
    invoke<{ project_id: string; version_number: string } | null>("identify_jar", { path }),
  addLocalJars: (paths: string[], target: Target) => invoke<string[]>("add_local_jars", { paths, target }),
};

// Typed wrappers around the Tauri commands in `src-tauri/src/commands.rs`.
import { startDrag } from "@crabnebula/tauri-plugin-drag";
import { convertFileSrc, invoke } from "@tauri-apps/api/core";

export interface LibraryItem {
  id: string;
  createdAt: string;
  updatedAt: string;
  width: number;
  height: number;
  title: string;
  favorite: boolean;
  tags: string[];
  /** The application the screenshot was taken from, if known. */
  app: string | null;
  hasAnnotations: boolean;
  originalPath: string;
  renderPath: string | null;
  /** The GIF of a recording; `originalPath` is then its first frame. */
  animationPath: string | null;
}

export interface ListQuery {
  search?: string;
  favoritesOnly?: boolean;
  /** Only items taken from this application. */
  app?: string;
  /** ISO time: only items created at or after it. */
  from?: string;
  /** ISO time: only items created before it. */
  until?: string;
}

/** Counts for the library's navigation (`zwopp_core::library::Overview`). */
export interface Overview {
  total: number;
  favorites: number;
  /** Items created since the time passed to `libraryOverview`. */
  recent: number;
  /** Per month in local time (month 1–12), newest first. */
  months: { year: number; month: number; count: number }[];
  /** Per application, alphabetically; `icon` is a PNG file, if one was saved. */
  apps: { app: string; count: number; icon: string | null }[];
}

export interface ItemUpdate {
  title?: string;
  favorite?: boolean;
  tags?: string[];
}

export interface Rect {
  x: number;
  y: number;
  width: number;
  height: number;
}

/** Tells the backend the UI language, for the tray menu. */
export const setLanguage = (language: string) => invoke<void>("set_language", { language });

export type Theme = "light" | "dark";

/** The user settings (`zwopp_core::settings::Settings`). */
export interface Settings {
  /** "de" or "en"; null follows the system. */
  language: string | null;
  /** "light" or "dark"; null follows the system. */
  theme: Theme | null;
  /** Tauri accelerator, e.g. "CommandOrControl+Shift+X"; null = first free default. */
  captureHotkey: string | null;
  /** null = the default folder. */
  libraryDir: string | null;
  copyAfterCapture: boolean;
  editAfterCapture: boolean;
  /** Owned by the editor (see `editor/quickStyles.ts`). */
  editor: Record<string, unknown>;
  /** The first-start setup was done or skipped. */
  setupDone: boolean;
}

/** Why a combination cannot be the capture hotkey (`hotkeys::Reserved`). */
export type HotkeyReserved = "typing" | "appShortcut" | "system" | "invalid";
/** Why `accelerator` cannot be the capture hotkey on this system, or null if it can. */
export const hotkeyCheck = (accelerator: string) => invoke<HotkeyReserved | null>("hotkey_check", { accelerator });
/** Whether Windows' Snipping Tool has the Print key; null off Windows. */
export const printKeyForSnipping = () => invoke<boolean | null>("print_key_for_snipping");
/** Gives the Print key to the Snipping Tool (true) or frees it for Zwopp (false). */
export const setPrintKeyForSnipping = (on: boolean) => invoke<void>("set_print_key_for_snipping", { on });

export interface SettingsInfo {
  settings: Settings;
  /** The library folder in use; a changed setting applies after a restart. */
  libraryDir: string;
  defaultLibraryDir: string;
  /** ZWOPP_LIBRARY_DIR is set and wins over the setting. */
  libraryDirFromEnv: boolean;
  captureShortcut: string | null;
}

export const getSettings = () => invoke<SettingsInfo>("get_settings");
/** Applies and stores the settings; rejects (keeping the old hotkey) if the hotkey is taken. */
export const saveSettings = (settings: Settings) => invoke<SettingsInfo>("save_settings", { settings });
export const pickFolder = (title: string, start?: string) => invoke<string | null>("pick_folder", { title, start });
/** Asks where to save a JSON file; resolves to the path, or null if cancelled. */
export const saveTextFile = (title: string, name: string, contents: string) =>
  invoke<string | null>("save_text_file", { title, name, contents });
/** Asks for a JSON file; resolves to its contents, or null if cancelled. */
export const openTextFile = (title: string) => invoke<string | null>("open_text_file", { title });
export const restart = () => invoke<void>("restart");
/** Whether Zwopp starts at login; null in a development build, which cannot. */
export const getAutostart = () => invoke<boolean | null>("autostart");
export const setAutostart = (enabled: boolean) => invoke<void>("set_autostart", { enabled });

/** A finished library export (`archive::LibraryExport`). */
export interface LibraryExport {
  dir: string;
  count: number;
}
/** Asks for a folder and exports the whole library there; null if cancelled. Progress: `library:export-progress`. */
export const exportLibrary = (title: string) => invoke<LibraryExport | null>("export_library", { title });
export const revealFolder = (path: string) => invoke<void>("reveal_folder", { path });

/** How AI agents and the terminal reach Zwopp (`agents::AgentSetup`). */
export interface AgentSetup {
  /** False in a development build, which installs no skill. */
  available: boolean;
  /** The executable agents and scripts run. */
  executable: string;
  /** Where the Claude Code skill goes. */
  skillDir: string | null;
  skillInstalled: boolean;
  /** Makes `zwopp` a terminal command on this system; null where it already is. */
  terminalSetup: string | null;
}
export const agentSetup = () => invoke<AgentSetup>("agent_setup");
/** Installs the Claude Code skill with this executable's path. */
export const installSkill = () => invoke<AgentSetup>("install_skill");
export const removeSkill = () => invoke<AgentSetup>("remove_skill");

/** What a problem report can contain (`report::ReportInfo`). */
export interface ReportInfo {
  version: string;
  /** One of the operating systems of the bug form's dropdown. */
  os: string;
  osDetails: string;
  /** The end of the log, with home folder and user name left out. */
  log: string;
}
export const reportInfo = () => invoke<ReportInfo>("report_info");
/** Opens a prefilled issue form of Zwopp on GitHub in the browser. */
export const openIssue = (url: string) => invoke<void>("open_issue", { url });
export const openLogFolder = () => invoke<void>("open_log_folder");

/** A newer Zwopp on offer (`update::Available`). */
export interface AvailableUpdate {
  version: string;
  notes: string | null;
}
export interface UpdateStatus {
  /** False in a development build, which does not look for updates. */
  enabled: boolean;
  available: AvailableUpdate | null;
}
/** Download progress of an update, sent as `update:progress`. */
export interface UpdateProgress {
  downloaded: number;
  total: number | null;
}
export const updateStatus = () => invoke<UpdateStatus>("update_status");
/** Looks for an update now; the backend also does so by itself every few hours. */
export const checkUpdate = () => invoke<AvailableUpdate | null>("check_update");
/** Downloads and installs the update, then Zwopp restarts. */
export const installUpdate = () => invoke<void>("install_update");

/** A view the main window should switch to (`main_window::View`). */
export type RequestedView = { kind: "settings" } | { kind: "report" } | { kind: "editor"; item: LibraryItem };
/** The view waiting for the main window, if any; the backend announces one with `app:view`. */
export const takeView = () => invoke<RequestedView | null>("take_view");

export const captureShortcut = () => invoke<string | null>("capture_shortcut");
/** Starts a capture, after `delay` seconds if given. */
export const startCapture = (delay?: number) => invoke<void>("start_capture", { delay });
export const overlayFrame = (index: number) => invoke<ArrayBuffer>("overlay_frame", { index });

/** Monitors and windows of the running capture, in desktop pixels (shared by all monitors). */
export interface CaptureLayout {
  monitors: Rect[];
  /** Visible windows, topmost first. */
  windows: Rect[];
}

export const captureLayout = () => invoke<CaptureLayout>("capture_layout");

/** Saves `rect` (desktop pixels, may span monitors) as a new library item. */
export const finishCapture = (rect: Rect) => invoke<LibraryItem>("finish_capture", { rect });
export const cancelCapture = () => invoke<void>("cancel_capture");
/** Ends the capture and opens the library instead, or with `editor` the newest screenshot in the editor. */
export const captureToLibrary = (editor = false) => invoke<void>("capture_to_library", { editor });

/** What the capture overlay takes: a still screenshot or a recording of the region. */
export type CaptureMode = "screenshot" | "panorama" | "gif";
export type RecordingMode = Exclude<CaptureMode, "screenshot">;

/** Starts recording `rect` instead of taking a screenshot of it. */
export const startRecording = (rect: Rect, mode: RecordingMode) =>
  invoke<void>("start_recording", { rect, mode });
/** Ends the recording and saves it to the library. */
export const stopRecording = () => invoke<void>("stop_recording");
export const cancelRecording = () => invoke<void>("cancel_recording");

/** Sent to the recording bar a few times a second (`recording.rs`). */
export interface RecordingProgress {
  mode: RecordingMode;
  seconds: number;
  /** Panorama: the size joined so far. */
  width: number;
  height: number;
  /** Panorama: Zwopp scrolls by itself; moving the mouse takes over. */
  auto: boolean;
  /** Panorama: scrolled too far at once, the last frames do not fit on. */
  lost: boolean;
  /** The limit is reached; the recording ends by itself. */
  full: boolean;
}

/** One page of the library, newest first. */
export const listItems = (query: ListQuery, offset: number, limit: number) =>
  invoke<LibraryItem[]>("list_items", { query, offset, limit });
export const countItems = (query: ListQuery) => invoke<number>("count_items", { query });
/** Index of an item in the list for `query`, or null if it does not match. */
export const itemPosition = (id: string, query: ListQuery = {}) =>
  invoke<number | null>("item_position", { id, query });
export const libraryOverview = (recentSince: Date) =>
  invoke<Overview>("library_overview", { recentSince: recentSince.toISOString() });
export const listTags = () => invoke<string[]>("list_tags");
export const updateItem = (id: string, update: ItemUpdate) =>
  invoke<LibraryItem>("update_item", { id, update });
export const deleteItem = (id: string) => invoke<void>("delete_item", { id });
export const copyItem = (id: string) => invoke<void>("copy_item", { id });

/**
 * Asks where to save the item and writes it as PNG, JPEG or WebP (by the
 * chosen extension). Resolves to the path, or null if cancelled.
 */
export const exportItem = (id: string, title: string) => invoke<string | null>("export_item", { id, title });

/**
 * Drags the item into another app as a PNG file named after its title.
 * Call it from `dragstart` (after `preventDefault`) while the mouse is down.
 */
export async function dragOut(id: string) {
  const { file, icon } = await invoke<{ file: string; icon: string }>("drag_file", { id });
  await startDrag({ item: [file], icon, mode: "copy" });
}

export const readOriginal = (id: string) => invoke<ArrayBuffer>("read_original", { id });
export const loadDocument = (id: string) => invoke<unknown>("load_document", { id });
export const saveDocument = (id: string, document: unknown) =>
  invoke<void>("save_document", { id, document });
export const saveAsset = (id: string, png: Uint8Array) =>
  invoke<string>("save_asset", png, { headers: { "item-id": id } });
export const readAsset = (id: string, name: string) => invoke<ArrayBuffer>("read_asset", { id, name });
export const saveRender =(id: string, png: Uint8Array) =>
  invoke<LibraryItem>("save_render", png, { headers: { "item-id": id } });

/** Thumbnail URL for the library grid and filmstrip (served by `thumbs.rs`). */
export const thumbUrl = (item: LibraryItem) =>
  `${convertFileSrc(item.id, "thumb")}?v=${encodeURIComponent(item.updatedAt)}`;

/** URL for showing a library file in an <img>; `version` busts the cache after edits. */
export const fileUrl = (path: string, version: string) =>
  `${convertFileSrc(path)}?v=${encodeURIComponent(version)}`;

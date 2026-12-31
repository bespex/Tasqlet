// The only way the UI talks to the Rust side. Every function has a mock, so the UI runs in a plain
// browser (`npm run dev`) without Tauri. See CLAUDE.md, "So läuft jeder Schritt".
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import type { Appearance } from "@bespex/themes";
import { systemLang } from "./i18n";
import { mockSnapshot } from "./mock-data";
import { matchChecklist, parseList, previewLines, shownTitle } from "./mock-markdown";
import { mockParse } from "./mock-quick";
import { mockRecentlyDone, mockSearch, searchTerms } from "./mock-search";
import providerList from "../../../crates/tasqlet-sync/providers/v1/providers.json";
import type {
  Act,
  Age,
  AiChange,
  Captured,
  CaptureKey,
  Item,
  Language,
  OldDone,
  PopoverPosition,
  ProviderList,
  QuickEntry,
  ResolvedEndpoint,
  SearchResult,
  SearchScope,
  Settings,
  SidebarSide,
  Snapshot,
  SyncActivity,
  SyncRunProblem,
  SyncSetup,
  SyncStorage,
  SyncTest,
  WindowForm,
} from "./types";

/** True inside the Tauri webview, false in the browser preview. */
export const inTauri = (): boolean => typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

/** Ids of the preview's own items: a counter, not the clock, so two in one millisecond differ. */
let lastId = 0;
const newId = (prefix: string) => `${prefix}${Date.now()}-${++lastId}`;

/** The browser preview's own little store: sample data, changed by capture and undo. */
const preview = {
  snapshot: sample(),
  history: [] as Snapshot[],
  listeners: new Set<() => void>(),
  changed() {
    this.listeners.forEach((l) => l());
  },
};

/** The sample data, ordered as the core repairs it on loading (ideas from before their order, D61). */
function sample(): Snapshot {
  const snap = mockSnapshot(new Date(), sampleLang());
  renumber(snap.items);
  return snap;
}

/** The language of the preview's sample data: the one set in the preview, else the system's. */
function sampleLang(): "de" | "en" {
  const saved = typeof sessionStorage !== "undefined" ? sessionStorage.getItem("tq-settings") : null;
  const language = saved ? (JSON.parse(saved) as Settings).language : "auto";
  return language === "auto" ? systemLang() : language;
}

/** The resources stay in the user's order; each gets its `Alt+n` digit by position. */
export function rankResources(items: Item[]): Item[] {
  for (const item of items) {
    item.resources = item.resources.map((r, index) => ({ ...r, digit: index < 9 ? index + 1 : null }));
  }
  return items;
}

/** Moves the entry with `id` by `delta` places, stopping at the ends. */
function shift<T extends { id: string }>(list: T[], id: string, delta: number) {
  const from = list.findIndex((e) => e.id === id);
  if (from < 0) throw new Error("unknown entry");
  const [entry] = list.splice(from, 1);
  list.splice(Math.max(0, Math.min(list.length, from + delta)), 0, entry);
}

/** Mock values for the browser preview and for tests. */
export const mock = {
  schemaVersion: 1,
  /** The entry whose Marq preview the browser preview pretends to show. */
  marqOpen: null as string | null,
  snapshot: () => {
    const copy = structuredClone(preview.snapshot);
    rankResources(copy.items);
    for (const it of copy.items) {
      it.shown_title = shownTitle(it);
      it.preview = previewLines(it);
      it.conflict = /^--- Konflikt vom .* ---\s*$/m.test(it.note);
    }
    return copy;
  },
  /** Back to the sample data (tests). */
  reset() {
    preview.snapshot = sample();
    preview.history = [];
  },
};

export async function schemaVersion(): Promise<number> {
  return inTauri() ? invoke<number>("schema_version") : mock.schemaVersion;
}

/** All items plus global state, loaded from the data folder by the core. */
/**
 * The open items (done ones stay out, they are reached through the search) and the global state.
 * `include`: one done item to deliver anyway, the one the elaboration shows.
 */
export async function loadSnapshot(include: string | null = null): Promise<Snapshot> {
  if (inTauri()) return invoke<Snapshot>("snapshot", { include });
  const s = mock.snapshot();
  const midnight = new Date().setHours(0, 0, 0, 0);
  const done_today = s.items.filter((i) => i.state === "done" && i.done_at && Date.parse(i.done_at) >= midnight).length;
  return { ...s, done_today, items: s.items.filter((i) => i.state !== "done" || i.id === include) };
}

/** Hides the popover; the app keeps running in the background. No-op in the browser. */
export async function hidePopover(): Promise<void> {
  if (inTauri()) await invoke("hide_popover");
}

/** Calls `onHidden` whenever the popover was hidden (focus lost, Esc, tray), so the UI can step back. */
export async function watchHidden(onHidden: () => void): Promise<() => void> {
  if (!inTauri()) return () => {};
  return listen("popover-hidden", onHidden);
}

/** Makes the popover twice as wide for the elaboration, or normal again. No-op in the browser. */
export async function setWide(wide: boolean): Promise<void> {
  if (inTauri()) await invoke("set_wide", { wide });
}

/** Pins the popover: it stays open when another window gets the focus (D37). Hiding unpins. */
export async function setPinned(pinned: boolean): Promise<void> {
  if (inTauri()) await invoke("set_pinned", { pinned });
}

/** Dragging files or links over the popover, in CSS pixels of the page. */
export type DropEvent =
  | { type: "over"; x: number; y: number }
  | { type: "drop"; x: number; y: number; targets: string[] }
  | { type: "leave" };

/** Calls `onDrop` while files or links are dragged over the popover and when they are dropped
 *  (plan 2.5). In Tauri the shell's drop event brings real paths; in the preview the page's own
 *  drag and drop stands in, reading `text/uri-list`. */
export async function watchDrop(onDrop: (e: DropEvent) => void): Promise<() => void> {
  if (inTauri()) {
    return getCurrentWebview().onDragDropEvent(({ payload: p }) => {
      if (p.type === "leave") return onDrop({ type: "leave" });
      const r = window.devicePixelRatio || 1;
      const x = p.position.x / r;
      const y = p.position.y / r;
      if (p.type === "drop") onDrop({ type: "drop", x, y, targets: p.paths });
      else onDrop({ type: "over", x, y });
    });
  }
  const over = (e: DragEvent) => {
    e.preventDefault();
    onDrop({ type: "over", x: e.clientX, y: e.clientY });
  };
  const leave = (e: DragEvent) => {
    if (!e.relatedTarget) onDrop({ type: "leave" });
  };
  const drop = (e: DragEvent) => {
    e.preventDefault();
    const list = e.dataTransfer?.getData("text/uri-list") || e.dataTransfer?.getData("text/plain") || "";
    const targets = list
      .split(/\r?\n/)
      .map((l) => l.trim())
      .filter((l) => l && !l.startsWith("#"))
      .map((l) => (l.startsWith("file://") ? decodeURIComponent(l.slice(7)) : l));
    onDrop({ type: "drop", x: e.clientX, y: e.clientY, targets });
  };
  window.addEventListener("dragover", over);
  window.addEventListener("dragleave", leave);
  window.addEventListener("drop", drop);
  return () => {
    window.removeEventListener("dragover", over);
    window.removeEventListener("dragleave", leave);
    window.removeEventListener("drop", drop);
  };
}

/** Calls `onShown` whenever the app has just shown the popover, so the UI can refresh. */
export async function watchShown(onShown: () => void): Promise<() => void> {
  if (!inTauri()) return () => {};
  return listen("popover-shown", onShown);
}

/** Calls `onChanged` whenever the items changed (an action, the tray menu, another program). */
export async function watchChanged(onChanged: () => void): Promise<() => void> {
  if (!inTauri()) {
    preview.listeners.add(onChanged);
    return () => preview.listeners.delete(onChanged);
  }
  return listen("store-changed", onChanged);
}

/** Calls `onChange` when the AI assistant changed something over MCP (plan 2.7); not in the preview. */
export async function watchAi(onChange: (change: AiChange) => void): Promise<() => void> {
  if (!inTauri()) return () => {};
  return listen<AiChange>("ai-changed", (e) => onChange(e.payload));
}

/** Restores the previous version of a damaged data file and leaves read-only mode. */
export async function restoreBackup(): Promise<void> {
  if (inTauri()) await invoke("restore_backup");
}

/** Opens the settings in a window of their own (D40); the preview shows them in the popover. */
export async function openSettings(section: string | null = null): Promise<void> {
  if (inTauri()) await invoke("open_settings", { section });
}

/** Calls back when the open settings window is asked to show a section. */
export async function watchSettingsSection(onSection: (section: string) => void): Promise<() => void> {
  if (!inTauri()) return () => {};
  return listen<string>("settings-section", (e) => onSection(e.payload));
}

/** Tells a window built hidden that its page is drawn with its data, so it shows now. */
export async function windowReady(): Promise<void> {
  if (inTauri()) await invoke("window_ready");
}

/** Calls `onChanged` when a setting changed in the settings window (language, appearance). */
export async function watchSettings(onChanged: () => void): Promise<() => void> {
  if (!inTauri()) return () => {};
  return listen("settings-changed", onChanged);
}

/** Calls `onCapture` when the tray menu asks for quick capture. */
export async function watchCapture(onCapture: () => void): Promise<() => void> {
  if (!inTauri()) return () => {};
  return listen("focus-capture", onCapture);
}

/** What the quick entry recognises in `text` (live while typing). */
export async function parseQuick(text: string): Promise<QuickEntry> {
  return inTauri() ? invoke<QuickEntry>("parse_quick", { text }) : mockParse(text);
}

/** Saves the quick entry with one of the three keys. Rejects if there is nothing to save. */
export async function capture(text: string, key: CaptureKey): Promise<Captured> {
  if (inTauri()) return invoke<Captured>("capture", { text, key });
  const entry = mockParse(text);
  if (!entry.title && entry.resources.length === 0 && entry.body.length === 0) throw new Error("nothing to save");
  preview.history.push(structuredClone(preview.snapshot));
  const items = preview.snapshot.items;
  const focus = () => items.filter((i) => i.state === "focus").sort((a, b) => a.order - b.order);
  const now = new Date().toISOString();
  const placed = key;
  const state: Item["state"] = placed === "now" ? "focus" : placed;
  const item: Item = {
    id: newId("m"),
    title: entry.title,
    state,
    active: false,
    last_active: false,
    order: 0,
    note: entry.body.map((l) => l.text).join("\n"),
    checklist: [],
    resources: entry.resources.map((r, i) => ({ ...r, id: newId("mr"), used_at: null })),
    date: entry.date,
    tags: [],
    created_at: now,
    updated_at: now,
    done_at: null,
  };
  const replaced = placed === "now" && items.some((i) => i.active);
  if (placed === "now") {
    const rest = focus();
    for (const other of items) {
      other.last_active = replaced && other.active;
      other.active = false;
    }
    item.active = true;
    [item, ...rest].forEach((x, i) => (x.order = i));
  } else if (state === "focus") {
    item.order = items.filter((i) => i.state === state).length;
  } else {
    // A new idea stands on top of the ideas, as in the core (D61).
    item.order = -1;
  }
  items.push(item);
  renumber(items);
  preview.changed();
  const position = state === "focus" ? focus().findIndex((i) => i.id === item.id) + 1 : null;
  return { title: item.title, placed, position, replaced };
}

/** Undoes the last action. Rejects if there is nothing to undo. */
export async function undo(): Promise<void> {
  if (inTauri()) return invoke("undo");
  const before = preview.history.pop();
  if (!before) throw new Error("nothing to undo");
  preview.snapshot = before;
  preview.changed();
}

/** Closes the gaps in the order of focus (the active item first) and of the ideas (newest first on a tie,
 *  as data from before their order), preview only. */
function renumber(items: Item[]): void {
  for (const state of ["focus", "idea"] as const)
    items
      .filter((i) => i.state === state)
      .sort(
        (a, b) => Number(b.active) - Number(a.active) || a.order - b.order || b.created_at.localeCompare(a.created_at),
      )
      .forEach((i, n) => (i.order = n));
}

/** Carries out a change to one item. Rejects if the core would refuse it. */
export async function act(change: Act): Promise<void> {
  if (inTauri()) return invoke("act", { act: change });
  const snap = preview.snapshot;
  const items = snap.items;
  const find = (id: string) => {
    const item = items.find((i) => i.id === id);
    if (!item) throw new Error("unknown item");
    return item;
  };
  const edit = change.kind === "set_note";
  const before = structuredClone(snap);
  const now = new Date().toISOString();
  const move = (item: Item, state: Item["state"]) => {
    // The marks of D58, as the core keeps them.
    item.waiting_since = null;
    item.parked_at = state === "idea" && item.state === "focus" ? now : null;
    if (state === "idea") item.started_at = null;
    item.state = state;
    item.active = false;
    item.last_active = false;
    item.order = 9999;
    item.updated_at = now;
  };
  switch (change.kind) {
    case "start": {
      const item = find(change.id);
      const left = items.find((i) => i.active && i.id !== item.id);
      items.forEach((i) => ((i.last_active = i === left), (i.active = false)));
      item.state = "focus";
      item.active = true;
      item.last_active = false;
      item.waiting_since = null;
      item.parked_at = null;
      item.started_at ??= now;
      item.order = -1;
      snap.on_break = false;
      break;
    }
    case "finish": {
      const item = find(change.id);
      move(item, "done");
      item.done_at = now;
      break;
    }
    case "split_rest": {
      const done = find(change.id);
      const open = done.checklist.filter((c) => !c.done);
      if (done.state !== "done") throw new Error("not applicable");
      if (!open.length) break;
      items.push({
        ...structuredClone(done),
        id: newId("m"),
        title: `${done.title.trim()} (Rest)`,
        state: "focus",
        active: false,
        last_active: false,
        order: 9999,
        note: change.note,
        checklist: open.map((c) => ({ id: newId("mc"), text: c.text, done: false })),
        resources: done.resources.map((r) => ({ ...r, id: newId("mr"), used_at: null })),
        date: null,
        created_at: now,
        updated_at: now,
        done_at: null,
      });
      break;
    }
    case "pause":
      if (!items.some((i) => i.active)) throw new Error("no active item");
      snap.on_break = true;
      break;
    case "resume":
      snap.on_break = false;
      break;
    case "send_to":
      move(find(change.id), change.to);
      break;
    case "set_waiting": {
      const item = find(change.id);
      if (item.state !== "focus") throw new Error("not applicable");
      if (!!item.waiting_since === change.waiting) return;
      if (!change.waiting) {
        item.waiting_since = null;
        break;
      }
      snap.on_break = snap.on_break && !item.active;
      item.active = false;
      item.last_active = false;
      item.waiting_since = now;
      item.order = 9999;
      break;
    }
    case "unpark": {
      const item = find(change.id);
      if (item.state !== "idea") throw new Error("not applicable");
      item.parked_at = null;
      break;
    }
    case "to_front": {
      const item = find(change.id);
      if (item.state !== "idea" || item.order === 0) throw new Error("not applicable");
      item.order = -1;
      break;
    }
    case "to_back": {
      const item = find(change.id);
      if (item.state !== "focus" && item.state !== "idea") throw new Error("not applicable");
      const last = Math.max(...items.filter((i) => i.state === item.state).map((i) => i.order));
      if (item.order === last) throw new Error("not applicable");
      snap.on_break = snap.on_break && !item.active;
      item.active = false;
      item.last_active = false;
      item.order = 9999;
      break;
    }
    case "to_next": {
      const item = find(change.id);
      if (item.state === "focus" && item.order === 0) throw new Error("not applicable");
      if (item.state === "focus" && item.order === 1) return;
      const queue = items.filter((i) => i.state === "focus" && i !== item).sort((a, b) => a.order - b.order);
      item.state = "focus";
      item.parked_at = null;
      item.active = false;
      item.last_active = false;
      queue.splice(Math.min(1, queue.length), 0, item);
      queue.forEach((i, n) => (i.order = n));
      break;
    }
    case "move_by": {
      const item = find(change.id);
      const queue = items.filter((i) => i.state === item.state).sort((a, b) => a.order - b.order);
      const from = queue.indexOf(item);
      const to = from + change.delta;
      if (
        (item.state !== "focus" && item.state !== "idea") ||
        from < 1 ||
        to < 1 ||
        to >= queue.length ||
        change.delta === 0
      )
        throw new Error("not applicable");
      queue.splice(to, 0, queue.splice(from, 1)[0]);
      queue.forEach((i, n) => (i.order = n));
      break;
    }
    case "brainstorm": {
      const text = change.text.trim();
      if (!text) throw new Error("empty name");
      const item = find(change.id);
      const found = mockParse(text).resources[0];
      if (found && found.target === text) {
        if (!item.resources.some((r) => r.target === text))
          item.resources.push({ ...found, id: newId("mr"), used_at: null });
      } else {
        item.checklist.push({ id: newId("mc"), text, done: false });
      }
      break;
    }
    case "remove_resource": {
      const item = find(change.id);
      const before = item.resources.length;
      item.resources = item.resources.filter((r) => r.id !== change.resource);
      if (item.resources.length === before) throw new Error("unknown resource");
      break;
    }
    case "rename": {
      const title = change.title.trim();
      const item = find(change.id);
      if (!title && item.state !== "idea") throw new Error("empty name");
      item.title = title;
      break;
    }
    case "set_note":
      find(change.id).note = change.note;
      break;
    case "add_check": {
      const text = change.text.trim();
      if (!text) throw new Error("empty name");
      find(change.id).checklist.push({ id: newId("mc"), text, done: false });
      break;
    }
    case "toggle_check": {
      const step = find(change.id).checklist.find((c) => c.id === change.check);
      if (!step) throw new Error("unknown step");
      step.done = !step.done;
      break;
    }
    case "rename_check": {
      const text = change.text.trim();
      if (!text) throw new Error("empty name");
      const step = find(change.id).checklist.find((c) => c.id === change.check);
      if (!step) throw new Error("unknown step");
      step.text = text;
      break;
    }
    case "remove_check": {
      const item = find(change.id);
      if (!item.checklist.some((c) => c.id === change.check)) throw new Error("unknown step");
      item.checklist = item.checklist.filter((c) => c.id !== change.check);
      break;
    }
    case "set_checklist": {
      const item = find(change.id);
      const list = matchChecklist(item.checklist, parseList(change.text), () => newId("mc"));
      if (JSON.stringify(list) === JSON.stringify(item.checklist)) return; // unchanged: success, no undo step
      item.checklist = list;
      break;
    }
    case "move_check":
      shift(find(change.id).checklist, change.check, change.delta);
      break;
    case "move_resource":
      shift(find(change.id).resources, change.resource, change.delta);
      break;
    case "delete": {
      find(change.id);
      items.splice(
        items.findIndex((i) => i.id === change.id),
        1,
      );
      break;
    }
    case "set_date":
      find(change.id).date = change.date;
      break;
    case "add_resource": {
      // Like the core: a path with spaces is kept as a file link.
      const raw = change.target.trim();
      const target =
        raw.startsWith("/") && /\s/.test(raw) ? "file://" + raw.split("/").map(encodeURIComponent).join("/") : raw;
      const entry = mockParse(target);
      const found = entry.resources[0];
      if (!found || found.target !== target) throw new Error("not a resource");
      const item = find(change.id);
      if (item.resources.some((r) => r.target === target)) return;
      item.resources.push({ ...found, id: newId("mr"), used_at: null });
      break;
    }
  }
  renumber(items);
  if (!edit) preview.history.push(before);
  preview.changed();
}

/** Opens one resource of an item and notes the time. The preview only marks it as used. */
export async function openResource(id: string, resource: string): Promise<void> {
  if (inTauri()) return invoke("open_resource", { id, resource });
  const found = preview.snapshot.items.find((i) => i.id === id)?.resources.find((r) => r.id === resource);
  if (!found) throw new Error("unknown resource");
  found.used_at = new Date().toISOString();
  preview.changed();
}

/** Opens all resources of an item, in their order. */
export async function openAll(id: string): Promise<void> {
  if (inTauri()) return invoke("open_all", { id });
  const item = preview.snapshot.items.find((i) => i.id === id);
  if (!item) throw new Error("unknown item");
  const now = new Date().toISOString();
  item.resources.forEach((r) => (r.used_at = now));
  preview.changed();
}

/** Full text search over everything, finished items included; without words the recently finished. */
export async function search(query: string, scope: SearchScope = "all"): Promise<SearchResult> {
  if (inTauri()) return invoke<SearchResult>("search", { query, scope });
  const items = mock.snapshot().items.filter((i) => scope === "all" || (scope === "done") === (i.state === "done"));
  const blank = searchTerms(query).length === 0;
  const recent = blank && scope !== "open";
  return {
    recent,
    items: recent ? mockRecentlyDone(items, scope === "done" ? 50 : 10) : blank ? [] : mockSearch(items, query),
  };
}

/** The preview's settings live in the session, so a reload (language switch) keeps them. */
let previewMemory: Settings | null = null;
const previewSettings = (): Settings => {
  const saved = typeof sessionStorage !== "undefined" ? sessionStorage.getItem("tq-settings") : null;
  if (saved) return JSON.parse(saved) as Settings;
  return (
    previewMemory ?? {
      language: "auto",
      popover_position: "corner",
      window_form: "popover",
      sidebar_side: "auto",
      autostart: false,
      wayland: false,
      toggle_key: "Ctrl+Alt+KeyQ",
      toggle_key_problem: null,
      jira: [{ project: "CORE", base: "https://jira.example.com" }],
    }
  );
};
const keepPreview = (s: Settings) => {
  previewMemory = s;
  if (typeof sessionStorage !== "undefined") sessionStorage.setItem("tq-settings", JSON.stringify(s));
};

/** Settings for the dialog: language, popover position, appearance, autostart, learned Jira projects. */
export async function getSettings(): Promise<Settings> {
  return inTauri() ? invoke<Settings>("get_settings") : previewSettings();
}

/** Saves language and popover position. A new language shows after a reload (and in the tray after a restart). */
export async function setSettings(language: Language, popoverPosition: PopoverPosition): Promise<void> {
  if (inTauri()) return invoke("set_settings", { language, popoverPosition });
  keepPreview({ ...previewSettings(), language, popover_position: popoverPosition });
}

/** Saves how Tasqlet opens: popover or sidebar, and the edge of the sidebar (D41). */
export async function setWindowForm(windowForm: WindowForm, sidebarSide: SidebarSide): Promise<void> {
  if (inTauri()) return invoke("set_window_form", { windowForm, sidebarSide });
  keepPreview({ ...previewSettings(), window_form: windowForm, sidebar_side: sidebarSide });
}

/** Saves colour theme and style (plan 2.6). */
export async function setAppearance(appearance: Appearance): Promise<void> {
  if (inTauri()) return invoke("set_appearance", { appearance });
  keepPreview({ ...previewSettings(), appearance });
}

/** Switches autostart at login on or off. */
export async function setAutostart(enabled: boolean): Promise<void> {
  if (inTauri()) return invoke("set_autostart", { enabled });
  keepPreview({ ...previewSettings(), autostart: enabled });
}

/** A new global key for the popover (empty: none). Rejects with "invalid", "taken" or "unsupported";
 *  then the old key stays (D36). */
export async function setToggleKey(keys: string): Promise<void> {
  if (inTauri()) return invoke("set_toggle_key", { keys });
  if (keys === "Ctrl+Alt+KeyX") throw "taken"; // to see the message in the preview
  keepPreview({ ...previewSettings(), toggle_key: keys, toggle_key_problem: null });
}

/** While a key is recorded, the global one is let go, so pressing it does not hide the popover. */
export async function suspendToggleKey(suspended: boolean): Promise<void> {
  if (inTauri()) return invoke("suspend_toggle_key", { suspended });
}

/** Forgets a learned Jira project (D26). */
export async function forgetJira(project: string): Promise<void> {
  if (inTauri()) return invoke("forget_jira", { project });
  const s = previewSettings();
  keepPreview({ ...s, jira: s.jira.filter((j) => j.project !== project) });
}

/** The first day that stays, as the core counts it (crates/tasqlet-core/src/cleanup.rs); preview only. */
function mockCutoff(age: Age): string {
  const now = new Date();
  if (age === "week") return new Date(now.getFullYear(), now.getMonth(), now.getDate() - 7).toISOString();
  const months = { year: 12, six_months: 6, three_months: 3, month: 1 }[age];
  const lastDay = new Date(now.getFullYear(), now.getMonth() - months + 1, 0).getDate();
  return new Date(now.getFullYear(), now.getMonth() - months, Math.min(now.getDate(), lastDay)).toISOString();
}
const mockOld = (age: Age) =>
  preview.snapshot.items.filter((i) => i.state === "done" && (i.done_at ?? i.updated_at) < mockCutoff(age));

/** How many finished items are older than each age, the longest first (D78). */
export async function oldDone(): Promise<OldDone[]> {
  if (inTauri()) return invoke<OldDone[]>("old_done");
  const ages: Age[] = ["year", "six_months", "three_months", "month", "week"];
  return ages.map((age) => ({ age, count: mockOld(age).length }));
}

/** Deletes the finished items older than `age` (D78); `version` is for {@link undoClearDone}. */
export async function clearDone(age: Age): Promise<{ count: number; version: number }> {
  if (inTauri()) return invoke("clear_done", { age });
  const old = new Set(mockOld(age).map((i) => i.id));
  if (old.size) {
    preview.history.push(structuredClone(preview.snapshot));
    preview.snapshot.items = preview.snapshot.items.filter((i) => !old.has(i.id));
    preview.changed();
  }
  return { count: old.size, version: preview.history.length };
}

/** Brings them back. Rejects if something else was changed since. */
export async function undoClearDone(version: number): Promise<void> {
  if (inTauri()) return invoke("undo_clear_done", { version });
  if (preview.history.length !== version) throw new Error("nothing to undo");
  return undo();
}

// Sync setup (Tasqlet-Android T19). The preview uses the bundled provider list; a bucket named
// "missing" and a secret "wrong" show the failures, a bucket "shared" holds a vault already, and the
// passphrase "wrong" does not open it.

const previewSync = (): SyncSetup | null => {
  const saved = typeof sessionStorage !== "undefined" ? sessionStorage.getItem("tq-sync") : null;
  return saved ? (JSON.parse(saved) as SyncSetup) : null;
};
const keepSync = (s: SyncSetup | null) => {
  if (typeof sessionStorage === "undefined") return;
  if (s) sessionStorage.setItem("tq-sync", JSON.stringify(s));
  else sessionStorage.removeItem("tq-sync");
};

/** The provider list: fetched from `Data` if possible, else the cached or the bundled copy (A25). */
export async function syncProviders(): Promise<ProviderList> {
  if (inTauri()) return invoke<ProviderList>("sync_providers");
  return { ...(providerList as unknown as ProviderList), source: "bundled" };
}

/** The endpoint for the chosen region and values, to show for confirmation (A7). */
export async function syncResolve(
  provider: string,
  region: string | null,
  values: Record<string, string>,
): Promise<ResolvedEndpoint> {
  if (inTauri()) return invoke<ResolvedEndpoint>("sync_resolve", { provider, region, values });
  const p = (providerList as unknown as ProviderList).providers.find((x) => x.id === provider);
  if (!p) throw "unknown provider";
  let endpoint = p.endpoint.template.replace("{region}", region ?? "");
  for (const [k, v] of Object.entries(values)) endpoint = endpoint.replace(`{${k}}`, v.trim().toLowerCase());
  return { endpoint, region: p.endpoint.signing_region ?? region ?? "us-east-1", addressing: p.addressing };
}

/** Opens a link of the provider list in the browser. */
export async function syncOpenLink(url: string): Promise<void> {
  if (inTauri()) return invoke("sync_open_link", { url });
  window.open(url, "_blank", "noopener");
}

/** The connection test (A24): write, read, list and delete a probe object. */
export async function syncTest(storage: SyncStorage, secret: string | null): Promise<SyncTest> {
  if (inTauri()) return invoke<SyncTest>("sync_test", { storage, secret });
  await new Promise((r) => setTimeout(r, 600));
  if (storage.kind === "folder")
    return storage.path.trim().startsWith("/")
      ? { ok: true, vault: false }
      : { ok: false, step: "connect", kind: "not_found", detail: storage.path };
  if (storage.bucket === "missing")
    return { ok: false, step: "write", kind: "not_found", detail: "404 Not Found NoSuchBucket" };
  if (secret === "wrong")
    return {
      ok: false,
      step: "write",
      kind: "unauthorized",
      detail: "403 Forbidden AccessDenied Signature validation failed",
    };
  return { ok: true, vault: storage.bucket === "shared" };
}

/** A random passphrase for a new vault. */
export async function syncSuggestPassphrase(): Promise<string> {
  if (inTauri()) return invoke<string>("sync_suggest_passphrase");
  const words = ["acid", "brick", "cider", "dwarf", "ember", "fable", "giant", "hazel", "ivory", "jolly"];
  return Array.from({ length: 6 }, () => words[Math.floor(Math.random() * words.length)]).join("-");
}

/** Creates the vault or opens the existing one, keeps the secrets in the keyring and saves the setup.
 *  Rejects with a code, see `saveText` in `sync.ts`. */
export async function syncSave(
  storage: SyncStorage,
  secret: string | null,
  passphrase: string,
  create: boolean,
): Promise<SyncSetup> {
  if (inTauri()) return invoke<SyncSetup>("sync_save", { storage, secret, passphrase, create });
  await new Promise((r) => setTimeout(r, 600));
  if (create && passphrase.trim().length < 12) throw "too_short";
  if (!create && passphrase === "wrong") throw "wrong_passphrase";
  const setup = { device: "a1b2c3d4e5f6", storage };
  keepSync(setup);
  return setup;
}

/** The sync set up on this device, or null. */
export async function syncStatus(): Promise<SyncSetup | null> {
  return inTauri() ? invoke<SyncSetup | null>("sync_status") : previewSync();
}

/** Ends the sync on this device; the data and the vault in the storage stay. */
export async function syncRemove(): Promise<void> {
  if (inTauri()) return invoke("sync_remove");
  keepSync(null);
}

/** The pairing QR code for another device as SVG (T20); the preview draws a stand-in. */
export async function syncPair(): Promise<string> {
  if (inTauri()) return invoke<string>("sync_pair");
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 29 29" width="320" height="320"><rect width="29" height="29" fill="#fff"/><path d="M2 2h7v7H2zM20 2h7v7h-7zM2 20h7v7H2z" fill="none" stroke="#000"/><path d="M4 4h3v3H4zM22 4h3v3h-3zM4 22h3v3H4zM12 3h2v2h-2zM15 6h2v2h-2zM11 11h3v2h-3zM16 12h2v4h-2zM12 16h2v3h-2zM20 14h2v2h-2zM23 18h3v2h-3zM18 21h2v3h-2zM14 23h3v2h-3z" fill="#000"/></svg>`;
}

/** The preview pretends a round three minutes ago and one entry with a conflict copy. */
const previewActivity: SyncActivity = {
  running: false,
  last_ok: new Date(Date.now() - 3 * 60_000).toISOString(),
  error: null,
  conflicts: [{ id: "preview-conflict", title: "Quartalsbericht abschließen" }],
};

/** The running sync: last round, its error, entries with a conflict copy (T21). */
export async function syncActivity(): Promise<SyncActivity> {
  if (inTauri()) return invoke<SyncActivity>("sync_activity");
  // `sessionStorage["tq-sync-error"] = "unreachable"` shows a failed round in the preview.
  const kind = typeof sessionStorage !== "undefined" ? sessionStorage.getItem("tq-sync-error") : null;
  const error = kind ? { kind: kind as SyncRunProblem, detail: "connection refused (preview)" } : null;
  return { ...previewActivity, error };
}

/** Starts a round now. */
export async function syncNow(): Promise<void> {
  if (inTauri()) return invoke("sync_now");
  previewActivity.last_ok = new Date().toISOString();
}

/** Calls back when a round starts or ends. */
export async function watchSyncActivity(onChange: () => void): Promise<() => void> {
  if (!inTauri()) return () => {};
  return listen("sync-activity", onChange);
}

// --- "Show in Marq" (D65): the description rendered by Marq over its stdin ---

/** Marq 0.18 or later is installed (it offers `--stdin`). The preview pretends it is. */
export async function marqAvailable(): Promise<boolean> {
  return inTauri() ? invoke<boolean>("marq_available") : true;
}

/** Opens the preview of `id`, or closes it when it is open; resolves to whether it is open now. */
export async function marqToggle(id: string, title: string, note: string): Promise<boolean> {
  if (!inTauri()) return (mock.marqOpen = mock.marqOpen === id ? null : id) !== null;
  return invoke<boolean>("marq_toggle", { id, title, note });
}

/** Sends the new description, if the preview of `id` is open. */
export async function marqUpdate(id: string, note: string): Promise<void> {
  if (inTauri()) await invoke("marq_update", { id, note });
}

/** Closes the preview. */
export async function marqClose(): Promise<void> {
  if (inTauri()) await invoke("marq_close");
  else mock.marqOpen = null;
}

/** Calls `onClosed` with the entry when the user closed Marq's window. */
export async function watchMarqClosed(onClosed: (id: string) => void): Promise<() => void> {
  if (!inTauri()) return () => {};
  return listen<string>("marq-closed", (e) => onClosed(e.payload));
}

// --- Spex, the AI of the Spexlets: its window opens on an entry (D74) ---

/** An AI is set up in Spex. The preview pretends it is. */
export async function spexReady(): Promise<boolean> {
  return inTauri() ? invoke<boolean>("spex_ready") : true;
}

export async function spexAbout(kind: "task" | "idea", id: string, title: string): Promise<void> {
  if (inTauri()) await invoke("spex_about", { kind, id, title });
}

// --- About & diagnostics ---

export interface DiagnosticsInfo {
  version: string;
  package: string;
  data_dir: string;
}

export async function diagnosticsInfo(): Promise<DiagnosticsInfo> {
  if (!inTauri()) {
    return { version: "0.9.0", package: "preview", data_dir: "~/.local/share/tasqlet" };
  }
  return invoke<DiagnosticsInfo>("diagnostics_info");
}

export async function diagnosticsReport(): Promise<string> {
  if (!inTauri()) return "Tasqlet 0.9.0 (preview)\n";
  return invoke<string>("diagnostics_report");
}

export async function openDataDir(): Promise<void> {
  if (inTauri()) await invoke("open_data_dir");
}

export async function openIssueTracker(): Promise<void> {
  if (inTauri()) await invoke("open_issue_tracker");
}

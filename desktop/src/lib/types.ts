// Data model as seen by the UI. Mirrors docs/KONZEPT.md 2.2; the Rust types in tasqlet-core
// (plan step 1.1) are the source of truth and serialize to exactly these shapes.

export type State = "idea" | "focus" | "done";
export type ResourceType = "url" | "file" | "mail";

export interface Resource {
  id: string;
  type: ResourceType;
  target: string;
  /** null = smart label */
  label: string | null;
  used_at: string | null;
  /** What the chip shows: the own label or the smart label, computed by the core (snapshot only). */
  shown?: string;
  /** The fixed `Alt+n` digit (order of adding, 1 to 9); the list comes most important first. */
  digit?: number | null;
}

export interface ChecklistItem {
  id: string;
  text: string;
  done: boolean;
}

/** One line of the preview under a title in a list (core: `markdown::PreviewLine`). */
export interface PreviewLine {
  text: string;
  /** Shown with a point: a point of the list, or a bullet of the description. */
  point: boolean;
}

export interface Item {
  id: string;
  title: string;
  state: State;
  active: boolean;
  last_active: boolean;
  order: number;
  note: string;
  checklist: ChecklistItem[];
  resources: Resource[];
  /** only noted, never evaluated (D2) */
  date: string | null;
  tags: string[];
  /** An emoji the title starts with (`title_icon` in the core), shown in the line's badge … */
  icon?: string;
  /** … and the title without it. */
  icon_title?: string;
  created_at: string;
  updated_at: string;
  done_at: string | null;
  /** Marked as waiting (D58): only in focus, never the active task. */
  waiting_since?: string | null;
  /** Set aside from focus with "To ideas" (D58): only an idea. */
  parked_at?: string | null;
  /** First taken into focus (D58): the mark "started". */
  started_at?: string | null;
  /** The title to show, also of an entry without one (snapshot only, INHALT 4.9). */
  shown_title?: string;
  /** Up to two lines of preview: open points of the list, then the description as plain text (snapshot only). */
  preview?: PreviewLine[];
  /** The description holds a conflict copy not merged yet (INHALT 4.8). */
  conflict?: boolean;
}

export interface Snapshot {
  schema: number;
  on_break: boolean;
  items: Item[];
  /** How many tasks were finished today (local day): a confirmation, no goal (D57). */
  done_today?: number;
  /** The data could not be loaded; the app runs read-only. */
  load_error?: LoadError | null;
  /** No tray host was found at startup (GNOME without the AppIndicator extension). */
  tray_missing?: boolean;
}

export interface LoadError {
  message: string;
  /** A previous version exists and can be restored (`restoreBackup`). */
  backup: boolean;
}

/** What the quick entry recognised while typing (core: `quick::QuickEntry`). */
export interface QuickEntry {
  title: string;
  /** Noted date, "YYYY-MM-DD" */
  date: string | null;
  resources: { type: ResourceType; target: string; label: string | null; shown: string }[];
  /** The lines below the first: the description as Markdown, for tasks and ideas alike (docs/INHALT.md 4.4). */
  body: { text: string }[];
}

/** The key the quick entry was saved with (docs/KONZEPT.md 3.1). */
export type CaptureKey = "now" | "focus" | "idea";

/** What was saved, for the feedback line. */
export interface Captured {
  title: string;
  placed: CaptureKey;
  /** Position in the focus list (1-based) for "now" and "focus" */
  position: number | null;
  /** "now": another task was active and moved to #2 */
  replaced: boolean;
}

/** A change to one item (core: `Action`; shell: `act::Act`). */
export type Act =
  | { kind: "start"; id: string }
  | { kind: "finish"; id: string }
  | { kind: "split_rest"; id: string; note: string }
  | { kind: "set_waiting"; id: string; waiting: boolean }
  | { kind: "unpark"; id: string }
  | { kind: "pause" }
  | { kind: "resume" }
  | { kind: "send_to"; id: string; to: "focus" | "idea" }
  | { kind: "to_back"; id: string }
  | { kind: "to_front"; id: string }
  | { kind: "to_next"; id: string }
  | { kind: "move_by"; id: string; delta: number }
  | { kind: "rename"; id: string; title: string }
  | { kind: "set_note"; id: string; note: string }
  | { kind: "add_check"; id: string; text: string }
  | { kind: "toggle_check"; id: string; check: string }
  | { kind: "add_resource"; id: string; target: string }
  | { kind: "brainstorm"; id: string; text: string }
  | { kind: "rename_check"; id: string; check: string; text: string }
  | { kind: "remove_check"; id: string; check: string }
  | { kind: "set_checklist"; id: string; text: string }
  | { kind: "move_check"; id: string; check: string; delta: number }
  | { kind: "move_resource"; id: string; resource: string; delta: number }
  | { kind: "delete"; id: string }
  | { kind: "set_date"; id: string; date: string | null }
  | { kind: "remove_resource"; id: string; resource: string };

/** Which items the search looks at. */
export type SearchScope = "all" | "open" | "done";

/** What the search returns: hits best first, or the recently finished items without a query. */
export interface SearchResult {
  recent: boolean;
  items: Item[];
}

/** How long ago finished items have to be done to be cleared (D78), the longest first. */
export type Age = "year" | "six_months" | "three_months" | "month" | "week";

/** How many finished items are older than `age`. */
export interface OldDone {
  age: Age;
  count: number;
}

export type Language = "auto" | "de" | "en";
export type PopoverPosition = "corner" | "center";
/** How Tasqlet opens, by tray click and key alike (D41). */
export type WindowForm = "popover" | "sidebar";
export type SidebarSide = "auto" | "left" | "right";

export type ToggleKeyProblem = "invalid" | "taken" | "unsupported";

/** What the settings dialog shows (shell: `prefs::get_settings`). */
export interface Settings {
  language: Language;
  popover_position: PopoverPosition;
  window_form: WindowForm;
  sidebar_side: SidebarSide;
  /** Colour theme and style (`@bespex/themes`); missing until the user chooses (plan 2.6). */
  appearance?: unknown;
  autostart: boolean;
  /** No icon position is known (Wayland): the position setting matters. */
  wayland: boolean;
  /** Global key that shows or hides the popover (`Ctrl+Alt+KeyT`), empty for none (D36). */
  toggle_key: string;
  /** Why that key is not held. */
  toggle_key_problem: ToggleKeyProblem | null;
  /** Learned Jira projects with their base URL (D26). */
  jira: { project: string; base: string }[];
}

/** What the AI assistant changed over MCP (plan 2.7, D50), for the feedback with "AI" and "Undo". */
export type AiChange =
  | { kind: "checklist_added"; count: number }
  | { kind: "checklist_removed"; count: number }
  | { kind: "checklist_moved" }
  | { kind: "checklist_reordered" }
  | { kind: "item_checked" }
  | { kind: "item_unchecked" }
  | { kind: "note_appended" }
  | { kind: "resource_added"; label: string }
  | { kind: "item_renamed" }
  | { kind: "task_renamed"; title: string }
  | { kind: "task_added"; title: string; place: "focus" | "idea" }
  | { kind: "steps_added"; title: string; count: number }
  | { kind: "task_deleted"; title: string };

/** A text of the provider list in both languages (Tasqlet-Android A7, A15). */
export interface ProviderText {
  de: string;
  en: string;
}

/** One value the setup asks for; `secret` ones go to the keyring. */
export interface ProviderField {
  key: string;
  label: ProviderText;
  hint?: ProviderText | null;
  secret: boolean;
}

/** A storage provider from the list in the repository `Data` (A25). */
export interface Provider {
  id: string;
  name: string;
  kind: "s3";
  endpoint: { template: string; regions: { id: string; label: string }[]; signing_region?: string | null };
  addressing: Addressing;
  fields: ProviderField[];
  links: { signup: string; docs?: string | null };
  steps: { de: string[]; en: string[] };
  pricing: ProviderText;
  notes?: ProviderText | null;
  tested: boolean;
  checked: string;
}

export type Addressing = "path" | "virtual";

/** The provider list and which copy it is: fetched now, cached, or shipped with the app. */
export interface ProviderList {
  source: "fresh" | "cache" | "bundled";
  updated: string;
  providers: Provider[];
}

/** The endpoint of a provider for the chosen region, shown for confirmation (A7). */
export interface ResolvedEndpoint {
  endpoint: string;
  region: string;
  addressing: Addressing;
}

/** Where the vault lives; no secrets (those are in the keyring). */
export type SyncStorage =
  | { kind: "folder"; path: string }
  | {
      kind: "s3";
      provider: string;
      endpoint: string;
      region: string;
      addressing: Addressing;
      bucket: string;
      prefix: string;
      access_key_id: string;
    };

/** The sync set up on this device. */
export interface SyncSetup {
  device: string;
  storage: SyncStorage;
}

/** The step of the connection test that failed (A24); `connect`: the storage could not even be built. */
export type SyncStep = "connect" | "write" | "read" | "list" | "delete";

/** What kind of failure, sorted by what the user can do (A24). */
export type SyncProblem =
  "unreachable" | "unauthorized" | "forbidden" | "not_found" | "clock_skew" | "unavailable" | "inconsistent" | "other";

/** Why the last sync round failed: the kinds of the connection test (A24), and those only a round
 *  meets: the keyring, a key that does not open the vault, no vault, unexpected data, local files. */
export type SyncRunProblem = SyncProblem | "keyring" | "wrong_key" | "no_vault" | "unexpected" | "files";

/** The running sync (T21): round running, last success, last error, open entries with a conflict copy. */
export interface SyncActivity {
  running: boolean;
  last_ok: string | null;
  error: { kind: SyncRunProblem; detail: string } | null;
  conflicts: { id: string; title: string }[];
}

/** Result of the connection test; on success whether the storage holds a vault already. */
export type SyncTest = { ok: true; vault: boolean } | { ok: false; step: SyncStep; kind: SyncProblem; detail: string };

// How the lists and the workspace look, as the user left them (D64): density of the lists, the outline switch,
// list or Markdown per entry. Kept in the webview's storage: a matter of the view, not of the data.

export type Density = "compact" | "normal" | "full";

/** Lines of preview per density (INHALT 4.11): only the title, one line, two lines. */
export const previewCount: Record<Density, number> = { compact: 0, normal: 1, full: 2 };

const KEY = "tasqlet.view";

function load(): { density: Density; outline: boolean | null } {
  try {
    const v = JSON.parse(localStorage.getItem(KEY) ?? "{}");
    return {
      density: v.density in previewCount ? v.density : "normal",
      outline: typeof v.outline === "boolean" ? v.outline : null,
    };
  } catch {
    return { density: "normal", outline: null };
  }
}

export const view = $state(load());

/** Store the choice; call after changing `view`. */
export function keepView() {
  try {
    localStorage.setItem(KEY, JSON.stringify(view));
  } catch {
    // no storage (tests): the choice lasts until the window closes
  }
}

/** List or Markdown, per entry, for this session (INHALT 3.3). */
export const listMode = $state<Record<string, "list" | "md">>({});

const HINTS = "tasqlet.hints";

/** One-time hints the user has confirmed (INHALT 4.8: conflict copy; T75: welcome; tray fallback). Per device, like the view. */
export const hints = $state<{ conflict: boolean; welcome: boolean; tray: boolean }>(
  (() => {
    try {
      const saved = JSON.parse(localStorage.getItem(HINTS) ?? "{}");
      return { conflict: !!saved.conflict, welcome: !!saved.welcome, tray: !!saved.tray };
    } catch {
      return { conflict: false, welcome: false, tray: false };
    }
  })(),
);

export function confirmHint(name: keyof typeof hints) {
  hints[name] = true;
  try {
    localStorage.setItem(HINTS, JSON.stringify(hints));
  } catch {
    // no storage (tests): the hint comes back next time
  }
}

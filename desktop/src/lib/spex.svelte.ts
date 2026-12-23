// The glasses (D74): whether Spex has an AI, asked at the start and each time the popover opens, and the way there.
import { spexAbout, spexReady, watchShown } from "./backend";
import { t } from "./i18n";
import { showToast } from "./toast.svelte";
import type { Item } from "./types";

export const spex = $state({ ready: false });

const look = () =>
  void spexReady()
    .then((ready) => (spex.ready = ready))
    .catch(() => (spex.ready = false));

let started = false;
export function startSpex() {
  if (started) return;
  started = true;
  look();
  void watchShown(look);
}

/** Open the window of Spex on this entry. */
export async function askSpex(item: Item) {
  try {
    await spexAbout(item.state === "idea" ? "idea" : "task", item.id, item.shown_title || item.title || t("Untitled"));
  } catch {
    showToast({ text: t("Spex does not answer.") });
  }
}

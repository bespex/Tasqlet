// "Show in Marq" (D65): whether Marq can show a preview, asked once per start, and which entry it shows.
import { marqAvailable, marqClose, marqToggle, marqUpdate, watchMarqClosed } from "./backend";

export const marq = $state<{ available: boolean; open: string | null }>({ available: false, open: null });

let started = false;
/** Ask once whether Marq is there, and listen for its window being closed by hand. */
export function startMarq() {
  if (started) return;
  started = true;
  void marqAvailable()
    .then((ok) => (marq.available = ok))
    .catch(() => (marq.available = false));
  void watchMarqClosed((id) => {
    if (marq.open === id) marq.open = null;
  });
}

export async function toggleMarq(id: string, title: string, note: string) {
  marq.open = (await marqToggle(id, title, note)) ? id : null;
}

export function updateMarq(id: string, note: string) {
  if (marq.open === id) void marqUpdate(id, note);
}

/** The entry closed or another opened: its preview goes. */
export function closeMarq(id: string) {
  if (marq.open !== id) return;
  marq.open = null;
  void marqClose();
}

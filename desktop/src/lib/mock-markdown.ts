// Only for the browser preview and tests: a simplified copy of `crates/tasqlet-core/src/markdown.rs`, so the mock
// shows titles and previews and keeps step ids like the app. The app never uses this; the core decides.
import type { ChecklistItem, Item, PreviewLine } from "./types";

function stripMarker(l: string): string {
  let m = l.match(/^[-*+•](\s+|$)/);
  if (m) return l.slice(m[0].length);
  m = l.match(/^\d+[.)](\s+|$)/);
  return m ? l.slice(m[0].length) : l;
}

function stripBox(l: string): { done: boolean; rest: string } | null {
  const m = l.match(/^\[( |x|X)?\](\s+|$)/);
  if (m) return { done: m[1] === "x" || m[1] === "X", rest: l.slice(m[0].length) };
  const g = l.match(/^([☐□]|[☑☒✓✔])/u);
  return g ? { done: !/[☐□]/u.test(g[1]), rest: l.slice(g[0].length) } : null;
}

export function parseList(text: string): { text: string; done: boolean }[] {
  return text
    .split("\n")
    .map((raw) => {
      let r = stripMarker(raw.trim());
      let done = false;
      const b = stripBox(r);
      if (b) [done, r] = [b.done, b.rest];
      return { text: r.trim(), done };
    })
    .filter((l) => l.text);
}

function similarity(a: string, b: string): number {
  [a, b] = [a.toLowerCase(), b.toLowerCase()];
  if (a === b) return 1;
  const [s, l] = a.length <= b.length ? [a, b] : [b, a];
  if ([...s].length >= 3 && l.includes(s)) return 0.8;
  const pairs = (x: string) => {
    const c = [...x];
    return c.slice(1).map((_, i) => c[i] + c[i + 1]);
  };
  const pa = pairs(a);
  const pb = pairs(b);
  if (!pa.length || !pb.length) return 0;
  const total = pa.length + pb.length;
  let hits = 0;
  for (const p of pa) {
    const i = pb.indexOf(p);
    if (i >= 0) {
      pb.splice(i, 1);
      hits++;
    }
  }
  return (2 * hits) / total;
}

/** Lines onto the existing steps: same text, then similar at the same place, then similar anywhere. */
export function matchChecklist(
  existing: ChecklistItem[],
  lines: { text: string; done: boolean }[],
  newId: () => string,
): ChecklistItem[] {
  const taken: (number | null)[] = lines.map(() => null);
  const used = existing.map(() => false);
  const take = (n: number, e: number) => {
    used[e] = true;
    taken[n] = e;
  };
  lines.forEach((l, n) => {
    const e = existing.findIndex((x, i) => !used[i] && x.text === l.text);
    if (e >= 0) take(n, e);
  });
  lines.forEach((l, n) => {
    if (taken[n] === null && n < existing.length && !used[n] && similarity(existing[n].text, l.text) >= 0.4) take(n, n);
  });
  lines.forEach((l, n) => {
    if (taken[n] !== null) return;
    let best = -1;
    let score = 0.7;
    existing.forEach((x, i) => {
      const s = used[i] ? 0 : similarity(x.text, l.text);
      if (s >= score) [best, score] = [i, s];
    });
    if (best >= 0) take(n, best);
  });
  return lines.map((l, n) => ({
    id: taken[n] !== null ? existing[taken[n]!].id : newId(),
    text: l.text,
    done: l.done,
  }));
}

/** A line of Markdown as plain text. */
export function plain(line: string): string {
  let s = line.trim();
  if (/^(```|~~~)/.test(s) || /^([-*_])(\s*\1){2,}\s*$/.test(s)) return "";
  for (;;) {
    const before = s;
    s = stripMarker(s.replace(/^#+\s*/, "").replace(/^>\s*/, ""));
    const b = stripBox(s);
    if (b) s = b.rest.trimStart();
    if (s === before) break;
  }
  return s
    .replace(/!?\[([^\]]*)\]\([^)]*\)/g, "$1")
    .replace(/[`~]|\*\*|__/g, "")
    .replace(/(^|[^\p{L}\p{N}])[*_]|[*_](?=$|[^\p{L}\p{N}])/gu, "$1")
    .trim();
}

export function shownTitle(item: Pick<Item, "title" | "note" | "checklist">): string {
  if (item.title.trim()) return item.title;
  const fromNote = item.note.split("\n").map(plain).find(Boolean);
  return fromNote ?? item.checklist.map((c) => plain(c.text)).find(Boolean) ?? "";
}

/** Up to `max` lines: the open points of the list, then the description without Markdown. */
export function previewLines(item: Pick<Item, "title" | "note" | "checklist">, max = 2): PreviewLine[] {
  const out: PreviewLine[] = item.checklist.filter((c) => !c.done).map((c) => ({ text: plain(c.text), point: true }));
  let skip = !item.title.trim();
  for (const raw of item.note.split("\n")) {
    const text = plain(raw);
    if (!text) continue;
    if (skip) {
      skip = false;
      continue;
    }
    out.push({ text, point: stripMarker(raw.trim()) !== raw.trim() });
  }
  return out.slice(0, max);
}

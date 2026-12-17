// Helpers of the description editor (docs/INHALT.md 3.3, D64): Markdown stays text, the editor only colours it
// quietly and helps with lists. Pure functions, so they are tested without a browser.

const esc = (s: string) => s.replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]!);
const mark = (s: string) => `<span class="mk">${esc(s)}</span>`;

/** Inline Markdown with its marks kept and dimmed; the text content stays exactly the input. */
export function inlineHtml(s: string): string {
  const re =
    /(\*\*[^*\n]+\*\*|__[^_\n]+__|`[^`\n]+`|!?\[[^\]\n]*\]\([^)\n]*\)|(?<![\p{L}\p{N}*])\*[^*\s][^*\n]*\*(?![\p{L}\p{N}*])|(?<![\p{L}\p{N}_])_[^_\s][^_\n]*_(?![\p{L}\p{N}_])|~~[^~\n]+~~)/gu;
  let out = "";
  let last = 0;
  for (const m of s.matchAll(re)) {
    const t = m[0];
    out += esc(s.slice(last, m.index));
    let k: RegExpMatchArray | null;
    if (t.startsWith("**") || t.startsWith("__"))
      out += `${mark(t.slice(0, 2))}<b>${esc(t.slice(2, -2))}</b>${mark(t.slice(-2))}`;
    else if (t.startsWith("~~")) out += `${mark("~~")}<s>${esc(t.slice(2, -2))}</s>${mark("~~")}`;
    else if (t[0] === "`") out += `${mark("`")}<code>${esc(t.slice(1, -1))}</code>${mark("`")}`;
    else if ((k = t.match(/^(!?\[)([^\]]*)(\]\([^)]*\))$/)))
      out += `${mark(k[1])}<span class="lt">${esc(k[2])}</span>${mark(k[3])}`;
    else out += `${mark(t[0])}<i>${esc(t.slice(1, -1))}</i>${mark(t.slice(-1))}`;
    last = m.index! + t.length;
  }
  return out + esc(s.slice(last));
}

export interface HtmlLine {
  /** h1, h2, h3, li, q, fence, code, hr, tbl or "" */
  cls: string;
  html: string;
}

/** Every line of the description as HTML with a class for its kind. */
export function highlight(text: string): HtmlLine[] {
  let fence = false;
  return text.split("\n").map((line) => {
    let m: RegExpMatchArray | null;
    if (/^\s*(```|~~~)/.test(line)) {
      fence = !fence;
      return { cls: "fence", html: mark(line) };
    }
    if (fence) return { cls: "code", html: esc(line) };
    if ((m = line.match(/^(#{1,6})(\s+)(.*)$/)))
      return { cls: `h${Math.min(m[1].length, 3)}`, html: mark(m[1] + m[2]) + inlineHtml(m[3]) };
    if (/^\s*([-*_])(\s*\1){2,}\s*$/.test(line)) return { cls: "hr", html: mark(line) };
    if ((m = line.match(/^(\s*)([-*+]|\d+[.)])(\s+)(\[[ xX]\]\s+)?(.*)$/)))
      return { cls: "li", html: esc(m[1]) + mark(m[2] + m[3] + (m[4] ?? "")) + inlineHtml(m[5]) };
    if ((m = line.match(/^(>\s?)(.*)$/))) return { cls: "q", html: mark(m[1]) + inlineHtml(m[2]) };
    if (/^\s*\|/.test(line)) return { cls: "tbl", html: esc(line).replace(/\|/g, mark("|")) };
    return { cls: "", html: inlineHtml(line) };
  });
}

const LIST = /^(\s*)([-*+]|(\d+)([.)]))(\s+)(\[[ xX]\]\s+)?/;

/**
 * Enter at `col` of `line`: the two lines it becomes and the column of the cursor in the second. A list goes on
 * in its level and kind (a number counts up, a box stays a box, a quote stays a quote); on an empty point the
 * list ends there, or goes out one level.
 */
export function enter(line: string, col: number): { lines: string[]; col: number } {
  const left = line.slice(0, col);
  const right = line.slice(col);
  const m = left.match(LIST);
  const q = left.match(/^>\s?/);
  if (m || q) {
    const pre = m ? m[0] : q![0];
    if (!left.slice(pre.length).trim() && !right.trim()) {
      const indent = m ? m[1] : "";
      const out = indent.length >= 2 ? indent.slice(2) + pre.slice(indent.length) : "";
      return { lines: [out], col: out.length };
    }
    const next = m ? m[1] + (m[3] ? `${+m[3] + 1}${m[4]}` : m[2]) + " " + (m[6] ? "[ ] " : "") : pre;
    return { lines: [left, next + right], col: next.length };
  }
  return { lines: [left, right], col: 0 };
}

/** Tab and Shift+Tab: the line two spaces in or out, and how far the cursor moves. */
export function indent(line: string, out: boolean): { line: string; shift: number } {
  if (!out) return { line: "  " + line, shift: 2 };
  const n = line.match(/^ {1,2}/)?.[0].length ?? 0;
  return { line: line.slice(n), shift: -n };
}

/** Structured text from a mail or chat as Markdown lists: bullets, boxes, letters, indentation by width. */
export function toMarkdownList(text: string): string {
  const lines = text.replace(/\r/g, "").split("\n");
  const width = (l: string) => l.replace(/\t/g, "    ").match(/^ */)![0].length;
  const widths = [...new Set(lines.filter((l) => l.trim()).map(width))].sort((a, b) => a - b);
  return lines
    .map((raw) => {
      const l = raw.trim();
      if (!l) return "";
      const ind = "  ".repeat(Math.min(3, widths.indexOf(width(raw))));
      let m: RegExpMatchArray | null;
      if ((m = l.match(/^[☐□○]\s*(.*)$/u))) return `${ind}- [ ] ${m[1]}`;
      if ((m = l.match(/^[☑☒✓✔]\s*(.*)$/u))) return `${ind}- [x] ${m[1]}`;
      if ((m = l.match(/^[•◦▪–·]\s*(.*)$/u))) return `${ind}- ${m[1]}`;
      if ((m = l.match(/^[a-zA-Z][.)]\s+(.*)$/))) return `${ind}- ${m[1]}`;
      return ind + l;
    })
    .join("\n");
}

export interface Heading {
  line: number;
  level: number;
  text: string;
}

/** The headings `#` to `###` of the description, outside code blocks, for the outline. */
export function headings(text: string): Heading[] {
  let fence = false;
  const out: Heading[] = [];
  text.split("\n").forEach((l, line) => {
    if (/^\s*(```|~~~)/.test(l)) fence = !fence;
    const m = !fence && l.match(/^(#{1,3})\s+(.*)$/);
    if (m) {
      const text = m[2].replace(/[*_`~]/g, "").trim();
      if (text) out.push({ line, level: m[1].length, text });
    }
  });
  return out;
}

/** The outline shows by itself from three headings; the user's switch overrides that (null: not set). */
export const outlineShown = (count: number, switched: boolean | null): boolean => count > 0 && (switched ?? count >= 3);

/** What `/` at the start of an empty line offers: only what writes Markdown (INHALT 5). */
export interface SlashItem {
  key: string;
  icon: string;
  label: string;
  insert: string;
  /** Where the cursor goes, as [line, column] within `insert`; else its end. */
  at?: [number, number];
}

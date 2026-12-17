<script lang="ts">
  // The description as Markdown (docs/INHALT.md 3.3, D64): the text stays text, the editor dims the marks and
  // sizes the headings a little. Enter goes on with a list, Tab moves a line in, `/` on an empty line offers
  // what writes Markdown, pasted lists become Markdown lists. One line is one <div>; after every change the
  // lines are drawn anew from the text and the cursor is put back by line and column.
  import { onMount, untrack } from "svelte";
  import { t } from "../i18n";
  import { enter, highlight, indent, toMarkdownList, type SlashItem } from "../mdedit";

  let {
    value,
    placeholder = "",
    onchange,
    oncaret,
    onfocus,
  }: {
    value: string;
    placeholder?: string;
    /** The text after each change. */
    onchange: (text: string) => void;
    /** The line of the cursor, or null when the editor lost it. */
    oncaret?: (line: number | null) => void;
    onfocus?: (focused: boolean) => void;
  } = $props();

  let el = $state<HTMLDivElement>();
  let text = untrack(() => value);
  let empty = $state(!untrack(() => value));

  type Caret = { line: number; col: number };

  function draw(caret: Caret | null) {
    if (!el) return;
    el.innerHTML = highlight(text)
      .map((l) => `<div class="ln ${l.cls}">${l.html || "<br>"}</div>`)
      .join("");
    empty = !text;
    if (caret) place(caret);
  }

  /** Text from the outside (another device, the assistant): draw it, keep the cursor where it was. */
  $effect(() => {
    const incoming = value;
    untrack(() => {
      if (incoming === text) return;
      const c = caret();
      text = incoming;
      draw(c);
    });
  });
  onMount(() => draw(null));

  function readLines(node: Node): string[] {
    const out: string[] = [];
    for (const n of node.childNodes) {
      if (n.nodeType === Node.TEXT_NODE) out.push(n.textContent ?? "");
      else if (n.nodeName === "BR") out.push("");
      else if ([...n.childNodes].some((c) => c.nodeName === "DIV")) out.push(...readLines(n));
      else out.push(n.textContent ?? "");
    }
    return out.map((l) => l.replace(/\u00a0/g, " "));
  }

  function caret(): Caret | null {
    const sel = getSelection();
    if (!el || !sel?.rangeCount) return null;
    const r = sel.getRangeAt(0);
    if (!el.contains(r.startContainer)) return null;
    if (r.startContainer === el) return { line: Math.min(r.startOffset, el.childNodes.length - 1), col: 0 };
    let top: Node = r.startContainer;
    while (top.parentNode !== el) top = top.parentNode!;
    const span = document.createRange();
    span.selectNodeContents(top);
    span.setEnd(r.startContainer, r.startOffset);
    return { line: [...el.childNodes].indexOf(top as ChildNode), col: span.toString().length };
  }

  function place({ line, col }: Caret) {
    if (!el) return;
    const div = el.childNodes[Math.max(0, Math.min(line, el.childNodes.length - 1))];
    if (!div) return;
    const walk = document.createTreeWalker(div, NodeFilter.SHOW_TEXT);
    const r = document.createRange();
    let left = col;
    let n: Node | null;
    while ((n = walk.nextNode())) {
      const len = (n as Text).length;
      if (left <= len) {
        r.setStart(n, left);
        break;
      }
      left -= len;
    }
    if (!n) {
      r.selectNodeContents(div);
      r.collapse(false);
    }
    r.collapse(true);
    const sel = getSelection()!;
    sel.removeAllRanges();
    sel.addRange(r);
  }

  // --- undo of its own: drawing anew empties the browser's ---
  let past: { text: string; caret: Caret | null }[] = [];
  let future: { text: string; caret: Caret | null }[] = [];
  let lastKeep = 0;
  function keep(force = false) {
    const now = Date.now();
    if (force || now - lastKeep > 1200) past.push({ text, caret: caret() });
    if (past.length > 200) past.shift();
    future = [];
    lastKeep = now;
  }
  function restore(from: typeof past, to: typeof past) {
    const s = from.pop();
    if (!s) return;
    to.push({ text, caret: caret() });
    text = s.text;
    draw(s.caret);
    onchange(text);
  }

  function commit(lines: string[], c: Caret | null) {
    text = lines.join("\n");
    draw(c);
    onchange(text);
    oncaret?.(c?.line ?? null);
  }

  let composing = false;
  function oninput() {
    if (composing || !el) return;
    keep();
    const c = caret();
    const lines = readLines(el);
    commit(lines, c);
    const line = c ? lines[c.line] : "";
    const q = c && line.match(/^\/(\p{L}*)$/u);
    if (q && c.col === line.length) openSlash(c.line, q[1]);
    else slash = null;
  }

  function lines(): string[] {
    return text.split("\n");
  }

  function onkeydown(e: KeyboardEvent) {
    if (slash && slashKey(e)) return;
    if ((e.ctrlKey || e.metaKey) && !e.altKey && e.key.toLowerCase() === "z") {
      e.preventDefault();
      e.stopPropagation();
      if (e.shiftKey) restore(future, past);
      else restore(past, future);
      return;
    }
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "y") {
      e.preventDefault();
      e.stopPropagation();
      restore(future, past);
      return;
    }
    if (e.key === "Enter" && !e.ctrlKey && !e.altKey && !e.isComposing) {
      e.preventDefault();
      if (!getSelection()?.isCollapsed) document.execCommand("delete");
      keep(true);
      const all = el ? readLines(el) : lines();
      const c = caret() ?? { line: all.length - 1, col: all.at(-1)?.length ?? 0 };
      const step = e.shiftKey
        ? { lines: [all[c.line].slice(0, c.col), all[c.line].slice(c.col)], col: 0 }
        : enter(all[c.line] ?? "", c.col);
      all.splice(c.line, 1, ...step.lines);
      commit(all, { line: c.line + step.lines.length - 1, col: step.col });
      return;
    }
    if (e.key === "Tab" && !e.ctrlKey && !e.altKey) {
      e.preventDefault();
      const c = caret();
      if (!c) return;
      keep(true);
      const all = lines();
      const r = indent(all[c.line], e.shiftKey);
      all[c.line] = r.line;
      commit(all, { line: c.line, col: Math.max(0, c.col + r.shift) });
    }
  }

  function onpaste(e: ClipboardEvent) {
    e.preventDefault();
    const pasted = e.clipboardData?.getData("text/plain") ?? "";
    if (!pasted) return;
    keep(true);
    if (!getSelection()?.isCollapsed) document.execCommand("delete");
    const all = el ? readLines(el) : lines();
    const c = caret() ?? { line: 0, col: 0 };
    const add = toMarkdownList(pasted).split("\n");
    const line = all[c.line] ?? "";
    const ins = [...add];
    ins[0] = line.slice(0, c.col) + ins[0];
    const col = ins[ins.length - 1].length;
    ins[ins.length - 1] += line.slice(c.col);
    all.splice(c.line, 1, ...ins);
    commit(all, { line: c.line + add.length - 1, col });
  }

  // --- the `/` menu ---
  const items = (): SlashItem[] => [
    { key: "h1", icon: "#", label: t("Heading"), insert: "# " },
    { key: "h2", icon: "##", label: t("Subheading"), insert: "## " },
    { key: "ul", icon: "-", label: t("Bulleted list"), insert: "- " },
    { key: "ol", icon: "1.", label: t("Numbered list"), insert: "1. " },
    { key: "q", icon: ">", label: t("Quote"), insert: "> " },
    { key: "code", icon: "```", label: t("Code"), insert: "```\n\n```", at: [1, 0] },
    { key: "link", icon: "[]", label: t("Link"), insert: "[](https://)", at: [0, 1] },
    { key: "table", icon: "|", label: t("Table"), insert: "|  |  |\n|---|---|\n|  |  |", at: [0, 2] },
    { key: "hr", icon: "—", label: t("Divider"), insert: "---\n", at: [1, 0] },
  ];
  let slash = $state<{ line: number; options: SlashItem[]; at: number; top: number; left: number } | null>(null);
  function openSlash(line: number, query: string) {
    const q = query.toLowerCase();
    const options = items().filter((o) => o.label.toLowerCase().includes(q));
    const div = el?.childNodes[line] as HTMLElement | undefined;
    if (!div || !el) return;
    const box = el.getBoundingClientRect();
    const r = div.getBoundingClientRect();
    slash = {
      line,
      options,
      at: Math.min(slash?.at ?? 0, Math.max(0, options.length - 1)),
      top: r.bottom - box.top + 4,
      left: r.left - box.left,
    };
  }
  function slashKey(e: KeyboardEvent): boolean {
    if (!slash) return false;
    const n = slash.options.length;
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      if (n) slash.at = (slash.at + (e.key === "ArrowDown" ? 1 : -1) + n) % n;
      return true;
    }
    if ((e.key === "Enter" || e.key === "Tab") && n) {
      e.preventDefault();
      pick(slash.at);
      return true;
    }
    if (e.key === "Escape") {
      e.preventDefault();
      e.stopPropagation();
      slash = null;
      return true;
    }
    return false;
  }
  function pick(i: number) {
    if (!slash) return;
    const o = slash.options[i];
    const line = slash.line;
    slash = null;
    keep(true);
    const all = lines();
    const ins = o.insert.split("\n");
    all.splice(line, 1, ...ins);
    const [dl, dc] = o.at ?? [ins.length - 1, ins.at(-1)!.length];
    el?.focus();
    commit(all, { line: line + dl, col: dc });
  }

  /** Put the cursor at the end of `line` and bring it into view (the outline). */
  export function jump(line: number) {
    if (!el) return;
    el.focus();
    const div = el.childNodes[line] as HTMLElement | undefined;
    div?.scrollIntoView({ block: "start", behavior: "smooth" });
    place({ line, col: lines()[line]?.length ?? 0 });
    oncaret?.(line);
  }

  onMount(() => {
    const report = () => {
      if (document.activeElement === el) oncaret?.(caret()?.line ?? null);
    };
    document.addEventListener("selectionchange", report);
    return () => document.removeEventListener("selectionchange", report);
  });
</script>

<div class="wrap">
  <div
    bind:this={el}
    class="md"
    class:empty
    contenteditable="true"
    spellcheck="false"
    role="textbox"
    tabindex="0"
    aria-multiline="true"
    aria-label={t("Description")}
    data-ph={placeholder}
    {oninput}
    {onkeydown}
    {onpaste}
    oncompositionstart={() => (composing = true)}
    oncompositionend={() => {
      composing = false;
      oninput();
    }}
    onfocus={() => onfocus?.(true)}
    onblur={() => {
      slash = null;
      onfocus?.(false);
      oncaret?.(null);
    }}
  ></div>
  {#if slash}
    <div class="menu" role="listbox" style="top:{slash.top}px;left:{slash.left}px">
      {#each slash.options as o, i (o.key)}
        <button
          role="option"
          aria-selected={i === slash.at}
          class:on={i === slash.at}
          onmousedown={(e) => {
            e.preventDefault();
            pick(i);
          }}
        >
          <span class="ic">{o.icon}</span>{o.label}
        </button>
      {:else}
        <div class="none">{t("Nothing fits")}</div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .wrap {
    position: relative;
  }
  .md {
    outline: 0;
    min-height: 96px;
    padding: 10px 14px 12px;
    font-size: 14.5px;
    line-height: 1.65;
    color: var(--sx-ink);
    white-space: pre-wrap;
    word-break: break-word;
    caret-color: var(--sx-accent);
  }
  .md.empty::before {
    content: attr(data-ph);
    position: absolute;
    left: 14px;
    top: 10px;
    color: var(--sx-ink-3);
    pointer-events: none;
  }
  .md :global(.ln) {
    min-height: 1.65em;
  }
  .md :global(.mk) {
    color: var(--sx-ink-3);
  }
  .md :global(.h1) {
    font-size: 16.5px;
    font-weight: 600;
    margin-top: 6px;
  }
  .md :global(.h2) {
    font-size: 15px;
    font-weight: 600;
    margin-top: 4px;
  }
  .md :global(.h3) {
    font-weight: 600;
    color: var(--sx-ink-2);
  }
  .md :global(.q) {
    color: var(--sx-ink-2);
    font-style: italic;
  }
  .md :global(.code),
  .md :global(.fence),
  .md :global(code) {
    font-family: "JetBrains Mono", "Noto Sans Mono", monospace;
    font-size: 12.5px;
    background: var(--sx-accent-soft);
  }
  .md :global(.lt) {
    color: var(--sx-accent-ink);
  }
  .menu {
    position: absolute;
    z-index: 20;
    min-width: 210px;
    padding: 4px;
    background: var(--sx-surface);
    border: 1px solid var(--sx-line-strong);
    border-radius: var(--sx-radius-l);
    box-shadow: 0 12px 30px rgb(0 0 0 / 0.3);
    font-size: 13px;
  }
  .menu button {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    border: 0;
    background: none;
    color: var(--sx-ink);
    font: inherit;
    text-align: left;
    padding: 5px 10px;
    border-radius: var(--sx-radius-m);
  }
  .menu button.on,
  .menu button:hover {
    background: var(--sx-hover);
  }
  .ic {
    width: 22px;
    text-align: center;
    color: var(--sx-ink-3);
    font-family: "JetBrains Mono", "Noto Sans Mono", monospace;
    font-size: 12px;
  }
  .none {
    padding: 5px 10px;
    color: var(--sx-ink-3);
  }
</style>

<script lang="ts">
  // The list of an entry (docs/INHALT.md 3.1, 3.3, D64): a checklist with boxes for a task, bullet points for an
  // idea, stored alike. As a list: tick, rename, Enter for the next point, Alt+↑/↓ or the grip to sort. As
  // Markdown: one text; on leaving it the core matches the lines to the steps (`set_checklist`), so ids, ticks
  // and the sync per step survive.
  import { tick } from "svelte";
  import { Check, Copy, GripVertical, Plus, X } from "@lucide/svelte";
  import { t } from "../i18n";
  import { lineMark, listKind, listToText } from "../markdown";
  import { dropIndex, moveDelta } from "../queue";
  import { showToast } from "../toast.svelte";
  import { listMode } from "../view.svelte";
  import type { Act, Item } from "../types";

  let {
    item,
    run,
    compact = false,
    onhint,
  }: {
    item: Item;
    run: (change: Act, message?: string) => Promise<boolean>;
    /** The card in the popover: no copying, no grips. */
    compact?: boolean;
    /** Which hint the status bar shows while the cursor is here. */
    onhint?: (hint: "list" | "md" | null) => void;
  } = $props();

  const kind = $derived(listKind(item));
  const mode = $derived(listMode[item.id] ?? "list");
  const done = $derived(item.checklist.filter((c) => c.done).length);
  const count = $derived(
    kind === "task" ? (item.checklist.length ? `${done}/${item.checklist.length}` : "") : item.checklist.length || "",
  );

  // --- as Markdown ---
  let text = $state("");
  let area = $state<HTMLTextAreaElement>();
  /** Fill the text when switching to Markdown, and again when the list changed elsewhere while not typing. */
  $effect(() => {
    const fresh = listToText(item.checklist, kind);
    if (mode === "md" && document.activeElement !== area) text = fresh;
  });
  async function save(): Promise<void> {
    if (text.trim() === listToText(item.checklist, kind).trim()) return;
    await run({ kind: "set_checklist", id: item.id, text }, t("List saved"));
  }
  async function switchTo(to: "list" | "md") {
    if (to === mode) return;
    if (mode === "md") await save();
    else text = listToText(item.checklist, kind);
    listMode[item.id] = to;
    if (to === "md") {
      await tick();
      area?.focus();
      area?.setSelectionRange(text.length, text.length);
    }
  }
  function grow() {
    if (!area) return;
    area.style.height = "auto";
    area.style.height = `${area.scrollHeight + 2}px`;
  }
  $effect(() => {
    void text;
    void mode;
    void tick().then(grow);
  });
  function lineAt(v: string, at: number) {
    const start = v.lastIndexOf("\n", at - 1) + 1;
    return { start, line: v.slice(start, at) };
  }
  function mdKey(e: KeyboardEvent) {
    if (e.key === "Escape") {
      e.stopPropagation();
      area?.blur();
      return;
    }
    if (e.key !== "Enter" || e.isComposing || e.ctrlKey || e.altKey || !area) return;
    e.preventDefault();
    const v = area.value;
    const at = area.selectionStart;
    const { start, line } = lineAt(v, at);
    const mk = lineMark(kind);
    if (/^(\[\]|\[x\]|- \[x\]|-)?\s*$/i.test(line) && line.trim()) {
      // Enter on an empty point: the point goes, the list ends here.
      text = v.slice(0, start) + v.slice(at);
      void tick().then(() => area?.setSelectionRange(start, start));
      return;
    }
    text = `${v.slice(0, at)}\n${mk}${v.slice(area.selectionEnd)}`;
    const to = at + 1 + mk.length;
    void tick().then(() => area?.setSelectionRange(to, to));
  }
  function mdInput() {
    if (kind !== "task" || !area) return;
    // A bullet typed out of habit becomes a box: `- ` and `* ` at the start of a line, also after the box.
    const at = area.selectionStart;
    const { start, line } = lineAt(area.value, at);
    if (/^(\[\] )?[-*+] $/.test(line)) {
      text = `${area.value.slice(0, start)}[] ${area.value.slice(at)}`;
      void tick().then(() => area?.setSelectionRange(start + 3, start + 3));
    }
  }

  // --- as a list ---
  let edits = $state<Record<string, string>>({});
  let rows = $state<HTMLElement>();
  let addText = $state("");
  let focusAt: number | null = null;
  /** After a change from Enter or ⌫ the new list arrives with the next snapshot; then the cursor goes there. */
  $effect(() => {
    void item.checklist;
    if (focusAt === null) return;
    const at = focusAt;
    void tick().then(() => {
      const inputs = rows?.querySelectorAll<HTMLInputElement>("input.text");
      const target = inputs?.[Math.min(at, (inputs?.length ?? 1) - 1)];
      if (target) {
        focusAt = null;
        target.focus();
        target.setSelectionRange(0, 0);
      }
    });
  });
  async function rename(id: string, original: string) {
    const v = edits[id];
    delete edits[id];
    if (v === undefined || v.trim() === original || !v.trim()) return;
    await run({ kind: "rename_check", id: item.id, check: id, text: v });
  }
  async function rowKey(e: KeyboardEvent, i: number) {
    const input = e.currentTarget as HTMLInputElement;
    const step = item.checklist[i];
    if (e.altKey && (e.key === "ArrowUp" || e.key === "ArrowDown")) {
      e.preventDefault();
      await rename(step.id, step.text);
      if (await run({ kind: "move_check", id: item.id, check: step.id, delta: e.key === "ArrowUp" ? -1 : 1 }))
        focusAt = Math.max(0, Math.min(item.checklist.length - 1, i + (e.key === "ArrowUp" ? -1 : 1)));
      return;
    }
    if (e.key === "Enter" && !e.isComposing) {
      e.preventDefault();
      // Split at the cursor: the rest becomes the next point, as one change that keeps every id.
      // With nothing behind the cursor the next point is typed in the field below (no empty points).
      const v = edits[step.id] ?? step.text;
      const at = input.selectionStart ?? v.length;
      const rest = v.slice(0, at).trim() ? v.slice(at).trim() : "";
      if (!rest) {
        await rename(step.id, step.text);
        addField?.focus();
        return;
      }
      delete edits[step.id];
      const list = item.checklist.map((c) => ({ text: c.text, done: c.done }));
      list[i] = { text: v.slice(0, at).trim(), done: step.done };
      list.splice(i + 1, 0, { text: rest, done: false });
      focusAt = i + 1;
      await run({ kind: "set_checklist", id: item.id, text: listToText(list, kind) });
      return;
    }
    if (e.key === "Backspace" && !input.value) {
      e.preventDefault();
      delete edits[step.id];
      focusAt = Math.max(0, i - 1);
      await run({ kind: "remove_check", id: item.id, check: step.id }, t("Step removed"));
      return;
    }
    if ((e.key === "ArrowUp" || e.key === "ArrowDown") && !e.altKey) {
      const inputs = [...(rows?.querySelectorAll<HTMLInputElement>("input.text") ?? [])];
      const next = inputs[i + (e.key === "ArrowUp" ? -1 : 1)];
      if (next) {
        e.preventDefault();
        next.focus();
      } else if (e.key === "ArrowDown") addField?.focus();
    }
    if (e.key === "Escape") {
      e.stopPropagation();
      delete edits[step.id];
      input.blur();
    }
  }
  let addField = $state<HTMLInputElement>();
  async function add() {
    const v = addText.trim();
    if (v && (await run({ kind: "add_check", id: item.id, text: v }))) addText = "";
  }
  /** A list pasted into the field: every line a point, one change. */
  async function addPaste(e: ClipboardEvent) {
    const pasted = e.clipboardData?.getData("text/plain") ?? "";
    if (!pasted.includes("\n")) return;
    e.preventDefault();
    const all = `${listToText(item.checklist, kind)}\n${pasted}`;
    await run({ kind: "set_checklist", id: item.id, text: all }, t("Points added"));
  }

  // --- sorting with the grip ---
  let drag = $state<{ id: string; from: number; drop: number } | null>(null);
  function startDrag(e: PointerEvent, id: string, from: number) {
    if (e.button !== 0) return;
    e.preventDefault();
    const grip = e.currentTarget as HTMLElement;
    grip.setPointerCapture(e.pointerId);
    const all = [...(rows?.querySelectorAll<HTMLElement>(".row") ?? [])];
    drag = { id, from, drop: from };
    const over = (ev: PointerEvent) => {
      const middles = all.map((r) => {
        const b = r.getBoundingClientRect();
        return b.top + b.height / 2;
      });
      if (drag) drag.drop = dropIndex(ev.clientY, middles);
    };
    const end = (ev: PointerEvent) => {
      window.removeEventListener("pointermove", over);
      window.removeEventListener("pointerup", end);
      window.removeEventListener("pointercancel", end);
      over(ev);
      const delta = drag && ev.type === "pointerup" ? moveDelta(drag.from, drag.drop) : 0;
      drag = null;
      if (delta) void run({ kind: "move_check", id: item.id, check: id, delta });
    };
    window.addEventListener("pointermove", over);
    window.addEventListener("pointerup", end);
    window.addEventListener("pointercancel", end);
  }
  const markAt = (i: number) =>
    drag && moveDelta(drag.from, drag.drop) !== 0
      ? drag.drop === i
        ? "before"
        : drag.drop === item.checklist.length && i === item.checklist.length - 1
          ? "after"
          : null
      : null;

  async function copy() {
    await navigator.clipboard?.writeText(listToText(item.checklist, kind, true));
    showToast({ text: t("Copied as Markdown") });
  }
</script>

<section class="sec" class:compact>
  <div class="sh">
    <span class="name">{kind === "task" ? t("Checklist") : t("Bullet points")}</span>
    {#if count}<span class="n">{count}</span>{/if}
    <span class="seg" role="group" aria-label={t("List or Markdown")}>
      <button class:on={mode === "list"} aria-pressed={mode === "list"} onclick={() => switchTo("list")}>
        {t("List")}
      </button>
      <button class:on={mode === "md"} aria-pressed={mode === "md"} onclick={() => switchTo("md")}>Markdown</button>
    </span>
    {#if !compact}
      <button class="ic" title={t("Copy as Markdown")} aria-label={t("Copy as Markdown")} onclick={copy}>
        <Copy size={13} />
      </button>
    {/if}
  </div>

  {#if mode === "md"}
    <textarea
      bind:this={area}
      bind:value={text}
      class="mdtext"
      spellcheck="false"
      placeholder={kind === "task" ? "[] " + t("first step") : "- " + t("first point")}
      aria-label={kind === "task" ? t("Checklist") : t("Bullet points")}
      onkeydown={mdKey}
      oninput={mdInput}
      onfocus={() => onhint?.("md")}
      onblur={() => {
        onhint?.(null);
        void save();
      }}></textarea>
  {:else}
    <div class="rows" bind:this={rows}>
      {#each item.checklist as step, i (step.id)}
        {@const at = markAt(i)}
        <div
          class="row"
          class:done={step.done}
          class:before={at === "before"}
          class:after={at === "after"}
          class:dragging={drag?.id === step.id}
        >
          {#if !compact}
            <!-- svelte-ignore a11y_no_static_element_interactions -->
            <span class="grip" title={t("Drag to sort (Alt+↑/↓)")} onpointerdown={(e) => startDrag(e, step.id, i)}>
              <GripVertical size={13} />
            </span>
          {/if}
          {#if kind === "task"}
            <button
              class="box"
              class:on={step.done}
              role="checkbox"
              aria-checked={step.done}
              aria-label={step.text}
              onclick={() => run({ kind: "toggle_check", id: item.id, check: step.id })}
            >
              {#if step.done}<Check size={11} />{/if}
            </button>
          {:else}
            <span class="dot" title={step.done ? t("Ticked as a task") : undefined}>•</span>
          {/if}
          <input
            class="text"
            value={edits[step.id] ?? step.text}
            aria-label={step.text}
            spellcheck="false"
            oninput={(e) => (edits[step.id] = e.currentTarget.value)}
            onblur={() => {
              onhint?.(null);
              void rename(step.id, step.text);
            }}
            onfocus={() => onhint?.("list")}
            onkeydown={(e) => rowKey(e, i)}
          />
          <button
            class="x"
            title={t("Remove")}
            aria-label={t("Remove")}
            onclick={() => run({ kind: "remove_check", id: item.id, check: step.id }, t("Step removed"))}
          >
            <X size={13} />
          </button>
        </div>
      {/each}
    </div>
    <label class="add">
      <Plus size={13} />
      <input
        bind:this={addField}
        bind:value={addText}
        placeholder={kind === "task" ? t("Add a step …") : t("Add a point …")}
        spellcheck="false"
        onfocus={() => onhint?.("list")}
        onblur={() => onhint?.(null)}
        onpaste={addPaste}
        onkeydown={(e) => {
          if (e.key === "Enter" && !e.isComposing) {
            e.preventDefault();
            void add();
          } else if (e.key === "Escape") {
            e.stopPropagation();
            addText = "";
            e.currentTarget.blur();
          } else if (e.key === "ArrowUp") {
            const inputs = rows?.querySelectorAll<HTMLInputElement>("input.text");
            inputs?.[inputs.length - 1]?.focus();
          }
        }}
      />
    </label>
  {/if}
</section>

<style>
  /* In the card of the popover: a little tighter and smaller. */
  .compact {
    margin: 0 0 10px;
  }
  .compact .sh {
    height: 30px;
  }
  /* The user's words in the serif, as everywhere in the popover (D52). */
  .compact .text,
  .compact .add input {
    font-family: var(--tq-words);
    font-size: 14.5px;
  }
  .sec {
    margin: 0 0 14px;
    border: 1px solid var(--sx-line);
    border-radius: var(--sx-radius-l);
    background: var(--sx-surface);
  }
  .sh {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 34px;
    padding: 0 8px 0 14px;
    border-bottom: 1px solid var(--sx-line);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--sx-ink-2);
  }
  .n {
    font-weight: 500;
    letter-spacing: 0;
    color: var(--sx-ink-3);
  }
  .seg {
    display: inline-flex;
    border: 1px solid var(--sx-line);
    border-radius: var(--sx-radius-m);
    padding: 2px;
    gap: 1px;
  }
  .seg button {
    border: 0;
    background: none;
    border-radius: var(--sx-radius-s);
    padding: 0 7px;
    height: 20px;
    font: inherit;
    font-size: 11px;
    font-weight: 500;
    letter-spacing: 0;
    text-transform: none;
    color: var(--sx-ink-3);
  }
  .seg button:hover {
    color: var(--sx-ink);
  }
  .seg button.on {
    background: var(--sx-hover);
    color: var(--sx-ink);
  }
  .ic {
    display: inline-grid;
    place-items: center;
    border: 0;
    background: none;
    color: var(--sx-ink-3);
    padding: 3px;
    border-radius: var(--sx-radius-s);
  }
  .ic:hover {
    color: var(--sx-ink);
    background: var(--sx-hover);
  }
  .rows {
    padding: 4px 0 0;
  }
  .row {
    position: relative;
    display: flex;
    align-items: center;
    gap: 9px;
    min-height: 30px;
    padding: 0 6px 0 4px;
  }
  .row:hover {
    background: var(--sx-hover);
  }
  .row.dragging {
    opacity: 0.45;
  }
  .row.before::before,
  .row.after::after {
    content: "";
    position: absolute;
    left: 24px;
    right: 0;
    height: 2px;
    background: var(--sx-accent);
    border-radius: 2px;
  }
  .row.before::before {
    top: -1px;
  }
  .row.after::after {
    bottom: -1px;
  }
  .grip {
    display: grid;
    place-items: center;
    width: 14px;
    color: var(--sx-ink-3);
    cursor: grab;
    touch-action: none;
    opacity: 0;
    margin-right: -4px;
  }
  .row:hover .grip,
  .row:focus-within .grip {
    opacity: 1;
  }
  .box {
    flex: none;
    display: grid;
    place-items: center;
    width: 16px;
    height: 16px;
    padding: 0;
    border: 1.5px solid var(--sx-ink-3);
    border-radius: var(--sx-radius-s);
    background: none;
    color: var(--sx-bg);
  }
  .box.on {
    background: var(--sx-accent);
    border-color: var(--sx-accent);
  }
  .dot {
    flex: none;
    width: 16px;
    text-align: center;
    color: var(--sx-ink-3);
  }
  .text {
    flex: 1;
    min-width: 0;
    border: 0;
    background: none;
    outline: 0;
    color: var(--sx-ink);
    font: inherit;
    font-size: 14px;
    line-height: 1.5;
    padding: 3px 0;
  }
  .row.done .text {
    color: var(--sx-ink-3);
    text-decoration: line-through;
  }
  .x {
    opacity: 0;
    display: grid;
    place-items: center;
    width: 24px;
    height: 24px;
    border: 0;
    background: none;
    color: var(--sx-ink-3);
    border-radius: var(--sx-radius-s);
  }
  .row:hover .x,
  .row:focus-within .x {
    opacity: 1;
  }
  .x:hover {
    color: var(--sx-warn, #d9534f);
  }
  .add {
    display: flex;
    align-items: center;
    gap: 9px;
    min-height: 32px;
    padding: 0 6px 4px 22px;
    color: var(--sx-ink-3);
  }
  .add input {
    flex: 1;
    border: 0;
    background: none;
    outline: 0;
    color: var(--sx-ink);
    font: inherit;
    font-size: 14px;
  }
  .add input::placeholder {
    color: var(--sx-ink-3);
  }
  .mdtext {
    display: block;
    width: 100%;
    box-sizing: border-box;
    min-height: 60px;
    border: 0;
    background: none;
    resize: none;
    outline: 0;
    overflow: hidden;
    padding: 10px 14px;
    color: var(--sx-ink);
    font:
      12.5px/1.8 "JetBrains Mono",
      "Noto Sans Mono",
      monospace;
  }
</style>

<script lang="ts">
  // The right side of the workspace (docs/INHALT.md 3.3, D64): a top bar with kind, place, ‹ › and the actions;
  // below the title the sections description, list and resources, each a field of its own; an outline that
  // floats over the text; a status line. One editor per item (the view keys it by id), so drafts never leak.
  // No native <select> or date picker: their pop-ups are windows of their own and would close the popover.
  import { onDestroy, tick, untrack } from "svelte";
  import { ChevronLeft, ChevronRight, Copy, Ellipsis, Eye, GripVertical, ListTree, Plus, X } from "@lucide/svelte";
  import { dateLabel, parseDay } from "../format";
  import { t } from "../i18n";
  import { withKey } from "../keys";
  import { listKind, listToText } from "../markdown";
  import { headings, outlineShown } from "../mdedit";
  import { mergeNote } from "../note";
  import { icons } from "../places";
  import { dropIndex, moveDelta } from "../queue";
  import { showToast } from "../toast.svelte";
  import { closeMarq, marq, startMarq, toggleMarq, updateMarq } from "../marq.svelte";
  import { askSpex, spex, startSpex } from "../spex.svelte";
  import { keepView, view } from "../view.svelte";
  import type { Act, Item } from "../types";
  import Chip from "./Chip.svelte";
  import ListSection from "./ListSection.svelte";
  import MdEditor from "./MdEditor.svelte";
  import SpexMark from "./SpexMark.svelte";

  let {
    item,
    siblings,
    run,
    open,
    ondelete,
    onpick,
    onclose,
  }: {
    item: Item;
    /** The entries of the same list, in order, for ‹ › . */
    siblings: Item[];
    run: (change: Act, message?: string) => Promise<boolean>;
    open: (resource: string) => void;
    ondelete: () => void;
    onpick: (id: string) => void;
    onclose: () => void;
  } = $props();

  const idea = $derived(item.state === "idea");
  const at = $derived(siblings.findIndex((s) => s.id === item.id));
  const go = (d: number) => {
    const next = siblings[at + d];
    if (at >= 0 && next) onpick(next.id);
  };

  // --- title ---
  let title = $state(untrack(() => item.title));
  let titleField = $state<HTMLTextAreaElement>();
  let titleFocused = false;
  $effect(() => {
    const incoming = item.title;
    if (!titleFocused) title = incoming;
  });
  $effect(() => {
    void title;
    void tick().then(() => grow(titleField));
  });
  async function saveTitle() {
    titleFocused = false;
    const v = title.replace(/\s*\n\s*/g, " ").trim();
    if (v === item.title.trim() || (!v && !idea)) title = item.title;
    else await run({ kind: "rename", id: item.id, title: v });
  }
  function grow(el?: HTMLTextAreaElement) {
    if (!el) return;
    el.style.height = "auto";
    el.style.height = `${el.scrollHeight}px`;
  }

  // --- description: saves while typing; an addition from outside (the assistant) is merged in ---
  let note = $state(untrack(() => item.note));
  let noteBase = untrack(() => item.note);
  let noteDirty = false;
  let noteFocused = $state(false);
  let noteTimer: ReturnType<typeof setTimeout> | undefined;
  $effect(() => {
    const incoming = item.note;
    untrack(() => {
      if (incoming === noteBase) return;
      const base = noteBase;
      noteBase = incoming;
      note = noteFocused || noteDirty ? mergeNote(base, note, incoming) : incoming;
    });
  });
  function noteChanged(text: string) {
    note = text;
    noteDirty = true;
    clearTimeout(noteTimer);
    noteTimer = setTimeout(flushNote, 400);
  }
  function flushNote() {
    clearTimeout(noteTimer);
    if (!noteDirty) return;
    noteDirty = false;
    noteBase = note;
    void run({ kind: "set_note", id: item.id, note });
  }
  onDestroy(flushNote);

  /** Delete asks once: the menu entry turns into "Sure?" for three seconds, as on the card. */
  let sure = $state(false);
  let sureTimer: ReturnType<typeof setTimeout> | undefined;
  onDestroy(() => clearTimeout(sureTimer));

  // --- Marq (D65): the description rendered beside the workspace, redrawn with every change of `note`
  //     (typing, undo, the assistant); it closes with the entry ---
  startMarq();
  startSpex();
  const inMarq = $derived(marq.open === item.id);
  $effect(() => {
    const text = note;
    if (untrack(() => inMarq)) updateMarq(item.id, text);
  });
  onDestroy(() => closeMarq(item.id));
  let editor = $state<MdEditor>();
  let caretLine = $state<number | null>(null);

  // --- outline: floats over the text, from three headings by itself ---
  const heads = $derived(headings(note));
  const outline = $derived(outlineShown(heads.length, view.outline));
  const current = $derived(caretLine === null ? null : heads.filter((h) => h.line <= caretLine!).at(-1));
  function toggleOutline() {
    view.outline = !outline;
    keepView();
  }

  // --- date: noted, never evaluated (D2); typed, no native picker ---
  let dateOpen = $state(false);
  let day = $state(untrack(() => item.date ?? ""));
  let dayBad = $state(false);
  async function saveDay(text = day) {
    const parsed = parseDay(text);
    dayBad = parsed === undefined;
    if (parsed === undefined) return;
    dateOpen = false;
    if (parsed !== (item.date ?? null)) await run({ kind: "set_date", id: item.id, date: parsed });
  }

  // --- resources: sorted at the grip or with Alt+↑/↓ (the order is what Alt+n follows) ---
  let resourceText = $state("");
  async function addResource() {
    const target = resourceText.trim();
    if (target && (await run({ kind: "add_resource", id: item.id, target }))) resourceText = "";
  }
  let drag = $state<{ id: string; from: number; drop: number } | null>(null);
  let resList = $state<HTMLElement>();
  function startDrag(e: PointerEvent, id: string, from: number) {
    if (e.button !== 0) return;
    e.preventDefault();
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    const rows = [...(resList?.querySelectorAll("li") ?? [])];
    drag = { id, from, drop: from };
    const over = (ev: PointerEvent) => {
      const middles = rows.map((r) => {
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
      if (delta) void run({ kind: "move_resource", id: item.id, resource: id, delta });
    };
    window.addEventListener("pointermove", over);
    window.addEventListener("pointerup", end);
    window.addEventListener("pointercancel", end);
  }
  function resKey(e: KeyboardEvent, id: string) {
    if (!e.altKey || (e.key !== "ArrowUp" && e.key !== "ArrowDown")) return;
    e.preventDefault();
    e.stopPropagation();
    void run({ kind: "move_resource", id: item.id, resource: id, delta: e.key === "ArrowUp" ? -1 : 1 });
  }

  // --- actions ---
  let menu = $state(false);
  function convert() {
    menu = false;
    flushNote();
    const to = idea ? "focus" : "idea";
    void run(
      { kind: "send_to", id: item.id, to },
      to === "idea"
        ? t("Is an idea now, at the end of the ideas. The list stays, as bullet points.")
        : t("Is a task now, at the end of “Then”. The bullet points are its checklist."),
    );
  }
  async function copyAll() {
    menu = false;
    const list = item.checklist.length ? `\n\n${listToText(item.checklist, listKind(item), true)}` : "";
    await navigator.clipboard?.writeText(`# ${item.shown_title ?? item.title}\n\n${note}${list}`.trim());
    showToast({ text: t("Title, description and list copied as Markdown") });
  }
  async function copyNote() {
    await navigator.clipboard?.writeText(note);
    showToast({ text: t("Description copied as Markdown") });
  }

  function onKey(e: KeyboardEvent) {
    if (e.altKey && !e.ctrlKey && (e.key === "PageUp" || e.key === "PageDown")) {
      e.preventDefault();
      go(e.key === "PageUp" ? -1 : 1);
    } else if (e.altKey && !e.ctrlKey && e.key.toLowerCase() === "u") {
      e.preventDefault();
      convert();
    } else if (e.altKey && !e.ctrlKey && e.key === "Enter") {
      e.preventDefault();
      menu = !menu;
    } else if (e.ctrlKey && e.shiftKey && e.key.toLowerCase() === "o") {
      e.preventDefault();
      toggleOutline();
    }
  }
  /** Esc closes an open menu first; caught before App's handler would close the workspace. */
  function onEscape(e: KeyboardEvent) {
    if (e.key !== "Escape" || !menu) return;
    e.stopPropagation();
    menu = false;
  }

  // --- status line: lines of the description, where the cursor is, the hint for that place ---
  let hint = $state<"note" | "list" | "md" | null>(null);
  const lineCount = $derived(note ? note.split("\n").length : 0);
  const hints = $derived({
    note: t("Enter goes on with a list · Tab moves in · / at the start of a line: menu"),
    list: t("Enter next point · Alt+↑/↓ moves · empty and ⌫ removes"),
    md: idea
      ? t("- point · one level · saved when you leave")
      : t("[] open · [x] done · one level · saved when you leave"),
    none: t("Alt+PgUp/PgDn goes through the list · Alt+Enter actions"),
  });
</script>

<svelte:window onkeydown={onKey} onkeydowncapture={onEscape} />

<div class="ed">
  <div class="bar">
    {#if idea}<icons.idea size={15} />{:else}<icons.view size={15} />{/if}
    <b>{idea ? t("Idea") : t("Task")}</b>
    {#if at >= 0}<span class="pos">{t("{n} of {m}", { n: at + 1, m: siblings.length })}</span>{/if}
    <span class="navs">
      <button
        disabled={at <= 0}
        title={withKey(idea ? t("Previous idea") : t("Previous task"), "Alt+PgUp")}
        aria-label={t("Previous")}
        onclick={() => go(-1)}
      >
        <ChevronLeft size={15} />
      </button>
      <button
        disabled={at < 0 || at >= siblings.length - 1}
        title={withKey(idea ? t("Next idea") : t("Next task"), "Alt+PgDn")}
        aria-label={t("Next")}
        onclick={() => go(1)}
      >
        <ChevronRight size={15} />
      </button>
    </span>
    <span class="sp"></span>
    {#if spex.ready}
      <button
        class="act"
        title={t("Ask Spex about it")}
        onclick={() => {
          flushNote();
          void askSpex(item);
        }}
      >
        <SpexMark size={16} />Spex
      </button>
    {/if}
    {#if marq.available}
      <button
        class="act"
        class:on={inMarq}
        aria-pressed={inMarq}
        title={inMarq
          ? t("Close the preview in Marq")
          : t("Show the description rendered in Marq, updated while you type")}
        onclick={() => {
          flushNote();
          void toggleMarq(item.id, item.shown_title || item.title || t("Untitled"), note);
        }}
      >
        <Eye size={14} />{t("Show in Marq")}
      </button>
    {/if}
    <button
      class="act"
      class:on={outline}
      disabled={!heads.length}
      title={withKey(t("Outline on or off"), "Ctrl+Shift+O")}
      onclick={toggleOutline}
    >
      <ListTree size={14} />{t("Outline")}
    </button>
    <span class="menuwrap">
      <button class="act" aria-expanded={menu} title="{t('All actions')} (Alt+Enter)" onclick={() => (menu = !menu)}>
        <Ellipsis size={14} />{t("Actions")}
      </button>
      {#if menu}
        <div class="menu" role="menu">
          <button role="menuitem" onclick={convert}>
            {#if idea}<icons.then size={14} />{t("Is a task")}{:else}<icons.idea size={14} />{t(
                "Is an idea",
              )}{/if}<small>Alt+U</small>
          </button>
          <button role="menuitem" onclick={copyAll}><Copy size={14} />{t("Copy as Markdown")}</button>
          <button
            role="menuitem"
            onclick={() => {
              menu = false;
              dateOpen = true;
              day = item.date ?? "";
            }}
          >
            <icons.then size={14} style="visibility:hidden" />{item.date ? t("Change the date") : t("Note a date")}
          </button>
          <div class="sep"></div>
          <button
            role="menuitem"
            class="danger"
            onclick={() => {
              if (!sure) {
                sure = true;
                sureTimer = setTimeout(() => (sure = false), 3000);
                return;
              }
              clearTimeout(sureTimer);
              sure = false;
              menu = false;
              ondelete();
            }}
          >
            <X size={14} />{sure ? t("Sure?") : t("Delete")}
          </button>
        </div>
      {/if}
    </span>
    <button class="close" title={withKey(t("Close"), "Ctrl+E")} aria-label={t("Close")} onclick={onclose}>
      <X size={16} />
    </button>
  </div>

  <div class="scroll">
    <div class="sheet">
      <textarea
        bind:this={titleField}
        bind:value={title}
        class="title"
        rows="1"
        spellcheck="false"
        placeholder={item.shown_title || t("Title")}
        aria-label={t("Title")}
        onfocus={() => (titleFocused = true)}
        onblur={saveTitle}
        onkeydown={(e) => {
          if (e.key === "Enter") {
            e.preventDefault();
            editor?.jump(0);
          } else if (e.key === "Escape") {
            e.stopPropagation();
            title = item.title;
            e.currentTarget.blur();
          }
        }}></textarea>

      {#if item.date || dateOpen}
        <div class="date">
          <span>{t("Date")}</span>
          {#if dateOpen}
            <!-- svelte-ignore a11y_autofocus -->
            <input
              class:bad={dayBad}
              bind:value={day}
              autofocus
              placeholder={t("e.g. 27.11. or tomorrow")}
              aria-label={t("Date")}
              title={t("Only noted, no reminder")}
              onblur={() => saveDay()}
              onkeydown={(e) => {
                if (e.key === "Enter") void saveDay();
                if (e.key === "Escape") {
                  e.stopPropagation();
                  dateOpen = false;
                  dayBad = false;
                }
              }}
            />
          {:else}
            <button
              class="shown"
              title={t("Only noted, no reminder")}
              onclick={() => ((dateOpen = true), (day = item.date ?? ""))}
            >
              {dateLabel(item.date!)}
            </button>
            <button
              class="ic"
              title={t("Remove the date")}
              aria-label={t("Remove the date")}
              onclick={() => saveDay("")}
            >
              <X size={12} />
            </button>
          {/if}
        </div>
      {/if}

      <section class="sec">
        <div class="sh">
          <span>{t("Description")}</span>
          {#if item.conflict}
            <span
              class="conf"
              title={t(
                "Two devices changed this description at the same time; the other text is below “--- Konflikt vom … ---”.",
              )}
            >
              {t("Conflict copy")}
            </span>
          {/if}
          <button
            class="ic"
            title={t("Copy the description as Markdown")}
            aria-label={t("Copy the description as Markdown")}
            onclick={copyNote}
          >
            <Copy size={13} />
          </button>
        </div>
        <MdEditor
          bind:this={editor}
          value={note}
          placeholder={t("Description in Markdown … (/ for heading, list, link …)")}
          onchange={noteChanged}
          oncaret={(line) => (caretLine = line)}
          onfocus={(f) => {
            noteFocused = f;
            hint = f ? "note" : null;
            if (!f) flushNote();
          }}
        />
      </section>

      <ListSection {item} {run} onhint={(h) => (hint = h)} />

      <section class="sec">
        <div class="sh">
          <span>{t("Resources")}</span>{#if item.resources.length}<span class="n">{item.resources.length}</span>{/if}
        </div>
        <ul class="res" bind:this={resList}>
          {#each item.resources as r, i (r.id)}
            {@const mark = drag && moveDelta(drag.from, drag.drop) !== 0 && drag.drop === i}
            <li class:before={mark} class:dragging={drag?.id === r.id}>
              <!-- svelte-ignore a11y_no_static_element_interactions -->
              <span class="grip" title={t("Drag to sort (Alt+↑/↓)")} onpointerdown={(e) => startDrag(e, r.id, i)}>
                <GripVertical size={13} />
              </span>
              <span class="chip" role="presentation" onkeydown={(e) => resKey(e, r.id)}>
                <Chip resource={r} digit={r.digit} onopen={() => open(r.id)} />
              </span>
              <button
                class="ic x"
                title={t("Remove")}
                aria-label={t("Remove")}
                onclick={() => run({ kind: "remove_resource", id: item.id, resource: r.id })}
              >
                <X size={12} />
              </button>
            </li>
          {/each}
        </ul>
        <label class="add">
          <Plus size={13} />
          <input
            bind:value={resourceText}
            placeholder={t("Add link or file …")}
            spellcheck="false"
            onkeydown={(e) => {
              if (e.key === "Enter" && !e.isComposing) {
                e.preventDefault();
                void addResource();
              }
            }}
          />
        </label>
      </section>
    </div>
  </div>

  {#if outline}
    <nav class="outline" aria-label={t("Outline")}>
      <div class="oh">
        {t("Outline")}<button title={t("Hide")} aria-label={t("Hide")} onclick={toggleOutline}><X size={11} /></button>
      </div>
      {#each heads as h (h.line)}
        <button class="ol l{h.level}" class:cur={current === h} title={h.text} onclick={() => editor?.jump(h.line)}>
          {h.text}
        </button>
      {/each}
    </nav>
  {/if}

  <div class="status">
    <span title={t("Description")}>¶ {lineCount === 1 ? t("1 line") : t("{n} lines", { n: lineCount })}</span>
    {#if caretLine !== null}
      <span class="sep"></span><span>{t("Line {n}", { n: caretLine + 1 })}{current ? ` · ${current.text}` : ""}</span>
    {/if}
    <span class="grow">{hints[hint ?? "none"]}</span>
  </div>
</div>

<style>
  .ed {
    position: relative;
    display: flex;
    flex-direction: column;
    height: 100%;
    min-height: 0;
  }
  .bar {
    flex: none;
    display: flex;
    align-items: center;
    gap: 6px;
    height: 42px;
    padding: 0 8px 0 16px;
    border-bottom: 1px solid var(--sx-line-strong);
    background: var(--sx-surface);
    font-size: 13px;
    color: var(--sx-ink-2);
  }
  .bar b {
    color: var(--sx-ink);
    font-weight: 600;
  }
  .bar :global(svg) {
    flex: none;
  }
  .pos {
    color: var(--sx-ink-3);
    font-variant-numeric: tabular-nums;
  }
  .navs {
    display: inline-flex;
    margin-left: 6px;
    border: 1px solid var(--sx-line-strong);
    border-radius: var(--sx-radius-m);
    overflow: hidden;
  }
  .navs button {
    display: grid;
    place-items: center;
    width: 28px;
    height: 26px;
    border: 0;
    background: none;
    color: var(--sx-ink);
  }
  .navs button + button {
    border-left: 1px solid var(--sx-line-strong);
  }
  .navs button:hover:not(:disabled) {
    background: var(--sx-hover);
  }
  .navs button:disabled {
    color: var(--sx-ink-3);
    opacity: 0.5;
  }
  .sp {
    flex: 1;
  }
  .act {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 28px;
    padding: 0 10px;
    border: 1px solid var(--sx-line-strong);
    border-radius: var(--sx-radius-m);
    background: none;
    color: var(--sx-ink);
    font: inherit;
    font-size: 12.5px;
  }
  .act:hover:not(:disabled) {
    background: var(--sx-hover);
  }
  .act.on {
    background: var(--sx-accent-soft);
    border-color: var(--sx-accent);
    color: var(--sx-accent-ink);
  }
  .act:disabled {
    opacity: 0.4;
  }
  .close {
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    border: 0;
    background: none;
    color: var(--sx-ink-2);
    border-radius: var(--sx-radius-m);
  }
  .close:hover {
    background: var(--sx-hover);
    color: var(--sx-ink);
  }
  .menuwrap {
    position: relative;
  }
  .menu {
    position: absolute;
    right: 0;
    top: 32px;
    z-index: 30;
    min-width: 240px;
    padding: 4px;
    background: var(--sx-surface);
    border: 1px solid var(--sx-line-strong);
    border-radius: var(--sx-radius-l);
    box-shadow: 0 12px 30px rgb(0 0 0 / 0.3);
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
    font-size: 13px;
    text-align: left;
    padding: 6px 10px;
    border-radius: var(--sx-radius-m);
  }
  .menu button:hover {
    background: var(--sx-hover);
  }
  .menu small {
    margin-left: auto;
    color: var(--sx-ink-3);
    font-size: 11px;
  }
  .menu .sep {
    border-top: 1px solid var(--sx-line);
    margin: 4px 2px;
  }
  .menu .danger {
    color: var(--sx-warn, #d9534f);
  }
  .scroll {
    flex: 1;
    min-height: 0;
    overflow: auto;
  }
  .sheet {
    padding: 18px 28px 40px;
  }
  .title {
    display: block;
    width: 100%;
    box-sizing: border-box;
    margin: 2px 0 14px;
    padding: 0;
    border: 0;
    background: none;
    outline: 0;
    resize: none;
    overflow: hidden;
    color: var(--sx-ink);
    font: inherit;
    font-size: 20px;
    font-weight: 600;
    line-height: 1.3;
  }
  .title::placeholder {
    color: var(--sx-ink-3);
  }
  .date {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: -6px 0 14px;
    font-size: 12.5px;
    color: var(--sx-ink-2);
  }
  .date input {
    width: 180px;
    font: inherit;
    color: var(--sx-ink);
    background: var(--sx-field);
    border: 1px solid var(--sx-line-strong);
    border-radius: var(--sx-radius-m);
    padding: 3px 8px;
  }
  .date input.bad {
    border-color: var(--sx-warn, #d9534f);
  }
  .shown {
    border: 0;
    background: none;
    color: var(--sx-ink);
    font: inherit;
    padding: 0;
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
  .conf {
    padding: 1px 7px;
    border-radius: var(--sx-radius-s);
    background: var(--sx-accent-soft);
    color: var(--sx-accent-ink);
    font-weight: 500;
    letter-spacing: 0;
    text-transform: none;
  }
  .n {
    font-weight: 500;
    letter-spacing: 0;
    color: var(--sx-ink-3);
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
  .res {
    list-style: none;
    margin: 0;
    padding: 6px 8px 0 4px;
    display: grid;
    gap: 4px;
  }
  .res li {
    position: relative;
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .res li.dragging {
    opacity: 0.45;
  }
  .res li.before::before {
    content: "";
    position: absolute;
    left: 20px;
    right: 0;
    top: -3px;
    height: 2px;
    background: var(--sx-accent);
  }
  .res .chip {
    flex: 1;
    min-width: 0;
    display: flex;
  }
  .grip {
    display: grid;
    place-items: center;
    width: 14px;
    color: var(--sx-ink-3);
    cursor: grab;
    touch-action: none;
    opacity: 0;
  }
  .res li:hover .grip,
  .res li:hover .x {
    opacity: 1;
  }
  .x {
    opacity: 0;
  }
  .add {
    display: flex;
    align-items: center;
    gap: 9px;
    min-height: 34px;
    padding: 0 8px 2px 22px;
    color: var(--sx-ink-3);
  }
  .add input {
    flex: 1;
    border: 0;
    background: none;
    outline: 0;
    color: var(--sx-ink);
    font: inherit;
    font-size: 13px;
  }
  .outline {
    position: absolute;
    top: 54px;
    right: 20px;
    z-index: 6;
    width: 200px;
    max-height: 55%;
    overflow: auto;
    padding: 6px 6px 8px;
    border: 1px solid var(--sx-line-strong);
    border-radius: var(--sx-radius-l);
    background: var(--sx-surface);
    font-size: 12px;
    opacity: 0.28;
    transition:
      opacity 0.18s ease,
      box-shadow 0.18s ease;
  }
  .outline:hover {
    opacity: 0.96;
    box-shadow: 0 10px 28px rgb(0 0 0 / 0.3);
  }
  .oh {
    display: flex;
    align-items: center;
    padding: 2px 4px 4px 8px;
    font-size: 10.5px;
    font-weight: 600;
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: var(--sx-ink-3);
  }
  .oh button {
    margin-left: auto;
    display: grid;
    place-items: center;
    border: 0;
    background: none;
    color: var(--sx-ink-3);
    padding: 2px;
    border-radius: var(--sx-radius-s);
  }
  .ol {
    display: block;
    width: 100%;
    text-align: left;
    border: 0;
    border-left: 2px solid transparent;
    border-radius: 0 var(--sx-radius-m) var(--sx-radius-m) 0;
    background: none;
    color: var(--sx-ink-2);
    font: inherit;
    padding: 3px 8px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .ol.l2 {
    padding-left: 18px;
  }
  .ol.l3 {
    padding-left: 28px;
  }
  .ol:hover {
    color: var(--sx-ink);
    background: var(--sx-hover);
  }
  .ol.cur {
    color: var(--sx-ink);
    border-left-color: var(--sx-accent);
  }
  .status {
    flex: none;
    display: flex;
    align-items: center;
    gap: 14px;
    height: 28px;
    padding: 0 14px;
    border-top: 1px solid var(--sx-line-strong);
    background: var(--sx-surface);
    font-size: 11.5px;
    color: var(--sx-ink-3);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
    overflow: hidden;
  }
  .status .sep {
    width: 1px;
    height: 12px;
    background: var(--sx-line-strong);
  }
  .grow {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    text-align: right;
  }
</style>

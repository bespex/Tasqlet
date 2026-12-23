<script lang="ts">
  // The card in focus (D20, D62): #1 of "In view" or of the ideas. A small mark ("In focus", "Idea in
  // focus") with the workspace symbol at its right (D66), badge and title, then description, list (D64) and resources, and at the foot the verbs as labelled
  // buttons, as Maillet shows them on an opened mail: convert on the left, delete,
  // set aside and Done on the right.
  import { onDestroy, tick, untrack } from "svelte";
  import { Check, File, Link, Mail, Plus, Trash2 } from "@lucide/svelte";
  import { dateLabel } from "../format";
  import { t } from "../i18n";
  import { mergeNote } from "../note";
  import { icons } from "../places";
  import { convertMessage, doneTitle, finishOutcome, type Follow } from "../finish";
  import { short } from "../text";
  import type { Act, Item } from "../types";
  import Chip from "./Chip.svelte";
  import ListSection from "./ListSection.svelte";
  import Section from "./Section.svelte";
  import Badge from "./Badge.svelte";
  import { keyLabel, withKey } from "../keys";
  import { askSpex, spex, startSpex } from "../spex.svelte";
  import SpexMark from "./SpexMark.svelte";

  let {
    item,
    count = 1,
    finished = false,
    run,
    open,
    openAll,
    onelaborate,
  }: {
    item: Item;
    /** How many entries the list has: "Set aside" needs a second one. */
    count?: number;
    /** The card of an entry that was just finished, gliding away (docs/Review.md R7): Done filled green. */
    finished?: boolean;
    /** Opens one resource (ranks it first). */
    open: (resource: string) => void;
    /** Opens all resources, most important first. */
    openAll: () => void;
    /** Opens the workspace on this entry. */
    onelaborate: () => void;
    /** Carries out a change; `message` is the feedback line (with "Undo") on success. Resolves to success. */
    run: (change: Act, message?: string, follow?: Follow) => Promise<boolean>;
  } = $props();

  const idea = $derived(item.state === "idea");
  startSpex();
  /** The description grows with its text up to five lines (21 px each, plus padding), then scrolls. */
  const NOTE_MAX_PX = 5 * 21 + 16;

  const steps = $derived(item.checklist.filter((c) => c.done).length);
  /** Every step is done (at least one): the ✓ invites to finish (R6). Nothing finishes by itself (D4). */
  const allDone = $derived(item.checklist.length > 0 && steps === item.checklist.length);

  // The last tick makes the ✓ pulse once. It reacts to the state, so a tick by the AI assistant does the
  // same; a card that merely shows up with all steps done, or another task, does not pulse.
  let pulse = $state(false);
  let seen: { id: string; all: boolean } | undefined;
  $effect(() => {
    const now = { id: item.id, all: allDone };
    const was = untrack(() => seen);
    seen = now;
    if (was && was.id === now.id && !was.all && now.all) {
      pulse = true;
      const timer = setTimeout(() => (pulse = false), 400);
      return () => clearTimeout(timer);
    }
    pulse = false;
  });

  // --- title: a double click renames ---
  let renaming = $state(false);
  let titleDraft = $state("");
  async function startRename() {
    titleDraft = item.title;
    renaming = true;
    await tick();
    titleInput?.select();
  }
  let titleInput = $state<HTMLInputElement>();
  async function endRename(save: boolean) {
    if (!renaming) return;
    renaming = false;
    if (save && titleDraft.trim() !== item.title) await run({ kind: "rename", id: item.id, title: titleDraft });
  }

  /** Escape closes what is open on the card, and only that: the popover stays. */
  function closeOnEscape(e: KeyboardEvent, close: () => void) {
    if (e.key !== "Escape") return;
    e.stopPropagation();
    close();
  }

  // --- adding resources (a "+" under the label opens the entry) ---
  let resMenu = $state(false);
  let addingResource = $state(false);
  let resourceText = $state("");
  let resourceInput = $state<HTMLInputElement>();
  async function openAdd() {
    resMenu = false;
    addingResource = true;
    await tick();
    resourceInput?.focus();
  }
  async function addResource() {
    const target = resourceText.trim();
    if (target && (await run({ kind: "add_resource", id: item.id, target }))) resourceText = "";
  }

  // --- note: grows with its content, saves while typing ---
  let note = $state("");
  let noteField = $state<HTMLTextAreaElement>();
  let noteTimer: ReturnType<typeof setTimeout> | undefined;
  let noteDirty = false;
  let noteFor = "";
  /** The stored note the field was last in step with. */
  let noteBase = "";
  $effect(() => {
    const incoming = item.note;
    const id = item.id;
    untrack(() => {
      if (id !== noteFor) {
        flushNote();
        noteFor = id;
        note = noteBase = incoming;
        return;
      }
      // While the user is typing, a change from outside must not take their text away; an addition
      // at the end (the AI assistant's finding) is kept below it.
      takeNote(noteBase, incoming);
    });
  });
  function takeNote(base: string, incoming: string) {
    if (incoming === base) return;
    noteBase = incoming;
    const typing = document.activeElement === noteField || noteDirty;
    const next = typing ? mergeNote(base, note, incoming) : incoming;
    if (next === note) return;
    const field = typing ? noteField : undefined;
    const [from, to] = [field?.selectionStart ?? 0, field?.selectionEnd ?? 0];
    note = next;
    if (field) void tick().then(() => field.setSelectionRange(from, to));
  }
  function fitNote() {
    if (!noteField) return;
    noteField.style.height = "auto";
    noteField.style.height = `${Math.min(noteField.scrollHeight + 2, NOTE_MAX_PX)}px`;
  }
  $effect(() => {
    void note;
    void noteField;
    // After the text has reached the field, or its height would be measured on the old text.
    void tick().then(fitNote);
  });
  function onNoteInput() {
    noteDirty = true;
    clearTimeout(noteTimer);
    noteTimer = setTimeout(flushNote, 400);
  }
  function flushNote() {
    clearTimeout(noteTimer);
    if (!noteDirty) return;
    noteDirty = false;
    noteBase = note;
    void run({ kind: "set_note", id: noteFor || item.id, note });
  }
  onDestroy(flushNote);

  const finish = () => {
    const { message, follow } = finishOutcome(item);
    return run({ kind: "finish", id: item.id }, message, follow);
  };
  const convert = () => run({ kind: "send_to", id: item.id, to: idea ? "focus" : "idea" }, convertMessage(item));
  const setAside = () =>
    run({ kind: "to_back", id: item.id }, t("Set aside: {title}", { title: short(item.title || t("Untitled")) }));

  /** Delete asks once: the button turns into "Sure?" for three seconds, as in Maillet. */
  let sure = $state(false);
  let sureTimer: ReturnType<typeof setTimeout> | undefined;
  function remove() {
    if (!sure) {
      sure = true;
      sureTimer = setTimeout(() => (sure = false), 3000);
      return;
    }
    clearTimeout(sureTimer);
    sure = false;
    void run({ kind: "delete", id: item.id }, t("Deleted: {title}", { title: short(item.title || t("Untitled")) }));
  }
  onDestroy(() => clearTimeout(sureTimer));
</script>

<section class="card sx-emphasis" class:idea data-drop={item.id}>
  <div class="mark">
    {#if idea}<icons.idea size={12} />{t("Idea in focus")}{:else}<icons.now size={12} />{t("In focus")}{/if}
    {#if item.date}<span class="date" title={t("Only noted, no reminder")}>{dateLabel(item.date)}</span>{/if}
    {#if spex.ready}
      <button
        class="work"
        title={t("Ask Spex about it")}
        aria-label={t("Ask Spex about it")}
        onclick={() => {
          flushNote();
          void askSpex(item);
        }}
      >
        <SpexMark />
      </button>
    {/if}
    <button
      class="work"
      title={withKey(t("Open in the workspace"), "Ctrl+E")}
      aria-label={t("Open in the workspace")}
      onclick={onelaborate}
    >
      <icons.work size={15} />
    </button>
  </div>
  <div class="top">
    {#if !renaming}
      <Badge num={1} icon={item.icon} done={steps} total={item.checklist.length} accent size={30} />
    {/if}
    {#if renaming}
      <input
        class="rename"
        bind:this={titleInput}
        bind:value={titleDraft}
        aria-label={t("Title")}
        onkeydown={(e) => {
          if (e.key === "Enter") void endRename(true);
          closeOnEscape(e, () => void endRename(false));
        }}
        onblur={() => endRename(true)}
      />
    {:else}
      <h2>
        <button class="title" title={t("Double-click to rename")} ondblclick={startRename}>
          {(item.icon ? item.icon_title : item.title) || t("Untitled")}
        </button>
      </h2>
    {/if}
  </div>

  <section class="sec">
    <div class="sh">{t("Description")}</div>
    <textarea
      class="note"
      rows="1"
      spellcheck="false"
      bind:this={noteField}
      bind:value={note}
      placeholder={t("Description (Markdown) …")}
      aria-label={t("Description")}
      oninput={onNoteInput}
      onblur={flushNote}
      onkeydown={(e) => closeOnEscape(e, () => noteField?.blur())}></textarea>
  </section>

  <ListSection {item} {run} compact />

  <Section label={t("Resources")} onadd={openAdd} empty={!item.resources.length && !addingResource}>
    <div class="chips">
      {#each item.resources.slice(0, 3) as r (r.id)}
        <Chip
          resource={r}
          digit={r.digit}
          onopen={() => open(r.id)}
          onremove={() => run({ kind: "remove_resource", id: item.id, resource: r.id }, t("Resource removed"))}
        />
      {/each}
      {#if item.resources.length > 3}
        <span class="menuwrap">
          <Chip onopen={() => (resMenu = !resMenu)} />
          {#if resMenu}
            <div
              class="menu resmenu"
              role="menu"
              tabindex="-1"
              onkeydown={(e) => closeOnEscape(e, () => (resMenu = false))}
              onmouseleave={() => (resMenu = false)}
            >
              {#each item.resources as r (r.id)}
                <button
                  role="menuitem"
                  title={r.target}
                  onclick={() => {
                    resMenu = false;
                    open(r.id);
                  }}
                >
                  {#if r.type === "url"}<Link size={14} />{:else if r.type === "mail"}<Mail size={14} />{:else}<File
                      size={14}
                    />{/if}
                  <span class="rl">{r.shown ?? r.label ?? r.target}</span>
                  {#if r.digit}<span class="rk">{r.digit}</span>{/if}
                </button>
              {/each}
              <hr />
              <button
                role="menuitem"
                onclick={() => {
                  resMenu = false;
                  openAll();
                }}
              >
                {t("Open all ({n})", { n: item.resources.length })}<span class="rk">{keyLabel("Ctrl+O")}</span>
              </button>
              <button role="menuitem" onclick={openAdd}><Plus size={14} />{t("Add link or file …")}</button>
            </div>
          {/if}
        </span>
      {/if}
    </div>
    {#if addingResource}
      <input
        class="add"
        bind:this={resourceInput}
        bind:value={resourceText}
        placeholder={t("Link, file or mail …")}
        aria-label={t("Add resource")}
        onkeydown={(e) => {
          if (e.key === "Enter") void addResource();
          closeOnEscape(e, () => (addingResource = false));
        }}
      />
    {/if}
  </Section>

  <footer class="bar">
    <button class="act" onclick={convert}>
      {#if idea}<icons.then size={14} />{t("Is a task")}{:else}<icons.idea size={14} />{t("Is an idea")}{/if}
    </button>
    <span class="sp"></span>
    <button
      class="act quiet"
      class:sure
      title={t("Delete")}
      aria-label={sure ? t("Sure? Delete") : t("Delete")}
      onclick={remove}
      onmouseleave={() => sure && (clearTimeout(sureTimer), (sure = false))}
    >
      {#if sure}{t("Sure?")}{:else}<Trash2 size={14} />{/if}
    </button>
    <button class="act" disabled={count < 2} title={t("To the end of the list")} onclick={setAside}>
      <icons.end size={14} />{t("Put back")}
    </button>
    <button class="act done" class:full={allDone} class:pulse class:finished title={doneTitle(item)} onclick={finish}>
      <Check size={15} strokeWidth={2.4} />{t("Done")}
    </button>
  </footer>
</section>

<style>
  /* Which card this is, in a word (D53): "In focus" or "Idea in focus", the date noted with it on the right. */
  .mark {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: 0 0 7px;
    font-size: 10.5px;
    font-weight: 700;
    letter-spacing: 1.3px;
    text-transform: uppercase;
    color: var(--sx-accent-ink);
  }
  .mark .work {
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    margin: -6px -6px -6px auto;
    border: 0;
    border-radius: var(--sx-radius-m);
    background: none;
    color: var(--sx-ink-2);
  }
  .mark .work + .work,
  .mark .date + .work {
    margin-left: 6px;
  }
  .mark .work:hover {
    background: var(--sx-hover);
    color: var(--sx-accent-ink);
  }
  .mark .date {
    margin-left: auto;
    letter-spacing: 0;
    text-transform: none;
    font-weight: 500;
    color: var(--sx-ink-2);
  }
  /* Lit along its top edge in the accent, with a warm glow below (D52); the emphasis axis still tints
     its surface and lines. */
  .card {
    position: relative;
    margin: 14px;
    padding: 12px 14px 0;
    border: 1px solid var(--sx-line);
    border-radius: var(--sx-radius-l);
    background:
      linear-gradient(180deg, color-mix(in srgb, var(--sx-accent) 7%, transparent), transparent 90px), var(--sx-surface);
    box-shadow:
      inset 0 1px 0 color-mix(in srgb, #fff 6%, transparent),
      0 2px 4px -1px var(--sx-shadow),
      0 14px 30px -16px var(--tq-glow);
  }
  .card::before {
    content: "";
    position: absolute;
    left: 14px;
    right: 14px;
    top: -1px;
    height: 2px;
    border-radius: 2px;
    background: linear-gradient(90deg, transparent, var(--sx-accent) 25%, var(--sx-accent) 75%, transparent);
    pointer-events: none;
  }
  .top {
    display: flex;
    align-items: flex-start;
    gap: 12px;
  }
  h2 {
    flex: 1;
    margin: 0;
    padding-top: 3px;
    font-family: var(--tq-words);
    font-size: 18px;
    line-height: 1.3;
    font-weight: 600;
    min-width: 0;
  }
  .title {
    border: 0;
    background: none;
    padding: 0;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: default;
  }
  .rename {
    flex: 1;
    min-width: 0;
    font: inherit;
    font-family: var(--tq-words);
    font-size: 18px;
    font-weight: 600;
    background: var(--sx-field);
    color: var(--sx-ink);
    border: 1px solid var(--sx-line-strong);
    border-radius: var(--sx-radius-m);
    padding: 2px 6px;
  }
  /* The verbs (D62), as Maillet's buttons on an opened mail: Done filled, the others quiet. */
  .act {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 30px;
    padding: 0 11px;
    border: 1px solid var(--sx-line);
    border-radius: var(--sx-radius-l);
    background: none;
    color: var(--sx-ink);
    font-size: 13px;
    white-space: nowrap;
  }
  .act:hover:not(:disabled) {
    background: var(--sx-hover);
  }
  .act:disabled {
    opacity: 0.45;
  }
  .act.quiet {
    border-color: transparent;
    color: var(--sx-ink-2);
  }
  .act.done {
    border-color: var(--sx-accent);
    color: var(--sx-accent-ink);
    font-weight: 600;
  }
  .act.done:hover,
  .act.done.full {
    background: var(--sx-accent-fill);
    color: var(--sx-on-accent);
  }
  .act.sure {
    background: var(--sx-danger);
    border-color: transparent;
    color: var(--sx-on-danger);
    font-weight: 600;
  }
  /* All steps done: Done stays filled (R6) and pulses once when the last step is ticked. */
  .act.pulse {
    animation: pulse 400ms ease-out;
  }
  @keyframes pulse {
    40% {
      transform: scale(1.06);
      box-shadow: 0 0 14px 3px color-mix(in srgb, var(--sx-accent) 55%, transparent);
    }
  }
  /* Finished (R7): the button fills in the colour of "done". */
  .act.finished {
    background: var(--sx-ok);
    border-color: var(--sx-ok);
    color: var(--sx-on-ok);
  }
  @media (prefers-reduced-motion: reduce) {
    .act.pulse {
      animation: none;
    }
  }
  .add {
    width: 100%;
    box-sizing: border-box;
    font: inherit;
    font-size: 13px;
    background: var(--sx-field);
    color: var(--sx-ink);
    border: 1px solid var(--sx-line);
    border-radius: var(--sx-radius-l);
    padding: 5px 8px;
  }
  .note:focus {
    outline: 0;
  }
  .add:focus {
    outline: 0;
    border-color: var(--sx-accent);
  }
  .add {
    margin-top: 8px;
  }
  .menuwrap {
    position: relative;
    display: inline-flex;
  }
  .menu {
    position: absolute;
    right: 38px;
    top: -4px;
    z-index: 5;
    display: grid;
    min-width: 200px;
    padding: 4px;
    background: var(--sx-surface);
    border: 1px solid var(--sx-line-strong);
    border-radius: var(--sx-radius-l);
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.3);
  }
  .menu button {
    display: flex;
    align-items: center;
    gap: 8px;
    white-space: nowrap;
    border: 0;
    background: none;
    text-align: left;
    padding: 6px 10px;
    border-radius: var(--sx-radius-m);
    color: var(--sx-ink);
    font-size: 13px;
  }
  .resmenu {
    right: 0;
    left: auto;
    top: 34px;
    min-width: 270px;
    max-width: 300px;
  }
  .resmenu button {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
  }
  .resmenu :global(svg) {
    flex: none;
    color: var(--sx-ink-2);
  }
  .resmenu .rl {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .resmenu .rk {
    font-size: 10.5px;
    font-weight: 700;
    color: var(--sx-ink-2);
    border: 1px solid var(--sx-line);
    border-radius: var(--sx-radius-s);
    padding: 0 4px;
  }
  .resmenu hr {
    border: 0;
    border-top: 1px solid var(--sx-line);
    margin: 4px 0;
  }
  .menu button :global(svg) {
    flex: none;
  }
  .menu button:hover {
    background: var(--sx-hover);
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  /* Description and list as fields, as in the workspace (D64). */
  .sec {
    margin: 12px 0 10px;
    border: 1px solid var(--sx-line);
    border-radius: var(--sx-radius-l);
    background: var(--sx-surface);
  }
  .sh {
    display: flex;
    align-items: center;
    height: 30px;
    padding: 0 14px;
    border-bottom: 1px solid var(--sx-line);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--sx-ink-2);
  }
  .note {
    display: block;
    width: 100%;
    box-sizing: border-box;
    resize: none;
    font: inherit;
    font-family: var(--tq-words);
    font-size: 14.5px;
    line-height: 21px;
    background: none;
    color: var(--sx-ink);
    border: 0;
    border-radius: 0 0 var(--sx-radius-l) var(--sx-radius-l);
    padding: 8px 14px;
    overflow-y: auto;
  }
  .bar {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: 12px -14px 0;
    padding: 9px 12px;
    border-top: 1px solid var(--sx-line);
    font-size: 12px;
    color: var(--sx-ink-2);
  }
  .sp {
    flex: 1;
  }
</style>

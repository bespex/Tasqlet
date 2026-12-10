<script lang="ts">
  // The right side of the elaboration (docs/KONZEPT.md 6.5, plan 2.4): title, status, date, delegate,
  // then resources, checklist and note with "+" at the headings. Any item from any list can be edited
  // completely here. One editor per item (the view keys it by id), so drafts never leak into the next.
  // No native <select> or date picker: their pop-ups are windows of their own and would close the popover.
  import { onDestroy, tick, untrack } from "svelte";
  import { Check, GripVertical, Plus, Trash2, X } from "@lucide/svelte";
  import { dateLabel, parseDay } from "../format";
  import { t } from "../i18n";
  import { mergeNote } from "../note";
  import { icons, type Place } from "../places";
  import { dropIndex, moveDelta } from "../queue";
  import type { Act, Item, State } from "../types";
  import Chip from "./Chip.svelte";

  let {
    item,
    people,
    run,
    open,
    ondelete,
  }: {
    item: Item;
    /** Throw the item away (undo brings it back). */
    ondelete: () => void;
    people: string[];
    run: (change: Act, message?: string) => Promise<boolean>;
    open: (resource: string) => void;
  } = $props();

  const states: { id: State; place: Place; label: () => string }[] = [
    { id: "idea", place: "idea", label: () => t("Idea") },
    { id: "focus", place: "tasks", label: () => t("Task") },
    { id: "intermezzo", place: "intermezzo", label: () => t("In between") },
    { id: "delegated", place: "delegated", label: () => t("Delegated") },
    { id: "done", place: "done", label: () => t("Done") },
  ];

  // --- title ---
  let title = $state("");
  let titleFocused = $state(false);
  $effect(() => {
    if (!titleFocused) title = item.title;
  });
  async function saveTitle() {
    titleFocused = false;
    if (title.trim() !== item.title.trim() && title.trim()) await run({ kind: "rename", id: item.id, title });
    else title = item.title;
  }

  // --- status: delegating needs a name ---
  let delegating = $state(false);
  let delegateTo = $state("");
  const changeState = (to: State) => {
    if (to === item.state) return;
    if (to === "delegated") {
      delegating = true;
      delegateTo = "";
      return;
    }
    delegating = false;
    if (to === "done") void run({ kind: "finish", id: item.id }, t("Marked as done"));
    else void run({ kind: "send_to", id: item.id, to });
  };
  async function delegate() {
    const to = delegateTo.trim();
    if (!to) return;
    if (await run({ kind: "delegate", id: item.id, to }, t("Delegated to @{name}", { name: to.replace(/^@/, "") }))) {
      delegating = false;
      delegateTo = "";
    }
  }

  // --- date: typed, no native picker ---
  let day = $state("");
  let dayFocused = $state(false);
  let dayBad = $state(false);
  $effect(() => {
    if (!dayFocused) day = item.date ?? "";
  });
  async function saveDay(text = day) {
    dayFocused = false;
    const parsed = parseDay(text);
    dayBad = parsed === undefined;
    if (parsed === undefined || parsed === item.date) {
      if (!dayBad) day = item.date ?? "";
      return;
    }
    await run({ kind: "set_date", id: item.id, date: parsed });
  }

  // --- resources and steps ---
  let resourceText = $state("");
  let stepText = $state("");
  async function addResource() {
    const target = resourceText.trim();
    if (target && (await run({ kind: "add_resource", id: item.id, target }))) resourceText = "";
  }
  async function addStep() {
    const text = stepText.trim();
    if (text && (await run({ kind: "add_check", id: item.id, text }))) stepText = "";
  }
  let stepEdit = $state<Record<string, string>>({});
  async function saveStep(id: string, original: string) {
    const text = stepEdit[id];
    delete stepEdit[id];
    if (text === undefined || text.trim() === original) return;
    if (!text.trim()) return; // blank: the step stays; removing is its own button
    await run({ kind: "rename_check", id: item.id, check: id, text });
  }

  // --- order of resources and steps: pointer at the grip (no HTML5 drag and drop) or Alt+↑/↓ ---
  type Sortable = "resource" | "check";
  let drag = $state<{ list: Sortable; id: string; from: number; drop: number } | null>(null);
  const move = (list: Sortable, id: string, delta: number) =>
    run(
      list === "check"
        ? { kind: "move_check", id: item.id, check: id, delta }
        : { kind: "move_resource", id: item.id, resource: id, delta },
    );

  async function moveKey(e: KeyboardEvent, list: Sortable, id: string) {
    if (!e.altKey || (e.key !== "ArrowUp" && e.key !== "ArrowDown")) return;
    e.preventDefault();
    e.stopPropagation();
    const row = (e.currentTarget as HTMLElement).closest("li");
    const focused = document.activeElement as HTMLElement | null;
    await move(list, id, e.key === "ArrowUp" ? -1 : 1);
    await tick();
    if (row?.isConnected) focused?.focus(); // moving the row in the DOM drops the focus
  }

  function startDrag(e: PointerEvent, list: Sortable, id: string, from: number) {
    if (e.button !== 0) return;
    e.preventDefault();
    const grip = e.currentTarget as HTMLElement;
    grip.setPointerCapture(e.pointerId);
    const rows = [...grip.closest("ul")!.querySelectorAll("li")];
    drag = { list, id, from, drop: from };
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
      if (delta) void move(list, id, delta);
    };
    window.addEventListener("pointermove", over);
    window.addEventListener("pointerup", end);
    window.addEventListener("pointercancel", end);
  }

  /** The drop mark of row `i`: above it, or below the last one; none if nothing would move. */
  function mark(list: Sortable, i: number, length: number): "before" | "after" | null {
    if (!drag || drag.list !== list || moveDelta(drag.from, drag.drop) === 0) return null;
    if (drag.drop === i) return "before";
    return drag.drop === length && i === length - 1 ? "after" : null;
  }

  // --- note: saves while typing ---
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
      // While the user is typing, an addition at the end from outside (the AI assistant) is kept.
      if (incoming === noteBase) return;
      const base = noteBase;
      noteBase = incoming;
      const typing = document.activeElement === noteField || noteDirty;
      const next = typing ? mergeNote(base, note, incoming) : incoming;
      if (next === note) return;
      const field = typing ? noteField : undefined;
      const [from, to] = [field?.selectionStart ?? 0, field?.selectionEnd ?? 0];
      note = next;
      if (field) void tick().then(() => field.setSelectionRange(from, to));
    });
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
  onDestroy(() => {
    flushNote();
  });

  /** Esc closes what is open in the editor first, then the view (the app handles that). */
  function stop(e: KeyboardEvent, close: () => void) {
    if (e.key !== "Escape") return;
    e.stopPropagation();
    close();
  }
  const onEnter = (e: KeyboardEvent, job: () => void) => {
    if (e.key === "Enter" && !e.isComposing) {
      e.preventDefault();
      job();
    }
  };
</script>

<div class="head">
  <input
    class="title"
    bind:value={title}
    placeholder={t("Title")}
    aria-label={t("Title")}
    onfocus={() => (titleFocused = true)}
    onblur={saveTitle}
    onkeydown={(e) => {
      onEnter(e, () => e.currentTarget instanceof HTMLInputElement && e.currentTarget.blur());
      stop(e, () => {
        title = item.title;
        (e.currentTarget as HTMLInputElement).blur();
      });
    }}
  />
  <button class="ib del" title={t("Delete")} aria-label={t("Delete")} onclick={ondelete}>
    <Trash2 size={16} />
  </button>
</div>

<div class="row" role="group" aria-label={t("Status")}>
  <span class="k">{t("Status")}</span>
  <div class="seg">
    {#each states as s (s.id)}
      {@const Icon = icons[s.place]}
      <button class:on={item.state === s.id} aria-pressed={item.state === s.id} onclick={() => changeState(s.id)}>
        <Icon size={13} />{s.label()}
      </button>
    {/each}
  </div>
</div>

{#if delegating || item.state === "delegated"}
  <div class="row">
    <span class="k">{t("To")}</span>
    {#if delegating}
      <!-- svelte-ignore a11y_autofocus -->
      <input
        class="field"
        autofocus
        list="tq-elab-people"
        bind:value={delegateTo}
        placeholder={t("Delegate to @Name …")}
        aria-label={t("Delegate to @Name …")}
        onkeydown={(e) => {
          onEnter(e, delegate);
          stop(e, () => (delegating = false));
        }}
      />
      <datalist id="tq-elab-people">
        {#each people as name (name)}<option value={name}></option>{/each}
      </datalist>
      <button class="btn" onclick={delegate}>{t("Delegate")}</button>
    {:else}
      <b>@{item.delegated_to}</b>
      <button class="btn" onclick={() => ((delegating = true), (delegateTo = item.delegated_to ?? ""))}>
        {t("Change")}
      </button>
    {/if}
  </div>
{/if}

<div class="row">
  <span class="k">{t("Date")}</span>
  <input
    class="field day"
    class:bad={dayBad}
    bind:value={day}
    placeholder={t("e.g. 27.11. or tomorrow")}
    aria-label={t("Date")}
    title={t("Only noted, no reminder")}
    onfocus={() => (dayFocused = true)}
    onblur={() => saveDay()}
    onkeydown={(e) => {
      onEnter(e, () => saveDay());
      stop(e, () => {
        dayFocused = false;
        dayBad = false;
        day = item.date ?? "";
        (e.currentTarget as HTMLInputElement).blur();
      });
    }}
  />
  <button class="btn" onclick={() => saveDay(t("Today"))}>{t("Today")}</button>
  <button class="btn" onclick={() => saveDay(t("Tomorrow"))}>{t("Tomorrow")}</button>
  {#if item.date}
    <span class="shown">{dateLabel(item.date)}</span>
    <button class="ib" title={t("Remove the date")} aria-label={t("Remove the date")} onclick={() => saveDay("")}>
      <X size={14} />
    </button>
  {/if}
</div>

{#snippet grip(list: Sortable, id: string, i: number)}
  <button
    class="ib grip"
    title={t("Drag to sort (Alt+↑/↓)")}
    aria-label={t("Drag to sort (Alt+↑/↓)")}
    onpointerdown={(e) => startDrag(e, list, id, i)}
    onkeydown={(e) => moveKey(e, list, id)}
  >
    <GripVertical size={14} />
  </button>
{/snippet}

<h4>{t("Resources")}</h4>
<ul class="sortable" role="list">
  {#each item.resources as r, i (r.id)}
    {@const at = mark("resource", i, item.resources.length)}
    <li class:before={at === "before"} class:after={at === "after"} class:dragging={drag?.id === r.id}>
      {@render grip("resource", r.id, i)}
      <span class="chipwrap">
        <Chip resource={r} digit={r.digit} onopen={() => open(r.id)} />
      </span>
      <button
        class="ib x"
        title={t("Remove")}
        aria-label={t("Remove")}
        onclick={() => run({ kind: "remove_resource", id: item.id, resource: r.id })}
      >
        <X size={13} />
      </button>
    </li>
  {/each}
</ul>
<div class="add">
  <Plus size={14} />
  <input
    bind:value={resourceText}
    placeholder={t("Add link or file …")}
    aria-label={t("Add link or file …")}
    onkeydown={(e) => onEnter(e, addResource)}
  />
</div>

<h4>{t("Checklist")}</h4>
<ul class="sortable" role="list">
  {#each item.checklist as step, i (step.id)}
    {@const at = mark("check", i, item.checklist.length)}
    <li class:before={at === "before"} class:after={at === "after"} class:dragging={drag?.id === step.id}>
      {@render grip("check", step.id, i)}
      <button
        class="box"
        class:on={step.done}
        role="checkbox"
        aria-checked={step.done}
        aria-label={step.text}
        onclick={() => run({ kind: "toggle_check", id: item.id, check: step.id })}
      >
        {#if step.done}<Check size={12} />{/if}
      </button>
      <input
        class="steptext"
        class:done={step.done}
        value={stepEdit[step.id] ?? step.text}
        aria-label={step.text}
        oninput={(e) => (stepEdit[step.id] = e.currentTarget.value)}
        onblur={() => saveStep(step.id, step.text)}
        onkeydown={(e) => {
          void moveKey(e, "check", step.id);
          onEnter(e, () => (e.currentTarget as HTMLInputElement).blur());
          stop(e, () => {
            delete stepEdit[step.id];
            (e.currentTarget as HTMLInputElement).blur();
          });
        }}
      />
      <button
        class="ib x"
        title={t("Remove")}
        aria-label={t("Remove")}
        onclick={() => run({ kind: "remove_check", id: item.id, check: step.id })}
      >
        <X size={13} />
      </button>
    </li>
  {/each}
</ul>
<div class="add">
  <Plus size={14} />
  <input
    bind:value={stepText}
    placeholder={t("Add a step …")}
    aria-label={t("Add a step …")}
    onkeydown={(e) => onEnter(e, addStep)}
  />
</div>

<h4>{t("Note")}</h4>
<textarea
  bind:this={noteField}
  bind:value={note}
  oninput={onNoteInput}
  onblur={flushNote}
  rows="8"
  placeholder={t("Interim results, commands, conversation notes …")}
  aria-label={t("Note")}
  onkeydown={(e) => stop(e, () => noteField?.blur())}></textarea>

<style>
  .head {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .del {
    flex: none;
  }
  .del:hover {
    color: var(--sx-warn, #d9534f);
  }
  .title {
    flex: 1;
    min-width: 0;
    width: 100%;
    box-sizing: border-box;
    border: 0;
    border-bottom: 1px solid transparent;
    background: none;
    color: var(--sx-ink);
    font: inherit;
    font-size: 21px;
    font-weight: 600;
    padding: 6px 0;
  }
  .title:focus {
    outline: 0;
    border-color: var(--sx-accent);
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
    margin: 8px 0 0;
    font-size: 13px;
  }
  .k {
    width: 52px;
    color: var(--sx-ink-2);
    font-size: 12.5px;
    font-weight: 600;
  }
  .seg {
    display: inline-flex;
    flex-wrap: wrap;
  }
  button,
  .field,
  .add input,
  textarea {
    font: inherit;
    font-size: 13px;
    color: var(--sx-ink);
    background: var(--sx-field);
    border: 1px solid var(--sx-line-strong);
    border-radius: var(--sx-radius-l);
    padding: 4px 10px;
  }
  button:hover {
    border-color: var(--sx-accent);
  }
  .seg button {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    border-radius: 0;
    margin-left: -1px;
  }
  .seg button:first-child {
    border-radius: var(--sx-radius-l) 0 0 var(--sx-radius-l);
    margin-left: 0;
  }
  .seg button:last-child {
    border-radius: 0 var(--sx-radius-l) var(--sx-radius-l) 0;
  }
  .seg .on {
    background: var(--sx-accent-soft);
    color: var(--sx-accent-ink);
    border-color: var(--sx-accent);
    position: relative;
    z-index: 1;
    font-weight: 600;
  }
  .field:focus,
  .add input:focus,
  textarea:focus {
    outline: 0;
    border-color: var(--sx-accent);
  }
  .day {
    width: 170px;
  }
  .bad {
    border-color: var(--sx-warn, #d9534f);
  }
  .shown {
    color: var(--sx-ink-2);
  }
  .ib {
    display: inline-grid;
    place-items: center;
    padding: 3px;
    border-color: transparent;
    background: none;
    color: var(--sx-ink-3);
    border-radius: var(--sx-radius-m);
  }
  .ib:hover {
    color: var(--sx-accent-ink);
  }
  h4 {
    margin: 20px 0 8px;
    padding-top: 14px;
    border-top: 1px solid var(--sx-line);
    font-size: 12px;
    font-weight: 700;
    letter-spacing: 0.03em;
    text-transform: uppercase;
    color: var(--sx-ink-2);
  }
  .chipwrap {
    flex: 1;
    display: flex;
    min-width: 0;
  }
  .add {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-top: 8px;
    color: var(--sx-ink-3);
  }
  .add input {
    flex: 1;
    min-width: 0;
    border-style: dashed;
  }
  .sortable {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 4px;
  }
  .sortable li {
    position: relative;
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .sortable li.dragging {
    opacity: 0.5;
  }
  .sortable li.before::before,
  .sortable li.after::after {
    content: "";
    position: absolute;
    left: 0;
    right: 0;
    height: 3px;
    border-radius: var(--sx-radius-s);
    background: var(--sx-accent-fill);
  }
  .sortable li.before::before {
    top: -3px;
  }
  .sortable li.after::after {
    bottom: -3px;
  }
  .grip {
    flex: none;
    cursor: grab;
    touch-action: none;
  }
  .box {
    flex: none;
    display: inline-grid;
    place-items: center;
    width: 18px;
    height: 18px;
    padding: 0;
    border-radius: var(--sx-radius-s);
  }
  .box.on {
    background: var(--sx-accent-fill);
    border-color: var(--sx-accent);
    color: var(--sx-bg);
  }
  .steptext {
    flex: 1;
    min-width: 0;
    border-color: transparent;
    background: none;
  }
  .steptext:hover {
    border-color: var(--sx-line);
  }
  .steptext.done {
    color: var(--sx-ink-3);
    text-decoration: line-through;
  }
  textarea {
    width: 100%;
    box-sizing: border-box;
    resize: vertical;
    line-height: 1.45;
    padding: 8px 10px;
  }
  /* The user's words in the serif (D52, Tasqlet-Android A37). */
  .title,
  .steptext,
  textarea {
    font-family: var(--tq-words);
  }
  textarea::placeholder,
  .title::placeholder {
    font-family: Inter, "Noto Sans", system-ui, sans-serif;
  }
</style>

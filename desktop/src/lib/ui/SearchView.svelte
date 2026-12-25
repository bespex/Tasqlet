<script lang="ts">
  // The search (docs/KONZEPT.md 6.4, plan 1.10): a field, below it the hits with the words marked.
  // Without words it shows what was finished lately. A click unfolds a simple detail view with the
  // actions that bring it to any place, finished items too (D45). A filter limits it to open or finished.
  import { onMount, untrack } from "svelte";
  import { File, Link, Mail, Search as SearchIcon, X } from "@lucide/svelte";
  import { search } from "../backend";
  import { dateLabel } from "../format";
  import { t } from "../i18n";
  import { openSteps, restFollow, restLabel, convertMessage, type Follow } from "../finish";
  import { icons, placeName, placeOf } from "../places";
  import { searchTerms } from "../mock-search";
  import type { Act, Item, SearchResult, SearchScope } from "../types";
  import Chip from "./Chip.svelte";
  import Mark from "./Mark.svelte";

  let {
    version,
    run,
    open,
    onclose,
    initialScope = "all",
  }: {
    /** Changes whenever the items changed, so the hits are looked up again. */
    version: unknown;
    run: (change: Act, message?: string, follow?: Follow) => Promise<boolean>;
    open: (id: string, resource: string) => void;
    onclose: () => void;
    /** The filter the search opens with, e.g. "done" from "Done today". */
    initialScope?: SearchScope;
  } = $props();

  let query = $state("");
  let scope = $state<SearchScope>(untrack(() => initialScope));
  const scopes: { id: SearchScope; label: () => string }[] = [
    { id: "all", label: () => t("All") },
    { id: "open", label: () => t("Open") },
    { id: "done", label: () => t("Done") },
  ];
  let result = $state<SearchResult>({ recent: true, items: [] });
  let unfolded = $state<string | null>(null);
  let field: HTMLInputElement;
  let asked = 0;
  let timer: ReturnType<typeof setTimeout> | undefined;

  const terms = $derived(searchTerms(query));

  async function lookup() {
    const mine = ++asked;
    try {
      const found = await search(query, scope);
      if (mine === asked) result = found;
    } catch {
      // The hits shown stay; the next key asks again.
    }
  }

  // New words: after a short pause, so typing does not ask for every key. Changed items: at once.
  $effect(() => {
    void query;
    void scope;
    clearTimeout(timer);
    timer = setTimeout(lookup, 80);
    return () => clearTimeout(timer);
  });
  $effect(() => {
    void version;
    void lookup();
  });
  onMount(() => field.focus());

  const dayOf = (iso: string | null) => {
    if (!iso) return "";
    const d = new Date(iso);
    const pad = (n: number) => String(n).padStart(2, "0");
    return dateLabel(`${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`);
  };

  /** Where a hit stands, in words; the symbol comes from `placeOf`. */
  function where(item: Item): string {
    if (item.state === "done") return `${t("Done")} ${dayOf(item.done_at)}`;
    return placeName(placeOf(item)) + (item.date ? ` · ${dateLabel(item.date)}` : "");
  }

  /** The first line of the note or the checklist that holds one of the words, if the title does not. */
  function snippet(item: Item): string {
    const words = terms.map((w) => w.replace(/^@/, "")).filter(Boolean);
    if (!words.length || words.some((w) => item.title.toLowerCase().includes(w))) return "";
    const lines = [...item.note.split("\n"), ...item.checklist.map((c) => c.text)];
    const line = lines.find((l) => words.some((w) => l.toLowerCase().includes(w)));
    return line ? (line.length > 110 ? `${line.slice(0, 110)} …` : line.trim()) : "";
  }

  function splitRest(item: Item) {
    const follow = restFollow(item);
    if (follow) void run(follow.change, follow.message);
  }
  /** An idea goes to the top of the ideas, anything else becomes the task in focus (D62). */
  const takeOver = (item: Item) =>
    run(item.state === "idea" ? { kind: "to_front", id: item.id } : { kind: "start", id: item.id }, t("In focus"));
  const sendTo = (item: Item, to: "focus" | "idea", message: string) =>
    run({ kind: "send_to", id: item.id, to }, message);
</script>

<div class="sv">
  <label class="box">
    <SearchIcon size={16} />
    <input
      bind:this={field}
      bind:value={query}
      autocomplete="off"
      spellcheck="false"
      placeholder={t("Search everything, finished items too …")}
      aria-label={t("Search")}
    />
    <button class="x" title={`${t("Close search")} (Esc)`} aria-label={t("Close search")} onclick={onclose}>
      <X size={15} />
    </button>
  </label>

  <div class="head">
    {#if result.recent}
      <icons.done size={13} />{t("Recently finished")}
    {:else if terms.length}
      {t("{n} hits", { n: result.items.length })}
    {/if}
    <span class="sp"></span>
    <span class="scope" role="group" aria-label={t("Search in")}>
      {#each scopes as s (s.id)}
        <button class:on={scope === s.id} aria-pressed={scope === s.id} onclick={() => (scope = s.id)}>
          {#if s.id === "done"}<icons.done size={12} />{/if}{s.label()}
        </button>
      {/each}
    </span>
  </div>

  {#if result.items.length === 0}
    <p class="none">
      {result.recent
        ? t("Nothing finished yet.")
        : terms.length
          ? t("Nothing found.")
          : t("Type a word to search the open items.")}
    </p>
  {/if}

  <ul role="list">
    {#each result.items as item (item.id)}
      {@const Icon = icons[placeOf(item)]}
      <li class:open={unfolded === item.id}>
        <button
          class="hit"
          aria-expanded={unfolded === item.id}
          onclick={() => (unfolded = unfolded === item.id ? null : item.id)}
        >
          <span class="t"><Mark text={item.shown_title || item.title || t("Untitled")} {terms} /></span>
          <span class="w" class:done={item.state === "done"}><Icon size={12} />{where(item)}</span>
          {#if snippet(item)}<span class="s"><Mark text={snippet(item)} {terms} /></span>{/if}
        </button>
        {#if unfolded === item.id}
          <div class="detail">
            {#if item.note}<p class="note"><Mark text={item.note} {terms} /></p>{/if}
            {#if item.checklist.length}
              <ul class="steps" role="list">
                {#each item.checklist as step (step.id)}
                  <li class:done={step.done}>{step.done ? "☑" : "☐"} <Mark text={step.text} {terms} /></li>
                {/each}
              </ul>
            {/if}
            {#if item.resources.length}
              <div class="chips">
                {#each item.resources as r (r.id)}
                  <Chip resource={r} onopen={() => open(item.id, r.id)} />
                {/each}
              </div>
            {/if}
            <div class="acts">
              {#if item.state === "done" && openSteps(item) > 0}
                <button
                  title={t("The open steps become a new task at the end of “Then”")}
                  onclick={() => splitRest(item)}
                >
                  <icons.end size={14} />{restLabel(openSteps(item))}
                </button>
              {/if}
              {#if item.state === "done" || item.order > 0}
                <button class="primary" onclick={() => takeOver(item)}>
                  <icons.now size={14} />{t("Take into focus")}
                </button>
              {/if}
              {#if item.state !== "focus"}
                <button
                  title={t("To the end of “Then”")}
                  onclick={() => sendTo(item, "focus", t("Put at the end of “Then”"))}
                >
                  <icons.end size={14} />{t("Then")}
                </button>
              {/if}
              {#if item.state !== "idea"}
                <button
                  title={t("Into the ideas, without urgency")}
                  onclick={() => sendTo(item, "idea", convertMessage(item))}
                >
                  <icons.idea size={14} />{t("To ideas")}
                </button>
              {/if}
            </div>
          </div>
        {/if}
      </li>
    {/each}
  </ul>
</div>

<style>
  .sv {
    padding: 8px 0 12px;
  }
  .box {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 6px 14px 0;
    padding: 0 10px;
    height: 38px;
    background: var(--sx-field);
    border: 1px solid var(--sx-accent);
    border-radius: var(--sx-radius-l);
    color: var(--sx-ink-2);
  }
  .box input {
    flex: 1;
    min-width: 0;
    border: 0;
    outline: 0;
    background: none;
    color: var(--sx-ink);
    font: inherit;
  }
  .x {
    display: grid;
    place-items: center;
    border: 0;
    background: none;
    color: var(--sx-ink-2);
    padding: 2px;
    border-radius: var(--sx-radius-m);
  }
  .x:hover {
    color: var(--sx-ink);
    background: var(--sx-hover);
  }
  .head {
    display: flex;
    align-items: center;
    gap: 5px;
    min-height: 26px;
    padding: 10px 16px 4px;
    font-size: 12px;
    font-weight: 600;
    color: var(--sx-ink-2);
  }
  .sp {
    flex: 1;
  }
  .scope {
    display: inline-flex;
    font-weight: 500;
  }
  .scope button {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    font: inherit;
    font-size: 12px;
    color: var(--sx-ink-2);
    background: none;
    border: 1px solid var(--sx-line-strong);
    margin-left: -1px;
    padding: 2px 9px;
  }
  .scope button:first-child {
    border-radius: var(--sx-radius-l) 0 0 var(--sx-radius-l);
  }
  .scope button:last-child {
    border-radius: 0 var(--sx-radius-l) var(--sx-radius-l) 0;
  }
  .scope button.on {
    background: var(--sx-accent-soft);
    color: var(--sx-accent-ink);
    border-color: var(--sx-accent);
    position: relative;
  }
  .none {
    margin: 18px 16px;
    color: var(--sx-ink-3);
    font-size: 13.5px;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .sv > ul > li {
    border-bottom: 1px solid var(--sx-chrome-divider);
  }
  .hit {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 2px 10px;
    width: 100%;
    text-align: left;
    border: 0;
    background: none;
    color: var(--sx-ink);
    padding: 9px 16px;
    font: inherit;
  }
  .hit:hover,
  li.open .hit {
    background: var(--sx-hover);
  }
  .t {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .w {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    font-size: 11.5px;
    color: var(--sx-ink-2);
    white-space: nowrap;
    align-self: center;
  }
  .w.done {
    color: var(--sx-ink-3);
  }
  .s {
    grid-column: 1 / -1;
    font-size: 12.5px;
    color: var(--sx-ink-2);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .detail {
    padding: 4px 16px 12px 24px;
    display: grid;
    gap: 8px;
    background: var(--sx-hover);
  }
  .note {
    margin: 0;
    white-space: pre-wrap;
    font-size: 13.5px;
    line-height: 1.45;
    max-height: 120px;
    overflow-y: auto;
  }
  .steps {
    display: grid;
    gap: 2px;
    font-size: 13.5px;
  }
  .steps .done {
    color: var(--sx-ink-3);
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .acts {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .acts button {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    border: 1px solid var(--sx-line-strong);
    background: var(--sx-surface);
    color: var(--sx-ink);
    border-radius: var(--sx-radius-l);
    padding: 5px 12px;
    font-size: 13px;
  }
  .acts button:hover {
    border-color: var(--sx-accent);
  }
  .acts .primary {
    background: var(--sx-accent-fill);
    border-color: var(--sx-accent);
    color: var(--sx-on-accent);
    font-weight: 600;
  }
  /* The user's words in the serif (D52, Tasqlet-Android A37). */
  .t,
  .note,
  li li {
    font-family: var(--tq-words);
  }
</style>

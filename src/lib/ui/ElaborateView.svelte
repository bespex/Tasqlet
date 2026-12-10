<script lang="ts">
  // Elaboration (docs/KONZEPT.md 6.5, plan 2.4): the popover gets twice as wide; on the left all open
  // items grouped by list, on the right the editor of the chosen one. Ctrl+E, Esc or the × close it.
  import { X } from "@lucide/svelte";
  import { t } from "../i18n";
  import { icons, type Place } from "../places";
  import { withKey } from "../keys";
  import type { Act, Item, State } from "../types";
  import ElabEditor from "./ElabEditor.svelte";

  let {
    items,
    id,
    people,
    run,
    open,
    onpick,
    onclose,
  }: {
    items: Item[];
    id: string;
    people: string[];
    run: (change: Act, message?: string) => Promise<boolean>;
    open: (itemId: string, resource: string) => void;
    onpick: (id: string) => void;
    onclose: () => void;
  } = $props();

  const item = $derived(items.find((i) => i.id === id));
  const lists: { state: State; place: Place; label: () => string }[] = [
    { state: "focus", place: "tasks", label: () => t("Tasks") },
    { state: "intermezzo", place: "intermezzo", label: () => t("In between") },
    { state: "idea", place: "idea", label: () => t("Ideas") },
    { state: "delegated", place: "delegated", label: () => t("Delegated") },
  ];
  /** Open items by list; the chosen item stays on the left even after it became done. */
  const groups = $derived(
    lists
      .map((l) => ({
        label: l.label(),
        icon: icons[l.place],
        list: items
          .filter((i) => i.state === l.state)
          .sort(
            (a, b) =>
              a.order - b.order ||
              (l.state === "idea" ? b.created_at.localeCompare(a.created_at) : 0) ||
              a.title.localeCompare(b.title),
          ),
      }))
      .filter((g) => g.list.length),
  );
  const finished = $derived(item?.state === "done" ? item : null);
  /** Delete the shown item; the editor moves on to its neighbour in the list, or closes. */
  async function remove(target: Item) {
    const flat = groups.flatMap((g) => g.list);
    const at = flat.findIndex((i) => i.id === target.id);
    const next = flat[at + 1] ?? flat[at - 1];
    const message = target.state === "idea" ? t("Idea deleted") : t("Deleted");
    if (!(await run({ kind: "delete", id: target.id }, message))) return;
    if (next) onpick(next.id);
    else onclose();
  }
  const label = (i: Item) => i.title || i.note.split("\n")[0].replace(/^[-*•]\s*/, "") || t("Untitled");
</script>

<div class="sw">
  <aside class="left sx-chrome" aria-label={t("Ideas & tasks")}>
    {#each groups as g (g.label)}
      <div class="gh"><g.icon size={13} />{g.label}</div>
      {#each g.list as it (it.id)}
        <button class="sl" class:on={it.id === id} data-drop={it.id} onclick={() => onpick(it.id)} title={label(it)}>
          {#if it.active}<span class="now" title={t("In focus")}><icons.now size={12} /></span>{/if}{label(it)}
        </button>
      {/each}
    {/each}
    {#if finished}
      <div class="gh"><icons.done size={13} />{t("Done")}</div>
      <button class="sl on" title={label(finished)}>{label(finished)}</button>
    {/if}
  </aside>
  <section class="right" data-drop={item?.id}>
    <div class="top">
      <kbd>Esc</kbd>
      <button class="x" title={withKey(t("Close"), "Ctrl+E")} aria-label={t("Close")} onclick={onclose}>
        <X size={16} />
      </button>
    </div>
    {#if item}
      {#key item.id}
        <ElabEditor {item} {people} {run} open={(resource) => open(item.id, resource)} ondelete={() => remove(item)} />
      {/key}
    {/if}
  </section>
</div>

<style>
  .sw {
    display: grid;
    grid-template-columns: 250px minmax(0, 1fr);
    height: 100%;
    min-height: 0;
  }
  .left {
    overflow-y: auto;
    padding: 14px 8px;
    /* The navigation is chrome like the header and the quick entry: set off a little, more with the
       style "contrast" (kit axis chrome). */
    border-right: 1px solid var(--sx-chrome-divider);
    background: var(--sx-bg);
  }
  /* Group headings: clearly above the entries, with a line between the groups. */
  .gh {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: 16px 6px 6px;
    padding-top: 12px;
    border-top: 1px solid var(--sx-line);
    font-size: 13.5px;
    font-weight: 700;
    color: var(--sx-ink);
  }
  .gh:first-child {
    margin-top: 2px;
    padding-top: 0;
    border-top: 0;
  }
  .gh :global(svg) {
    color: var(--sx-accent-ink);
  }
  .now {
    margin-right: 5px;
    color: var(--sx-accent-ink);
    vertical-align: -1px;
  }
  .sl {
    display: block;
    width: 100%;
    text-align: left;
    border: 0;
    background: none;
    color: var(--sx-ink);
    font: inherit;
    font-size: 13px;
    padding: 6px 8px;
    border-radius: var(--sx-radius-m);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .sl:hover {
    background: var(--sx-hover, var(--sx-surface));
  }
  /* The entry being edited: accent area with a bar on the left, clearly apart from hover. */
  .sl.on,
  .sl.on:hover {
    background: var(--sx-accent-soft);
    color: var(--sx-accent-ink);
    box-shadow: inset 3px 0 0 var(--sx-accent);
    font-weight: 600;
  }
  .right {
    position: relative;
    overflow-y: auto;
    padding: 16px 24px 28px;
    min-width: 0;
  }
  /* Esc and × sit at the top right, level with the title; the title row leaves room for them. */
  .top {
    position: absolute;
    top: 20px;
    right: 16px;
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .right :global(.head) {
    padding-right: 72px;
  }
  kbd {
    font-size: 11px;
    color: var(--sx-ink-3);
    border: 1px solid var(--sx-line);
    border-radius: var(--sx-radius-s);
    padding: 0 5px;
  }
  .x {
    display: inline-grid;
    place-items: center;
    border: 1px solid transparent;
    background: none;
    color: var(--sx-ink-2);
    border-radius: var(--sx-radius-l);
    padding: 4px;
  }
  .x:hover {
    color: var(--sx-accent-ink);
    border-color: var(--sx-line-strong);
  }
  /* The user's words in the serif (D52, Tasqlet-Android A37). */
  .sl {
    font-family: var(--tq-words);
  }
</style>

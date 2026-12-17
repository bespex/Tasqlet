<script lang="ts">
  // The workspace (docs/INHALT.md 3.3, D64): the popover gets twice as wide; on the left all open entries by
  // list with a filter and three densities, on the right the editor of the chosen one. Nothing is ticked or
  // brought into focus here: the left side only picks. Ctrl+E, Esc or the × close it.
  import { Search, X } from "@lucide/svelte";
  import { t } from "../i18n";
  import { icons } from "../places";
  import { previewCount, keepView, view, type Density } from "../view.svelte";
  import type { Act, Item, State } from "../types";
  import Badge from "./Badge.svelte";
  import ElabEditor from "./ElabEditor.svelte";

  let {
    items,
    id,
    run,
    open,
    onpick,
    onclose,
    lastSync = null,
  }: {
    items: Item[];
    id: string;
    run: (change: Act, message?: string) => Promise<boolean>;
    open: (itemId: string, resource: string) => void;
    onpick: (id: string) => void;
    onclose: () => void;
    /** When the last sync round went through, if syncing is set up. */
    lastSync?: string | null;
  } = $props();

  const item = $derived(items.find((i) => i.id === id));
  const lists: { state: State; place: keyof typeof icons; label: () => string }[] = [
    { state: "focus", place: "view", label: () => t("In view") },
    { state: "idea", place: "idea", label: () => t("Ideas") },
  ];
  let filter = $state("");
  const needle = $derived(filter.trim().toLowerCase());
  const hit = (i: Item) =>
    !needle ||
    [i.title, i.shown_title ?? "", i.note, ...i.checklist.map((c) => c.text)].some((s) =>
      s.toLowerCase().includes(needle),
    );
  /** Open entries by list, in their order (D62). */
  const all = $derived(
    lists.map((l) => ({
      ...l,
      icon: icons[l.place],
      list: items.filter((i) => i.state === l.state).sort((a, b) => a.order - b.order),
    })),
  );
  const groups = $derived(all.map((g) => ({ ...g, shown: g.list.filter(hit) })).filter((g) => g.shown.length));
  const found = $derived(groups.reduce((n, g) => n + g.shown.length, 0));
  const finished = $derived(item?.state === "done" ? item : null);
  const siblings = $derived(item ? (all.find((g) => g.state === item.state)?.list ?? [item]) : []);

  /** Delete the shown item; the editor moves on to its neighbour in the list, or closes. */
  async function remove(target: Item) {
    const flat = all.flatMap((g) => g.list);
    const at = flat.findIndex((i) => i.id === target.id);
    const next = flat[at + 1] ?? flat[at - 1];
    const message = target.state === "idea" ? t("Idea deleted") : t("Deleted");
    if (!(await run({ kind: "delete", id: target.id }, message))) return;
    if (next) onpick(next.id);
    else onclose();
  }
  const label = (i: Item) => i.shown_title || i.title || t("Untitled");
  const ringTip = (i: Item) => {
    const n = i.checklist.length;
    if (!n) return label(i);
    const d = i.checklist.filter((c) => c.done).length;
    return i.state === "idea"
      ? n === 1
        ? t("1 bullet point")
        : t("{n} bullet points", { n })
      : t("Checklist {d}/{n}", { d, n });
  };
  const densities: { id: Density; label: () => string }[] = [
    { id: "compact", label: () => t("Compact") },
    { id: "normal", label: () => t("Normal") },
    { id: "full", label: () => t("Full") },
  ];
  const clock = (iso: string) => new Date(iso).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
</script>

<div class="sw">
  <aside class="left sx-chrome" aria-label={t("Ideas & tasks")}>
    <div class="tools">
      <label class="find">
        <Search size={13} />
        <input
          bind:value={filter}
          placeholder={t("Filter …")}
          spellcheck="false"
          onkeydown={(e) => {
            if (e.key === "Escape" && filter) {
              e.stopPropagation();
              filter = "";
            }
          }}
        />
      </label>
      <div class="seg" role="group" aria-label={t("Density")}>
        {#each densities as d (d.id)}
          <button
            class:on={view.density === d.id}
            title={d.label()}
            onclick={() => {
              view.density = d.id;
              keepView();
            }}
          >
            {d.label()}
          </button>
        {/each}
      </div>
    </div>
    <div class="lists">
      {#each groups as g (g.state)}
        <div class="gh"><g.icon size={13} />{g.label()}<span class="n">{g.list.length}</span></div>
        {#each g.shown as it, i (it.id)}
          {@const steps = it.checklist.length}
          <button class="sl" class:on={it.id === id} onclick={() => onpick(it.id)}>
            <span class="b" title={ringTip(it)}>
              <Badge
                num={i + 1}
                icon={it.icon}
                done={it.checklist.filter((c) => c.done).length}
                total={it.state === "idea" ? 0 : steps}
                size={20}
              />
            </span>
            <span class="tx">
              <span class="tt">{it.icon ? (it.icon_title ?? label(it)) : label(it)}</span>
              {#each (it.preview ?? []).slice(0, previewCount[view.density]) as line, k (k)}
                <span class="pv" class:point={line.point}>{line.text}</span>
              {/each}
            </span>
          </button>
        {/each}
      {/each}
      {#if finished}
        <div class="gh"><icons.done size={13} />{t("Done")}</div>
        <button class="sl on"><span class="tx"><span class="tt">{label(finished)}</span></span></button>
      {/if}
      {#if needle && !found}<p class="none">{t("Nothing found")}</p>{/if}
    </div>
    {#if lastSync}
      <div class="status"><span title={t("Last sync with the phone")}>⟳ {clock(lastSync)}</span></div>
    {/if}
  </aside>
  <section class="right" data-drop={item?.id}>
    {#if item}
      {#key item.id}
        <ElabEditor
          {item}
          {siblings}
          {run}
          open={(resource) => open(item.id, resource)}
          ondelete={() => remove(item)}
          {onpick}
          {onclose}
        />
      {/key}
    {:else}
      <button class="x" title={t("Close")} aria-label={t("Close")} onclick={onclose}><X size={16} /></button>
    {/if}
  </section>
</div>

<style>
  .sw {
    display: grid;
    grid-template-columns: 270px minmax(0, 1fr);
    height: 100%;
    min-height: 0;
  }
  .left {
    display: flex;
    flex-direction: column;
    min-height: 0;
    border-right: 1px solid var(--sx-chrome-divider);
    background: var(--sx-bg);
  }
  .tools {
    flex: none;
    display: grid;
    gap: 6px;
    padding: 8px 8px 6px;
    border-bottom: 1px solid var(--sx-line);
  }
  .find {
    display: flex;
    align-items: center;
    gap: 6px;
    height: 28px;
    padding: 0 8px;
    border: 1px solid var(--sx-line-strong);
    border-radius: var(--sx-radius-m);
    background: var(--sx-field, var(--sx-surface));
    color: var(--sx-ink-3);
  }
  .find input {
    flex: 1;
    min-width: 0;
    border: 0;
    background: none;
    outline: 0;
    color: var(--sx-ink);
    font: inherit;
    font-size: 13px;
  }
  .seg {
    display: flex;
    border: 1px solid var(--sx-line-strong);
    border-radius: var(--sx-radius-m);
    overflow: hidden;
  }
  .seg button {
    flex: 1;
    border: 0;
    background: none;
    color: var(--sx-ink-2);
    font: inherit;
    font-size: 11.5px;
    padding: 3px 0;
  }
  .seg button + button {
    border-left: 1px solid var(--sx-line-strong);
  }
  .seg button.on {
    background: var(--sx-accent-soft);
    color: var(--sx-accent-ink);
  }
  .lists {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 6px 6px 10px;
  }
  .gh {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: 14px 6px 4px;
    padding-top: 10px;
    border-top: 1px solid var(--sx-line);
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: var(--sx-ink-2);
  }
  .gh:first-child {
    margin-top: 4px;
    padding-top: 0;
    border-top: 0;
  }
  .gh :global(svg) {
    color: var(--sx-accent-ink);
  }
  .gh .n {
    margin-left: auto;
    font-weight: 500;
    letter-spacing: 0;
    color: var(--sx-ink-3);
  }
  .sl {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    width: 100%;
    text-align: left;
    border: 0;
    background: none;
    color: var(--sx-ink);
    font: inherit;
    padding: 5px 8px;
    border-radius: var(--sx-radius-m);
  }
  .sl:hover {
    background: var(--sx-hover, var(--sx-surface));
  }
  /* Only the entry being edited stands out (INHALT 3.3). */
  .sl.on,
  .sl.on:hover {
    background: var(--sx-accent-soft);
    box-shadow: inset 3px 0 0 var(--sx-accent);
  }
  .b {
    flex: none;
    display: inline-grid;
    place-items: center;
    font-size: 11px;
  }
  .tx {
    flex: 1;
    min-width: 0;
    display: grid;
    padding-top: 2px;
  }
  .tt,
  .pv {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .tt {
    font-size: 13.5px;
  }
  .sl.on .tt {
    font-weight: 600;
    color: var(--sx-accent-ink);
  }
  .pv {
    font-size: 12px;
    color: var(--sx-ink-3);
  }
  .pv.point::before {
    content: "· ";
  }
  .none {
    margin: 12px 10px;
    font-size: 12.5px;
    color: var(--sx-ink-3);
  }
  .status {
    flex: none;
    display: flex;
    align-items: center;
    gap: 12px;
    height: 28px;
    padding: 0 12px;
    border-top: 1px solid var(--sx-line-strong);
    font-size: 11.5px;
    color: var(--sx-ink-3);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .right {
    position: relative;
    min-width: 0;
    min-height: 0;
    overflow: hidden;
  }
  .x {
    position: absolute;
    top: 8px;
    right: 8px;
    display: inline-grid;
    place-items: center;
    border: 0;
    background: none;
    color: var(--sx-ink-2);
    padding: 6px;
  }
</style>

<script lang="ts">
  // Ideas (docs/KONZEPT.md 6.2, plan 2.2): cards, newest first, with a quiet age. Each shows at most
  // three bullets of the note and "+n more", its resources and the checklist progress. A line at the
  // bottom adds a brainstorm thought with Enter (a link becomes a resource); the buttons send the idea
  // on: into focus or to the end of "Then"; the bin deletes it.
  import { Lightbulb, Link, Maximize2, Trash2 } from "@lucide/svelte";
  import { ageLabel, bullets, sinceLabel } from "../format";
  import { t } from "../i18n";
  import { icons } from "../places";
  import { withKey } from "../keys";
  import type { Act, Item } from "../types";
  import Chip from "./Chip.svelte";

  let {
    items,
    run,
    open,
    onelaborate,
  }: {
    items: Item[];
    run: (change: Act, message?: string) => Promise<boolean>;
    open: (id: string, resource: string) => void;
    onelaborate: (id: string) => void;
  } = $props();

  /** Tasks set aside from focus: the longest set aside first, so nothing goes stale (D58). */
  const parked = $derived(
    items
      .filter((i) => i.state === "idea" && i.parked_at)
      .sort((a, b) => (a.parked_at ?? "").localeCompare(b.parked_at ?? "")),
  );
  const ideas = $derived(
    items.filter((i) => i.state === "idea" && !i.parked_at).sort((a, b) => b.created_at.localeCompare(a.created_at)),
  );
  let drafts = $state<Record<string, string>>({});

  /** The title, or the first bullet if the idea has none (it then does not repeat in the bullets). */
  const parts = (item: Item) => {
    const all = bullets(item.note);
    const untitled = !item.title.trim();
    return { title: untitled ? (all[0] ?? t("Untitled")) : item.title, rest: untitled ? all.slice(1) : all };
  };

  async function add(item: Item) {
    const text = (drafts[item.id] ?? "").trim();
    if (text && (await run({ kind: "brainstorm", id: item.id, text }))) drafts[item.id] = "";
  }
</script>

{#if parked.length}
  <section class="parked" aria-label={t("Set aside")}>
    <h2>{t("Set aside")}<span class="n">{parked.length}</span></h2>
    <ul role="list">
      {#each parked as item (item.id)}
        <li class="prow" data-drop={item.id}>
          <span class="pt" title={item.title}>{item.title}</span>
          <span class="pm">
            {#if item.resources.length}<Link size={12} />{item.resources.length}{/if}
            {#if item.checklist.length}
              <span>{item.checklist.filter((c) => c.done).length}/{item.checklist.length}</span>
            {/if}
            <span class="age">{sinceLabel(item.parked_at ?? item.updated_at)}</span>
          </span>
          <span class="ptools">
            <button class="pb" title={t("Elaborate")} aria-label={t("Elaborate")} onclick={() => onelaborate(item.id)}>
              <Maximize2 size={14} />
            </button>
            <button
              class="pb"
              title={t("It is still an idea")}
              aria-label={t("It is still an idea")}
              onclick={() => run({ kind: "unpark", id: item.id }, t("Now an ordinary idea"))}
            >
              <Lightbulb size={14} />
            </button>
            <button
              class="pb"
              title={t("To the end of “Then”")}
              aria-label={t("To the end of “Then”")}
              onclick={() => run({ kind: "send_to", id: item.id, to: "focus" }, t("Put at the end of “Then”"))}
            >
              <icons.end size={14} />
            </button>
            <button
              class="pb run"
              title={t("Take into focus")}
              aria-label={t("Take into focus")}
              onclick={() => run({ kind: "start", id: item.id }, t("In focus"))}
            >
              <icons.now size={14} />
            </button>
          </span>
        </li>
      {/each}
    </ul>
  </section>
{/if}
{#if ideas.length === 0 && parked.length === 0}
  <div class="empty">
    <p><b>{t("No ideas yet.")}</b><br />{t("Alt ⏎ in the quick entry saves a thought as idea.")}</p>
  </div>
{:else if ideas.length}
  <ul role="list">
    {#each ideas as item (item.id)}
      {@const p = parts(item)}
      <li class="idea" data-drop={item.id}>
        <div class="top">
          <h3>{p.title}</h3>
          <span class="age">{ageLabel(item.created_at)}</span>
          <button
            class="expand"
            title={withKey(t("Elaborate"), "Ctrl+E")}
            aria-label={t("Elaborate")}
            onclick={() => onelaborate(item.id)}
          >
            <Maximize2 size={13} />
          </button>
          <button
            class="expand"
            title={t("Delete idea")}
            aria-label={t("Delete idea")}
            onclick={() => run({ kind: "delete", id: item.id }, t("Idea deleted"))}
          >
            <Trash2 size={13} />
          </button>
        </div>
        {#if p.rest.length}
          <ul class="pts" role="list">
            {#each p.rest.slice(0, 3) as point, i (i)}<li>{point}</li>{/each}
          </ul>
          {#if p.rest.length > 3}<div class="more">{t("{n} more", { n: p.rest.length - 3 })}</div>{/if}
        {/if}
        {#if item.resources.length || item.checklist.length}
          <div class="meta">
            {#each item.resources.slice(0, 3) as r (r.id)}
              <Chip resource={r} onopen={() => open(item.id, r.id)} />
            {/each}
            {#if item.resources.length > 3}<span class="n"><Link size={12} />+{item.resources.length - 3}</span>{/if}
            {#if item.checklist.length}
              <span class="n">{item.checklist.filter((c) => c.done).length}/{item.checklist.length}</span>
            {/if}
          </div>
        {/if}
        <input
          class="brain"
          bind:value={drafts[item.id]}
          placeholder={t("+ Add a brainstorm thought …")}
          aria-label={t("Add a brainstorm thought")}
          onkeydown={(e) => {
            if (e.key === "Enter" && !e.isComposing) void add(item);
          }}
        />
        <div class="acts">
          <button class="primary" onclick={() => run({ kind: "start", id: item.id }, t("In focus"))}>
            <icons.now size={13} />{t("Take into focus")}
          </button>
          <button
            title={t("To the end of “Then”")}
            onclick={() => run({ kind: "send_to", id: item.id, to: "focus" }, t("Put at the end of “Then”"))}
          >
            <icons.end size={13} />{t("Then")}
          </button>
        </div>
      </li>
    {/each}
  </ul>
{/if}

<style>
  .parked h2 {
    display: flex;
    gap: 8px;
    align-items: baseline;
    margin: 12px 16px 2px;
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.1em;
    text-transform: uppercase;
    color: var(--sx-ink-2);
  }
  .parked .n {
    color: var(--sx-accent-ink);
  }
  .prow {
    display: flex;
    align-items: center;
    gap: 10px;
    height: 44px;
    padding: 0 10px 0 16px;
    border-bottom: 1px solid var(--sx-line);
  }
  .prow:hover {
    background: var(--sx-hover);
  }
  .pt {
    flex: 1;
    font-family: var(--tq-words);
    font-size: 15px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .pm {
    display: flex;
    gap: 6px;
    align-items: center;
    font-size: 12px;
    color: var(--sx-ink-3);
    white-space: nowrap;
  }
  .ptools {
    display: flex;
    opacity: 0;
  }
  .prow:hover .ptools,
  .prow:has(:focus-visible) .ptools {
    opacity: 1;
  }
  .pb {
    width: 28px;
    height: 28px;
    display: grid;
    place-items: center;
    border: 0;
    background: none;
    color: var(--sx-ink-2);
    border-radius: var(--sx-radius-m);
  }
  .pb:hover {
    background: var(--sx-hover);
    color: var(--sx-ink);
  }
  .pb.run {
    color: var(--sx-accent-ink);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .idea {
    margin: 10px 14px;
    padding: 10px 12px 10px;
    background: var(--sx-surface);
    border: 1px solid var(--sx-line);
    border-radius: var(--sx-radius-l);
  }
  .top {
    display: flex;
    gap: 10px;
    align-items: baseline;
  }
  h3 {
    flex: 1;
    margin: 0;
    font-size: 14.5px;
    font-weight: 600;
    line-height: 1.3;
  }
  .age {
    font-size: 11.5px;
    color: var(--sx-ink-3);
    white-space: nowrap;
  }
  .expand {
    display: inline-grid;
    place-items: center;
    border: 0;
    background: none;
    color: var(--sx-ink-3);
    padding: 2px;
    border-radius: var(--sx-radius-m);
    align-self: center;
  }
  .expand:hover {
    color: var(--sx-accent-ink);
  }
  .pts {
    margin-top: 6px;
    display: grid;
    gap: 2px;
    font-size: 13px;
    color: var(--sx-ink-2);
  }
  .pts li::before {
    content: "• ";
  }
  .more {
    margin-top: 2px;
    font-size: 12px;
    color: var(--sx-ink-3);
  }
  .meta {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    align-items: center;
    margin-top: 8px;
  }
  .n {
    display: inline-flex;
    gap: 3px;
    align-items: center;
    font-size: 12px;
    color: var(--sx-ink-2);
  }
  .brain {
    width: 100%;
    box-sizing: border-box;
    margin-top: 8px;
    font: inherit;
    font-size: 13px;
    background: var(--sx-field);
    color: var(--sx-ink);
    border: 1px dashed var(--sx-line-strong);
    border-radius: var(--sx-radius-l);
    padding: 5px 8px;
  }
  .brain:focus {
    outline: 0;
    border-style: solid;
    border-color: var(--sx-accent);
  }
  .acts {
    display: flex;
    gap: 8px;
    margin-top: 8px;
  }
  .acts button {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    border: 1px solid var(--sx-line-strong);
    background: var(--sx-field);
    color: var(--sx-ink);
    border-radius: var(--sx-radius-l);
    padding: 4px 11px;
    font-size: 12.5px;
  }
  .acts button:hover {
    border-color: var(--sx-accent);
  }
  .acts .primary {
    color: var(--sx-accent-ink);
    font-weight: 600;
  }
  .empty {
    display: grid;
    justify-items: center;
    text-align: center;
    padding: 48px 24px;
    color: var(--sx-ink-2);
  }
  .empty p {
    margin: 0;
    max-width: 34ch;
  }
  .empty b {
    color: var(--sx-ink);
  }
  /* The user's words in the serif (D52, Tasqlet-Android A37). */
  h3,
  .idea li {
    font-family: var(--tq-words);
  }
</style>

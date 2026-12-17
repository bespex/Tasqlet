<script lang="ts">
  // One line of a list (docs/KONZEPT.md 6.1): grip, number, title, indicators; the tools only appear on
  // hover, selection or keyboard focus, as Maillet's quick actions. A double click opens the entry. The queue around it (`Queue.svelte`) is a `listbox`
  // and handles the keys.
  import type { Snippet } from "svelte";
  import { GripVertical } from "@lucide/svelte";
  import { t } from "../i18n";
  import type { PreviewLine } from "../format";
  import Badge from "./Badge.svelte";

  let {
    id,
    num,
    title,
    icon,
    done = 0,
    total = 0,
    selected = false,
    dragging = false,
    preview = [],
    indicators,
    tools,
    onselect,
    onopen,
    ongrip,
  }: {
    id: string;
    num: number;
    title: string;
    /** An emoji the title starts with: it takes the number's place, `title` is the rest. */
    icon?: string;
    /** Ticked and all steps, for the ring around the badge. */
    done?: number;
    total?: number;
    selected?: boolean;
    /** This row is being dragged. */
    dragging?: boolean;
    /** Up to two small lines under the title, as the preview of a mail in Maillet (D62). */
    preview?: PreviewLine[];
    indicators?: Snippet;
    tools?: Snippet;
    onselect?: () => void;
    /** Double click: open the entry. */
    onopen?: () => void;
    /** Pointer went down on the grip (sorting by pointer, not by HTML5 drag and drop). */
    ongrip?: (e: PointerEvent) => void;
  } = $props();
</script>

<!-- svelte-ignore a11y_click_events_have_key_events -->
<div
  class="row"
  class:sel={selected}
  class:dragging
  data-id={id}
  data-drop={id}
  role="option"
  aria-selected={selected}
  tabindex={selected ? 0 : -1}
  onclick={onselect}
  ondblclick={onopen}
  onfocus={onselect}
>
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <span class="grip" title={t("Drag to sort (Alt+↑/↓)")} onpointerdown={ongrip}><GripVertical size={16} /></span>
  <Badge {num} {icon} {done} {total} />
  <span class="main">
    <span class="rt" {title}>{title}</span>
    {#each preview as line, i (i)}
      <span class="pv" class:point={line.point}>{line.text}</span>
    {/each}
  </span>
  {#if indicators}<span class="ind">{@render indicators()}</span>{/if}
  {#if tools}<span class="tools">{@render tools()}</span>{/if}
</div>

<style>
  /* As a mail in Maillet's lists: the title, below it the preview small and grey; lines only from the text. */
  .row {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 8px 10px 8px 6px;
    min-height: 44px;
    box-sizing: border-box;
    outline: 0;
    color: var(--tq-row-ink);
  }
  .row:hover,
  .row.sel {
    background: var(--sx-hover);
    color: var(--sx-ink);
  }
  .row:focus-visible,
  .row.sel {
    box-shadow: inset 2px 0 0 var(--sx-accent);
  }
  /* The hairline begins where the text begins (grip, badge and gaps: 66 px), as in Maillet. */
  .row::after {
    content: "";
    position: absolute;
    left: 66px;
    right: 0;
    bottom: 0;
    border-bottom: 1px solid var(--sx-line);
    pointer-events: none;
  }
  .row {
    position: relative;
  }
  .row.dragging {
    opacity: 0.45;
  }
  .grip {
    touch-action: none;
    color: var(--sx-ink-3);
    cursor: grab;
    display: grid;
    place-items: center;
    width: 18px;
    opacity: 0;
  }
  .main {
    flex: 1;
    min-width: 0;
    display: grid;
    margin-left: 4px;
  }
  .rt,
  .pv {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .rt {
    font-family: var(--tq-words);
    font-size: 15px;
  }
  .pv {
    font-size: 12.5px;
    line-height: 18px;
    color: var(--sx-ink-2);
  }
  .pv:first-of-type {
    margin-top: 1px;
  }
  /* A step or bullet: a small point, never a box (nothing to tick here). */
  .pv.point::before {
    content: "•";
    display: inline-block;
    width: 12px;
    color: var(--sx-ink-3);
  }
  .ind {
    display: flex;
    gap: 6px;
    align-items: center;
    font-size: 12px;
    color: var(--sx-ink-2);
  }
  .tools {
    display: flex;
    opacity: 0;
  }
  .row:hover .tools,
  .row:hover .grip,
  .row.sel .tools,
  .row.sel .grip,
  .row:has(:focus-visible) .tools,
  .row:has(:focus-visible) .grip {
    opacity: 1;
  }
</style>

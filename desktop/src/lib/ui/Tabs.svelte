<script lang="ts">
  // Header of the popover (D41, D54): the logo at the left opens the search as on the phone, the views
  // Im Blick and Ideen are one switch in the middle (each with its symbol, D45; a count only where things
  // flow, D53), the tools of every be spex tray app at the right: the coffee break (D62), settings, pin. With the quick entry
  // below it, it floats over the content with Qiew's shadow instead of a dividing line (D52).
  import { Coffee, Pin, Settings } from "@lucide/svelte";
  import { t } from "../i18n";
  import { withKey } from "../keys";
  import { icons } from "../places";
  import Logo from "./Logo.svelte";

  type Tab = { id: string; label: string; count?: number; icon?: typeof Pin };

  let {
    tabs,
    active,
    onselect,
    onsearch,
    searching = false,
    onsettings,
    pinned = false,
    onpin,
    pausing = false,
    onpause,
    working = false,
    onwork,
  }: {
    tabs: Tab[];
    active: string;
    onselect: (id: string) => void;
    onsearch?: () => void;
    searching?: boolean;
    onsettings?: () => void;
    pinned?: boolean;
    onpin?: () => void;
    /** The coffee break is shown. */
    pausing?: boolean;
    onpause?: () => void;
    /** The workspace is open (D66). */
    working?: boolean;
    /** Opens the workspace: all tasks and ideas for writing; its symbol sits beside the switch. */
    onwork?: () => void;
  } = $props();
</script>

<div class="tabs sx-chrome">
  <div class="left"><Logo open={searching} onclick={onsearch} /></div>
  <div class="mid">
    <div class="switch" role="tablist">
      {#each tabs as tab, i (tab.id)}
        <button
          class="tab"
          title={withKey(tab.label, `Ctrl+${i + 1}`)}
          class:on={tab.id === active}
          role="tab"
          aria-selected={tab.id === active}
          onclick={() => onselect(tab.id)}
        >
          {#if tab.icon}<tab.icon size={15} />{/if}
          {tab.label}
          {#if tab.count !== undefined}<span class="n">{tab.count}</span>{/if}
        </button>
      {/each}
    </div>
    {#if onwork}
      <button
        class="ib"
        class:on={working}
        aria-pressed={working}
        title={withKey(t("Workspace: write on all tasks and ideas"), "Ctrl+E")}
        aria-label={t("Workspace")}
        onclick={onwork}
      >
        <icons.work size={16} />
      </button>
    {/if}
  </div>
  <div class="right">
    {#if onpause}
      <button
        class="ib"
        class:on={pausing}
        aria-pressed={pausing}
        title={withKey(pausing ? t("Continue") : t("Coffee break"), "Ctrl+P")}
        aria-label={t("Coffee break")}
        onclick={onpause}
      >
        <Coffee size={16} />
      </button>
    {/if}
    {#if onsettings}
      <button class="ib" title={t("Settings")} aria-label={t("Settings")} onclick={onsettings}>
        <Settings size={16} />
      </button>
    {/if}
    {#if onpin}
      <button
        class="ib"
        class:on={pinned}
        aria-pressed={pinned}
        title={pinned
          ? t("Pinned: stays in front when you click elsewhere")
          : t("Pin: stay in front when you click elsewhere")}
        aria-label={t("Pin")}
        onclick={onpin}
      >
        <Pin size={16} />
      </button>
    {/if}
  </div>
</div>

<style>
  /* Both sides are equally wide, so the switch sits in the true middle. */
  .tabs {
    position: relative;
    z-index: 4;
    display: grid;
    grid-template-columns: 1fr auto 1fr;
    align-items: center;
    gap: 12px;
    padding: 8px 10px 6px;
  }
  .left,
  .right {
    display: flex;
    align-items: center;
    gap: 2px;
  }
  .right {
    justify-content: flex-end;
  }
  .mid {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  /* One rail for the views: what belongs together, set off from the logo and the tools. */
  .switch {
    display: flex;
    gap: 2px;
    padding: 3px;
    background: var(--sx-field);
    border: 1px solid var(--sx-line);
    border-radius: calc(var(--sx-radius-l) + 3px);
  }
  .tab {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 7px;
    min-width: 104px;
    border: 1px solid transparent;
    background: none;
    padding: 4px 14px;
    border-radius: var(--sx-radius-l);
    color: var(--sx-ink-2);
    font-weight: 500;
    white-space: nowrap;
  }
  .tab:hover {
    background: var(--sx-hover);
    color: var(--sx-ink);
  }
  /* The open view: a raised tile on the rail, its symbol and count in the accent. */
  .tab.on {
    background: var(--sx-surface);
    border-color: var(--sx-line-strong);
    box-shadow: 0 1px 3px -1px var(--sx-shadow);
    color: var(--sx-ink);
    font-weight: 600;
  }
  .tab.on :global(svg),
  .tab.on .n {
    color: var(--sx-accent-ink);
  }
  .n {
    font-size: 12px;
    font-weight: 600;
    color: var(--sx-ink-2);
    font-variant-numeric: tabular-nums;
  }
  .ib {
    width: 30px;
    height: 30px;
    display: inline-grid;
    place-items: center;
    border: 1px solid transparent;
    background: none;
    border-radius: var(--sx-radius-l);
    color: var(--sx-ink-2);
  }
  .ib:hover {
    background: var(--sx-hover);
    color: var(--sx-ink);
  }
  .ib.on {
    color: var(--sx-accent-ink);
    background: var(--sx-accent-soft);
  }
</style>

<script lang="ts">
  // Header of the popover (D41, kit K9): the name as on the phone, tabs Im Blick and Ideen (each with its symbol, D45), a
  // count only where things flow (Im Blick, D53), then the tools in the order every be spex tray app uses: search | pin, settings. With the
  // quick entry below it, it floats over the content with Qiew's shadow instead of a dividing line (D52).
  import { Pin, Search, Settings } from "@lucide/svelte";
  import { t } from "../i18n";
  import { withKey } from "../keys";

  type Tab = { id: string; label: string; count?: number; icon?: typeof Pin };

  let {
    tabs,
    active,
    onselect,
    onsearch,
    onsettings,
    pinned = false,
    onpin,
  }: {
    tabs: Tab[];
    active: string;
    onselect: (id: string) => void;
    onsearch?: () => void;
    onsettings?: () => void;
    pinned?: boolean;
    onpin?: () => void;
  } = $props();
</script>

<div class="tabs sx-chrome" role="tablist">
  <span class="brand" aria-hidden="true">TASQLET</span>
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
  <span class="sp"></span>
  {#if onsearch}
    <button class="ib" title={withKey(t("Search"), "Ctrl+F")} aria-label={t("Search")} onclick={onsearch}>
      <Search size={16} />
    </button>
  {/if}
  {#if onsearch && (onpin || onsettings)}<span class="part" aria-hidden="true"></span>{/if}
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
  {#if onsettings}
    <button class="ib" title={t("Settings")} aria-label={t("Settings")} onclick={onsettings}>
      <Settings size={16} />
    </button>
  {/if}
</div>

<style>
  .tabs {
    position: relative;
    z-index: 4;
    display: flex;
    align-items: center;
    gap: 2px;
    padding: 9px 10px 7px;
  }
  /* The name, spaced, with a short accent stroke below: the head of every be spex phone app. */
  .brand {
    position: relative;
    flex: none;
    margin: 0 14px 0 8px;
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 3px;
    color: var(--sx-ink-2);
  }
  .brand::after {
    content: "";
    position: absolute;
    left: 0;
    bottom: -6px;
    width: 14px;
    height: 2px;
    border-radius: 2px;
    background: var(--sx-accent);
  }
  .part {
    width: 1px;
    height: 16px;
    margin: 0 4px;
    background: var(--sx-line);
  }
  .tab {
    position: relative;
    display: flex;
    align-items: center;
    gap: 7px;
    border: 0;
    background: none;
    padding: 7px 11px;
    border-radius: var(--sx-radius-l);
    color: var(--sx-ink-2);
    font-weight: 500;
    white-space: nowrap;
  }
  .tab:hover {
    background: var(--sx-hover);
    color: var(--sx-ink);
  }
  /* The open tab: no box, a short accent stroke below and the count in the accent. */
  .tab.on {
    color: var(--sx-ink);
    font-weight: 600;
  }
  .tab.on::after {
    content: "";
    position: absolute;
    left: 50%;
    bottom: -3px;
    width: 18px;
    height: 2.5px;
    margin-left: -9px;
    border-radius: 2px;
    background: var(--sx-accent);
  }
  .tab.on .n {
    color: var(--sx-accent-ink);
  }
  .n {
    font-size: 12px;
    font-weight: 600;
    color: var(--sx-ink-2);
    font-variant-numeric: tabular-nums;
  }
  .sp {
    flex: 1;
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

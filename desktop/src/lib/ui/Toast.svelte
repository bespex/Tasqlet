<script lang="ts">
  // The feedback line (docs/KONZEPT.md 7.1): inverted (ink as surface), so it suits every theme.
  import { Undo2 } from "@lucide/svelte";
  import { t } from "../i18n";
  import { hideToast, toast, type ToastMessage } from "../toast.svelte";

  /** A fixed message instead of the shared one (components page). */
  let { message }: { message?: ToastMessage } = $props();
  const shown = $derived(message ?? toast.current);

  function more() {
    const run = shown?.more?.run;
    if (!message) hideToast();
    run?.();
  }
  function undo() {
    const run = shown?.undo;
    if (!message) hideToast();
    run?.();
  }
</script>

{#if shown}
  <div class="toast" class:fixed={!!message} role="status">
    {#if shown.badge}<b class="badge">{shown.badge}</b>{/if}
    <span>{shown.text}</span>
    {#if shown.more}
      <button class="more" onclick={more}>{shown.more.label}</button>
    {/if}
    {#if shown.undo}
      <button onclick={undo}><Undo2 size={14} />{t("Undo")}</button>
    {/if}
  </div>
{/if}

<style>
  .toast {
    position: absolute;
    left: 14px;
    right: 14px;
    bottom: 60px;
    display: flex;
    align-items: center;
    gap: 10px;
    background: var(--sx-ink);
    color: var(--sx-bg);
    border-radius: var(--sx-radius-l);
    padding: 9px 10px 9px 14px;
    font-size: 13px;
    box-shadow: 0 10px 30px rgba(0, 0, 0, 0.3);
    z-index: 7;
    color-scheme: var(--sx-scheme-inv);
  }
  .toast.fixed {
    position: static;
  }
  span {
    flex: 1;
  }
  .badge {
    background: var(--sx-ai);
    color: var(--sx-on-ai);
    border-radius: var(--sx-radius-s);
    padding: 1px 6px;
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.04em;
  }
  button {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    background: color-mix(in srgb, var(--sx-bg) 16%, transparent);
    border: 0;
    color: var(--sx-bg);
    border-radius: var(--sx-radius-m);
    padding: 5px 9px;
    font-weight: 600;
    white-space: nowrap;
  }
</style>

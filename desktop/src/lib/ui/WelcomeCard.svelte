<script lang="ts">
  // First-run welcome card for Tasqlet Desktop (T75): asked once per device, never nags again.
  import { t } from "../i18n";

  let {
    wayland = false,
    onfinish,
    onopenSettings,
  }: {
    wayland?: boolean;
    onfinish: (autostart: boolean) => void;
    onopenSettings: () => void;
  } = $props();

  let autostart = $state(false);
  let copied = $state(false);

  async function copyToggle() {
    try {
      await navigator.clipboard.writeText("tasqlet --toggle");
      copied = true;
      setTimeout(() => (copied = false), 2000);
    } catch {
      // Clipboard unavailable – user can still copy the command manually.
    }
  }
</script>

<article class="welcome-card" aria-label={t("Welcome to Tasqlet")}>
  <div class="kicker">{t("Quick question")}</div>
  <div class="title">{t("Nice to have things calmer.")}</div>
  <p class="lead">
    {t("Tasqlet waits in your tray – one task in focus, everything else can wait.")}
  </p>

  <label class="opt">
    <input type="checkbox" bind:checked={autostart} />
    <span>{t("Start Tasqlet at login")}</span>
  </label>

  {#if wayland}
    <p class="tip">
      {t("On Wayland, bind")} <code>tasqlet --toggle</code>
      {t("to a system shortcut.")}
      <button class="inline" type="button" onclick={copyToggle}>
        {copied ? t("✓ Copied") : t("Copy command")}
      </button>
    </p>
  {:else}
    <p class="tip">
      {t("Call Tasqlet anytime with a key:")}
      <button class="inline" type="button" onclick={onopenSettings}>{t("Set shortcut")}</button>
    </p>
  {/if}

  <div class="actions">
    <button type="button" onclick={() => onfinish(false)}>{t("Not now")}</button>
    <button class="primary" type="button" onclick={() => onfinish(autostart)}>
      {autostart ? t("Apply") : t("Got it")}
    </button>
  </div>
</article>

<style>
  .welcome-card {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 12px 14px;
    border: 1px solid var(--sx-line-strong, var(--sx-line));
    border-radius: var(--sx-radius-l, 12px);
    background: var(--sx-raised, var(--sx-surface));
  }
  .kicker {
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.04em;
    text-transform: uppercase;
    color: var(--sx-ink-2);
  }
  .title {
    font-weight: 650;
    font-size: 14px;
  }
  .lead,
  .tip {
    margin: 0;
    font-size: 12.5px;
    color: var(--sx-ink-2);
    line-height: 1.45;
  }
  .opt {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: 13px;
    min-height: 28px;
    cursor: pointer;
  }
  .opt input {
    accent-color: var(--sx-accent);
  }
  .inline {
    border: 0;
    background: none;
    color: var(--sx-accent-ink, var(--sx-accent));
    font: inherit;
    font-weight: 600;
    padding: 0 4px;
    cursor: pointer;
  }
  .inline:hover {
    text-decoration: underline;
  }
  .actions {
    display: flex;
    justify-content: flex-end;
    gap: 6px;
    margin-top: 4px;
  }
  .actions button {
    padding: 5px 12px;
    border: 0;
    border-radius: var(--sx-radius-m, 8px);
    background: none;
    color: var(--sx-ink-2);
    font: inherit;
    font-size: 13px;
    cursor: pointer;
  }
  .actions button.primary {
    color: var(--sx-accent-ink, var(--sx-accent));
    font-weight: 600;
  }
  .actions button:hover {
    background: var(--sx-hover, var(--sx-surface));
  }
</style>

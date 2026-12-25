<script lang="ts">
  // Clearing old finished entries (D78): choose an age, see how many it is, delete, undo. Only by hand;
  // what is old and what goes is decided in the core.
  import { onMount } from "svelte";
  import { clearDone, oldDone, undoClearDone, watchChanged } from "../backend";
  import { t } from "../i18n";
  import type { Age, OldDone } from "../types";

  const label = (age: Age): string =>
    ({
      year: t("1 year"),
      six_months: t("6 months"),
      three_months: t("3 months"),
      month: t("1 month"),
      week: t("1 week"),
    })[age];

  let counts = $state<OldDone[]>([]);
  let age = $state<Age>("year");
  let cleared = $state<{ count: number; version: number } | null>(null);
  let problem = $state("");
  let busy = $state(false);
  const count = $derived(counts.find((c) => c.age === age)?.count ?? 0);

  const load = () => oldDone().then((c) => void (counts = c));
  onMount(() => {
    void load();
    const stop = watchChanged(() => void load());
    return () => void stop.then((f) => f());
  });

  async function guard(job: () => Promise<void>) {
    problem = "";
    busy = true;
    try {
      await job();
    } catch (e) {
      problem = String(e);
    }
    await load();
    busy = false;
  }
  const clear = () =>
    guard(async () => {
      cleared = null;
      cleared = await clearDone(age);
    });
  function back() {
    const version = cleared?.version;
    if (version === undefined) return;
    cleared = null;
    void guard(() =>
      undoClearDone(version).catch(() => {
        throw t("No longer possible: something else was changed since. The archive copy still has the entries.");
      }),
    );
  }
</script>

<section class="card" aria-labelledby="cleanup-title">
  <div class="head">
    <h3 id="cleanup-title">{t("Delete old finished entries")}</h3>
    <div class="seg" role="group" aria-label={t("Older than")}>
      {#each counts as c (c.age)}
        <button
          class:on={age === c.age}
          aria-pressed={age === c.age}
          onclick={() => {
            age = c.age;
            cleared = null;
          }}
        >
          {label(c.age)}
        </button>
      {/each}
    </div>
  </div>
  <div class="sub" aria-live="polite">
    {#if cleared}
      <span>{t("Deleted: {n}", { n: cleared.count })}</span>
      <button onclick={back} disabled={busy}>{t("Undo")}</button>
    {:else}
      <span>{t("Finished longer ago than {age}: {n}", { age: label(age), n: count })}</span>
      <button onclick={clear} disabled={busy || count === 0}>{t("Delete")}</button>
    {/if}
  </div>
  {#if problem}<p class="hint warn" role="alert">{problem}</p>{/if}
  <p class="hint">
    {t(
      "Tasks and ideas stay. With sync, the entries go on all devices. A copy of the archive is kept in “archive/backups” in the data folder.",
    )}
  </p>
</section>

<style>
  /* The card of the settings (SettingsView), whose styles are scoped to it. */
  .card {
    background: var(--sx-surface);
    border: 1px solid var(--sx-line);
    border-radius: var(--sx-radius-l);
    padding: 14px 16px;
    margin-bottom: 12px;
    box-shadow: var(--sx-shadow-1);
  }
  .head,
  .sub {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    flex-wrap: wrap;
  }
  .sub {
    margin-top: 12px;
    font-size: 13px;
    min-height: 32px;
  }
  h3 {
    margin: 0;
    font-size: 14px;
  }
  button {
    font: inherit;
    font-size: 13px;
    font-weight: 550;
    color: var(--sx-ink);
    background: var(--sx-field);
    border: 1px solid var(--sx-line);
    border-radius: var(--sx-radius-m);
    padding: 6px 12px;
  }
  button:hover:not(:disabled) {
    border-color: var(--sx-accent);
  }
  button:disabled {
    opacity: 0.5;
  }
  .seg {
    display: inline-flex;
  }
  .seg button {
    border-radius: 0;
    margin-left: -1px;
  }
  .seg button:first-child {
    border-radius: var(--sx-radius-m) 0 0 var(--sx-radius-m);
    margin-left: 0;
  }
  .seg button:last-child {
    border-radius: 0 var(--sx-radius-m) var(--sx-radius-m) 0;
  }
  .seg .on {
    background: var(--sx-accent-soft);
    color: var(--sx-accent-ink);
    border-color: var(--sx-accent);
    position: relative;
    z-index: 1;
    font-weight: 650;
  }
  .hint {
    margin: 8px 0 0;
    font-size: 12px;
    color: var(--sx-ink-2);
  }
  .warn {
    color: var(--sx-warn, var(--sx-ink));
  }
</style>

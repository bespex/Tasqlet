<script lang="ts">
  // How much of each entry a list shows (INHALT 4.11, D64): only the title, one line, two lines of preview.
  // One choice for the popover and the workspace, kept with the view.
  import { t } from "../i18n";
  import { keepView, view, type Density } from "../view.svelte";

  const choices: { id: Density; label: () => string; lines: string }[] = [
    { id: "compact", label: () => t("Compact: only the title"), lines: "M2 4.5h12M2 8h12M2 11.5h12" },
    { id: "normal", label: () => t("Normal: one line of preview"), lines: "M2 3.5h12M2 6.5h8M2 10h12M2 13h8" },
    { id: "full", label: () => t("Full: two lines of preview"), lines: "M2 2.5h12M2 5h9M2 7.5h9M2 11h12M2 13.5h9" },
  ];
</script>

<span class="seg" role="group" aria-label={t("Density")}>
  {#each choices as c (c.id)}
    <button
      class:on={view.density === c.id}
      aria-pressed={view.density === c.id}
      title={c.label()}
      aria-label={c.label()}
      onclick={() => {
        view.density = c.id;
        keepView();
      }}
    >
      <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true">
        <path d={c.lines} stroke="currentColor" stroke-width="1.4" fill="none" />
      </svg>
    </button>
  {/each}
</span>

<style>
  .seg {
    display: inline-flex;
    border: 1px solid var(--sx-line);
    border-radius: var(--sx-radius-m);
    padding: 2px;
    gap: 1px;
  }
  button {
    display: grid;
    place-items: center;
    width: 24px;
    height: 20px;
    padding: 0;
    border: 0;
    background: none;
    border-radius: var(--sx-radius-s);
    color: var(--sx-ink-3);
  }
  button:hover {
    color: var(--sx-ink);
  }
  button.on {
    background: var(--sx-hover);
    color: var(--sx-ink);
  }
</style>

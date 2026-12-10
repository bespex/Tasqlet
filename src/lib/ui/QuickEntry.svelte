<script lang="ts">
  // Quick entry (docs/KONZEPT.md 3.1): focused when the popover opens. Shortcuts are recognised live
  // by the core and shown below the field; the legend lists the four keys from urgent to later.
  import { Calendar, File, Link, ListChecks, Mail, Plus, Text } from "@lucide/svelte";
  import { capture, parseQuick, undo } from "../backend";
  import { dateLabel } from "../format";
  import { t } from "../i18n";
  import { keyLabel } from "../keys";
  import { icons } from "../places";
  import { showToast } from "../toast.svelte";
  import type { CaptureKey, Captured, QuickEntry } from "../types";

  let { ondown }: { ondown?: () => void } = $props();

  let input: HTMLTextAreaElement;
  /** The field grows with its lines up to this height, then scrolls (D46). */
  const MAX_HEIGHT = 250;
  let text = $state("");
  let entry = $state<QuickEntry | null>(null);
  let asked = 0;

  /** Put the cursor into the field. */
  export function focus() {
    input?.focus();
  }

  /** Replace the text (pasting with no target, docs/KONZEPT.md 3.2) and focus the field. */
  export function setText(value: string) {
    text = value;
    void recognise();
    focus();
  }

  /** Fit the field to its lines. */
  function fit() {
    if (!input) return;
    // Empty, or not laid out yet (hidden window: no width, every word its own line): one line.
    if (!text.includes("\n") && (!text || input.clientWidth === 0)) {
      input.style.height = "";
      input.style.overflowY = "hidden";
      return;
    }
    input.style.height = "auto";
    input.style.height = `${Math.min(input.scrollHeight, MAX_HEIGHT)}px`;
    input.style.overflowY = input.scrollHeight > MAX_HEIGHT ? "auto" : "hidden";
  }
  $effect(() => {
    void text;
    fit();
  });
  // A width change (window shown, resized) wraps the text anew.
  $effect(() => {
    const watch = new ResizeObserver(() => fit());
    watch.observe(input);
    return () => watch.disconnect();
  });

  const steps = $derived(entry?.body.filter((l) => l.step).length ?? 0);
  const lines = $derived(entry?.body.filter((l) => !l.step).length ?? 0);

  async function recognise() {
    const mine = ++asked;
    const result = text.trim() ? await parseQuick(text) : null;
    if (mine === asked) entry = result;
  }

  function message(c: Captured): string {
    switch (c.placed) {
      case "now":
        return c.replaced ? t("Now in progress, the previous one is #2") : t("Now in progress");
      case "focus":
        return t("In focus at #{n}", { n: c.position ?? "?" });
      case "intermezzo":
        return t("Put into “In between”");
      case "idea":
        return t("Saved as idea");
      case "delegated":
        return t("Delegated to @{name}", { name: c.delegated_to ?? "" });
    }
  }

  async function save(key: CaptureKey) {
    if (!text.trim()) return;
    try {
      const saved = await capture(text, key);
      text = "";
      entry = null;
      showToast({ text: message(saved), undo: () => void undo() });
    } catch {
      // Nothing recognisable to save: leave the text as it is.
    }
  }

  /** The legend is clickable too (D47): each entry saves like its key. */
  const targets: { key: CaptureKey; keys: () => string; label: () => string; hint: () => string }[] = [
    {
      key: "now",
      keys: () => `${t("Ctrl")} ⇧ ⏎`,
      label: () => t("Now"),
      hint: () => t("Right away on #1 and in progress. The current task moves to #2."),
    },
    {
      key: "focus",
      keys: () => `${t("Ctrl")} ⏎`,
      label: () => t("Tasks"),
      hint: () => t("At the end of the tasks. What you are working on stays."),
    },
    {
      key: "intermezzo",
      keys: () => "Alt ⇧ ⏎",
      label: () => t("In between"),
      hint: () => t("Into the bar for small things in between"),
    },
    { key: "idea", keys: () => "Alt ⏎", label: () => t("Idea"), hint: () => t("Into the ideas, without urgency") },
  ];
  /** A click on the legend leaves the cursor in the field. */
  const keep = (e: MouseEvent) => e.preventDefault();
  /** "New line" by click: a line break where the cursor is. */
  function newLine() {
    const at = input.selectionStart ?? text.length;
    text = `${text.slice(0, input.selectionStart ?? at)}\n${text.slice(input.selectionEnd ?? at)}`;
    void recognise();
    requestAnimationFrame(() => input.setSelectionRange(at + 1, at + 1));
  }

  function onkeydown(e: KeyboardEvent) {
    // Saving always takes Ctrl or Alt (D48): Ctrl for tasks, Alt for the rest, Shift is the more
    // urgent of the two. Enter alone is a new line (the textarea does that itself).
    if (e.key === "Enter" && !e.isComposing && (e.ctrlKey || e.altKey)) {
      e.preventDefault();
      void save(e.ctrlKey ? (e.shiftKey ? "now" : "focus") : e.shiftKey ? "intermezzo" : "idea");
    } else if (e.key === "Escape" && text) {
      // Esc closes step by step: first the text, then the popover.
      e.stopPropagation();
      text = "";
      entry = null;
    } else if (e.key === "ArrowDown" && !text) {
      e.preventDefault();
      ondown?.();
    }
  }
</script>

<div class="qi sx-chrome">
  <label class="qbox">
    <Plus size={16} />
    <textarea
      bind:this={input}
      bind:value={text}
      oninput={recognise}
      {onkeydown}
      rows="1"
      autocomplete="off"
      spellcheck="false"
      aria-label={t("Quick entry")}
      title={t("⏎ new line: the first line is the title, the others the description, “- ” makes a step")}
      placeholder={t("Quick entry …")}></textarea>
    <kbd class="key">{keyLabel("Ctrl+L")}</kbd>
  </label>
  <div class="qhint">
    {#if entry && (entry.date || entry.delegate_to || entry.resources.length || entry.body.length)}
      <span class="rec">
        {t("recognised:")}
        {#if entry.date}<span class="dt"><Calendar size={13} />{dateLabel(entry.date)}</span>{/if}
        {#if entry.delegate_to}<span class="dt"><icons.delegated size={13} />@{entry.delegate_to}</span>{/if}
        {#if lines}<span class="dt"><Text size={13} />{t("Description")}</span>{/if}
        {#if steps}
          <span class="dt" title={t("For an idea: bullets of the note")}>
            <ListChecks size={13} />{steps === 1 ? t("1 step") : t("{n} steps", { n: steps })}
          </span>
        {/if}
        {#each entry.resources as r (r.target)}
          <span class="dt" title={r.target}>
            {#if r.type === "url"}<Link size={13} />{:else if r.type === "mail"}<Mail size={13} />{:else}<File
                size={13}
              />{/if}{r.shown}
          </span>
        {/each}
      </span>
    {/if}
    <!-- The keys only while typing, as quiet text without symbols (D47): that is when one is chosen. -->
    {#if text.trim()}
      {#if entry?.delegate_to}
        <button class="lg" onmousedown={keep} onclick={() => save("focus")}>
          <span class="k">{t("Ctrl")} ⏎ / Alt ⏎</span>{t("files it under Delegated")}
        </button>
      {:else}
        <span class="leg" title={t("From urgent to later")}>
          {#each targets as g, i (g.key)}
            {#if i}<i>·</i>{/if}
            <button
              class="lg"
              class:l1={g.key === "now"}
              title={g.hint()}
              onmousedown={keep}
              onclick={() => save(g.key)}
            >
              <span class="k">{g.keys()}</span>{g.label()}
            </button>
          {/each}
          <i>·</i>
          <button
            class="lg"
            title={t("⏎ new line: the first line is the title, the others the description, “- ” makes a step")}
            onmousedown={keep}
            onclick={newLine}
          >
            <span class="k">⏎</span>{t("New line")}
          </button>
        </span>
      {/if}
    {/if}
  </div>
</div>

<style>
  /* The foot of the head (tabs and quick entry): Qiew's shadow instead of a dividing line (D52). */
  .qi {
    position: relative;
    z-index: 4;
    padding: 6px 14px 12px;
    box-shadow: var(--tq-bar-shadow);
  }
  .qbox {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    background: var(--sx-surface);
    border: 1px solid color-mix(in srgb, var(--sx-line) 70%, transparent);
    border-radius: var(--sx-radius-l);
    padding: 0 11px;
    color: var(--sx-ink-2);
  }
  /* Its key, while it waits empty and without the focus (D52). */
  .key {
    display: none;
    align-self: center;
  }
  .qbox:not(:focus-within):has(textarea:placeholder-shown) .key {
    display: inline;
  }
  .qbox:focus-within {
    border-color: var(--sx-accent);
    box-shadow: 0 0 0 3px var(--sx-accent-soft);
  }
  .qbox > :global(svg) {
    flex: none;
    margin-top: 12px;
  }
  textarea {
    flex: 1;
    border: 0;
    background: none;
    outline: 0;
    padding: 10px 0;
    font: inherit;
    font-family: var(--tq-words);
    font-size: 15.5px;
    line-height: 1.4;
    color: var(--sx-ink);
    resize: none;
    overflow-y: hidden;
  }
  textarea::placeholder {
    color: var(--sx-ink-3);
    font-family: Inter, "Noto Sans", system-ui, sans-serif;
    font-size: 15px;
  }
  .qhint {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 10px;
    margin-top: 8px;
    font-size: 12px;
    color: var(--sx-ink-2);
    align-items: center;
  }
  .rec {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
    width: 100%;
    align-items: center;
  }
  .dt {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    font-size: 12px;
    color: var(--sx-ink-2);
    border: 1px solid var(--sx-line);
    border-radius: var(--sx-radius-l);
    padding: 2px 8px;
    white-space: nowrap;
  }
  .leg {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }
  .leg i {
    font-style: normal;
    color: var(--sx-ink-3);
  }
  .lg {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    white-space: nowrap;
    font: inherit;
    color: inherit;
    background: none;
    border: 0;
    padding: 2px 6px;
    margin: 0 -4px;
    border-radius: var(--sx-radius-m);
    cursor: pointer;
  }
  .lg:hover {
    background: var(--sx-hover);
    color: var(--sx-ink);
  }
  .lg.l1:hover {
    color: var(--sx-accent-ink);
  }
  .lg.l1 {
    color: var(--sx-accent-ink);
    font-weight: 600;
  }
  .k {
    color: var(--sx-ink-3);
    font-weight: 400;
    margin-right: 2px;
  }
  .qhint:empty {
    display: none;
  }
</style>

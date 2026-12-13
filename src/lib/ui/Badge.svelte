<script lang="ts">
  // The round badge at the start of a task's line, as on the phone (Tasqlet-Android A33): the place
  // in the queue, or the emoji the title starts with; a ring around it fills with the ticked steps.
  // `accent` is the badge of the task in progress.
  let {
    num,
    icon,
    done = 0,
    total = 0,
    accent = false,
    started = false,
    size = 26,
  }: {
    num: number;
    icon?: string;
    done?: number;
    total?: number;
    accent?: boolean;
    /** Begun earlier (D58): the left half of the disc is filled, nothing else changes. */
    started?: boolean;
    size?: number;
  } = $props();

  const r = $derived(size / 2 + 2);
  const box = $derived(size + 8);
  const length = $derived(2 * Math.PI * r);
</script>

<span class="badge" class:accent class:icon={!!icon} class:started style="--size:{size}px" aria-hidden="true">
  {icon ?? num}
  {#if total > 0}
    <svg class="ring" viewBox="0 0 {box} {box}" width={box} height={box}>
      <circle class="track" cx={box / 2} cy={box / 2} {r} />
      {#if done > 0}
        <circle
          class="fill"
          cx={box / 2}
          cy={box / 2}
          {r}
          stroke-dasharray="{(length * Math.min(done, total)) / total} {length}"
        />
      {/if}
    </svg>
  {/if}
</span>

<style>
  .badge {
    position: relative;
    flex: none;
    display: grid;
    place-items: center;
    width: var(--size);
    height: var(--size);
    border-radius: 50%;
    background: var(--sx-surface);
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--sx-line) 70%, transparent);
    color: var(--sx-ink-2);
    font-size: 12px;
    font-weight: 700;
    font-variant-numeric: tabular-nums;
    line-height: 1;
  }
  .badge.icon {
    font-size: calc(var(--size) * 0.55);
    font-weight: 400;
  }
  .badge.started:not(.accent) {
    background: linear-gradient(
      90deg,
      color-mix(in srgb, var(--sx-accent) 30%, var(--sx-surface)) 50%,
      var(--sx-surface) 50%
    );
  }
  .badge.accent {
    background: var(--sx-accent-fill);
    color: var(--sx-on-accent);
    box-shadow: none;
    font-size: 14px;
  }
  .badge.accent.icon {
    background: var(--sx-accent-soft);
    font-size: calc(var(--size) * 0.55);
  }
  .ring {
    position: absolute;
    left: -4px;
    top: -4px;
    transform: rotate(-90deg);
    pointer-events: none;
  }
  .ring circle {
    fill: none;
    stroke-width: 2.2;
    stroke-linecap: round;
  }
  .track {
    stroke: color-mix(in srgb, var(--sx-ink) 12%, transparent);
  }
  .fill {
    stroke: var(--sx-ok);
  }
  .accent .track {
    stroke: color-mix(in srgb, var(--sx-accent) 25%, transparent);
  }
  .accent .fill {
    stroke: var(--sx-accent);
  }
</style>

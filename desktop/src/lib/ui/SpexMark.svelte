<script lang="ts">
  // The glasses of Spex, in its own colour.
  let { size = 18 }: { size?: number } = $props();
</script>

<svg viewBox="0 0 24 24" width={size} height={size} aria-hidden="true">
  <circle cx="6.5" cy="13" r="3.8" /><circle cx="17.5" cy="13" r="3.8" /><path d="M10.3 12.4q1.7-1.5 3.4 0" />
</svg>

<style>
  svg {
    fill: none;
    stroke: var(--sx-ai);
    stroke-width: 1.9;
    stroke-linecap: round;
  }
</style>

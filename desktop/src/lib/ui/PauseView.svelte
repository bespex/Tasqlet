<script lang="ts">
  // The coffee break (D62, as on the phone, Tasqlet-Android A48): a quiet view instead of the tasks, a drawn
  // cup in front of a landscape and "Continue". Only a view of this window: nothing is stopped or measured.
  import { Play } from "@lucide/svelte";
  import { onMount } from "svelte";
  import { t } from "../i18n";
  import { withKey } from "../keys";

  let { onresume }: { onresume: () => void } = $props();
  let button = $state<HTMLButtonElement>();
  onMount(() => button?.focus());
</script>

<div class="pause">
  <svg class="scene" viewBox="0 0 300 300" aria-hidden="true">
    <defs>
      <linearGradient id="tq-sky" x1="0" y1="0" x2="0" y2="1">
        <stop offset="0" class="sky1" />
        <stop offset="1" class="sky2" />
      </linearGradient>
      <clipPath id="tq-round"><circle cx="150" cy="140" r="128" /></clipPath>
      <radialGradient id="tq-glow" cx=".5" cy=".5" r=".5">
        <stop offset="0" class="glow" stop-opacity=".55" />
        <stop offset="1" class="glow" stop-opacity="0" />
      </radialGradient>
    </defs>
    <g clip-path="url(#tq-round)">
      <rect width="300" height="300" fill="url(#tq-sky)" />
      <circle cx="196" cy="128" r="70" fill="url(#tq-glow)" />
      <circle cx="196" cy="128" r="26" class="sun" />
      <path d="M0 176c40-22 80-30 120-20s70 18 100 6 60-22 80-18v156H0z" class="hill1" />
      <path d="M0 206c50-16 96-12 140 0s92 10 160-14v108H0z" class="hill2" />
      <path d="M0 236c70-12 140-8 200 4 40 8 70 4 100-4v64H0z" class="hill3" />
    </g>
    <g class="steam">
      <path d="M132 196c-8-10 8-16 0-26s8-16 0-26" />
      <path d="M150 192c-8-10 8-16 0-26s8-16 0-26" />
      <path d="M168 196c-8-10 8-16 0-26s8-16 0-26" />
    </g>
    <ellipse cx="150" cy="276" rx="74" ry="9" class="shadow" />
    <ellipse cx="150" cy="268" rx="70" ry="11" class="cup line" />
    <path d="M196 222c22-4 30 22 6 30" class="line" fill="none" />
    <path d="M100 206h100c0 34-18 58-50 58s-50-24-50-58z" class="cup line" />
    <ellipse cx="150" cy="206" rx="50" ry="8" class="coffee line" />
    <path d="M103.5 222h93" class="band" />
  </svg>
  <h2>{t("Coffee break.")}</h2>
  <p>{t("The tasks will wait. Nothing runs away.")}</p>
  <button class="primary" bind:this={button} title={withKey(t("Continue"), "Ctrl+P")} onclick={onresume}>
    <Play size={15} />{t("Continue")}
  </button>
</div>

<style>
  .pause {
    display: grid;
    justify-items: center;
    text-align: center;
    padding: 36px 24px 48px;
    animation: fade-in 600ms ease;
  }
  .scene {
    width: 240px;
    height: 240px;
  }
  .sky1 {
    stop-color: color-mix(in srgb, var(--sx-accent) 8%, var(--sx-bg));
  }
  .sky2 {
    stop-color: color-mix(in srgb, var(--sx-accent) 18%, var(--sx-bg));
  }
  .glow,
  .sun {
    stop-color: color-mix(in srgb, var(--sx-accent) 45%, var(--sx-bg));
    fill: color-mix(in srgb, var(--sx-accent) 45%, var(--sx-bg));
  }
  .hill1 {
    fill: color-mix(in srgb, var(--sx-accent) 16%, var(--sx-bg));
  }
  .hill2 {
    fill: color-mix(in srgb, var(--sx-accent) 24%, var(--sx-bg));
  }
  .hill3 {
    fill: color-mix(in srgb, var(--sx-accent) 32%, var(--sx-bg));
  }
  .steam path {
    fill: none;
    stroke: var(--sx-ink-3);
    stroke-width: 3;
    stroke-linecap: round;
    stroke-dasharray: 60;
    animation: steam 3.2s ease-in-out infinite;
  }
  .steam path:nth-child(2) {
    animation-delay: 0.6s;
  }
  .steam path:nth-child(3) {
    animation-delay: 1.2s;
  }
  @keyframes steam {
    0% {
      stroke-dashoffset: 60;
      opacity: 0;
    }
    40% {
      opacity: 0.8;
    }
    100% {
      stroke-dashoffset: -60;
      opacity: 0;
    }
  }
  .shadow {
    fill: var(--sx-ink);
    opacity: 0.1;
  }
  .line {
    stroke: var(--sx-ink);
    stroke-width: 2.5;
    stroke-linejoin: round;
  }
  .cup {
    fill: var(--sx-surface);
  }
  .coffee {
    fill: color-mix(in srgb, var(--sx-ink) 60%, var(--sx-accent));
  }
  .band {
    fill: none;
    stroke: var(--sx-accent);
    stroke-width: 3;
    opacity: 0.75;
  }
  h2 {
    margin: 14px 0 6px;
    font-family: var(--tq-words);
    font-size: 26px;
    font-weight: 500;
  }
  p {
    margin: 0 0 22px;
    color: var(--sx-ink-2);
  }
  .primary {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    border: 0;
    border-radius: var(--sx-radius-l);
    padding: 8px 18px;
    background: var(--sx-accent-fill);
    color: var(--sx-on-accent);
    font-weight: 600;
  }
  .primary:hover {
    background: var(--sx-accent-fill-hover);
  }
  @keyframes fade-in {
    from {
      opacity: 0;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .pause,
    .steam path {
      animation: none;
    }
    .steam path {
      opacity: 0.6;
    }
  }
</style>

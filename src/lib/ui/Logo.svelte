<script lang="ts">
  // The logo of the app, the same as on the phone (D54): magnifier before the name, stroke under "TASQ", in one drawing from
  // ../../../kit/docs/bedienkonzept/logo/tasqlet.svg (made by kit/tools/logo-paths.py). It opens the search, and closes it again.
  // The name takes the ink, magnifier and stroke the accent of the theme.
  import { t } from "../i18n";
  import { withKey } from "../keys";

  let { open = false, onclick }: { open?: boolean; onclick?: () => void } = $props();
</script>

<button
  class="logo"
  title={withKey(t("Search"), "Ctrl+F")}
  aria-label={`Tasqlet, ${t("Search")}`}
  aria-expanded={open}
  {onclick}
>
  <svg viewBox="0 0 372 112" aria-hidden="true">
    <g class="mark">
      <circle cx="34" cy="45" r="23" />
      <path d="M50.3 61.3L66 77" />
      <path d="M79.8 80H237.7" />
    </g>
    <path
      class="name"
      transform="translate(68 0)"
      d="M26.09 64H21.05V28.44H8.56V24.02H38.52V28.44H26.09ZM78.66 64 73.84 51.62H57.99L53.23 64H48.14L63.76 23.85H68.3L83.86 64ZM67.85 35.05Q67.68 34.6 67.29 33.42Q66.9 32.25 66.53 30.99Q66.17 29.73 65.94 29.06Q65.55 30.79 65.05 32.44Q64.54 34.1 64.21 35.05L59.67 47.14H72.33ZM121.03 53.3Q121.03 58.62 117.17 61.59Q113.3 64.56 106.75 64.56Q103.39 64.56 100.54 64.06Q97.68 63.55 95.78 62.66V57.84Q97.79 58.74 100.79 59.46Q103.78 60.19 106.98 60.19Q111.46 60.19 113.72 58.46Q115.99 56.72 115.99 53.75Q115.99 51.79 115.15 50.45Q114.31 49.1 112.27 47.96Q110.22 46.81 106.58 45.52Q101.49 43.67 98.88 40.98Q96.28 38.3 96.28 33.65Q96.28 30.46 97.9 28.19Q99.53 25.92 102.41 24.69Q105.3 23.46 109.05 23.46Q112.35 23.46 115.1 24.07Q117.84 24.69 120.08 25.7L118.51 30.01Q116.44 29.11 114 28.5Q111.57 27.88 108.94 27.88Q105.18 27.88 103.28 29.48Q101.38 31.07 101.38 33.7Q101.38 35.72 102.22 37.06Q103.06 38.41 104.96 39.47Q106.86 40.54 110.11 41.77Q113.64 43.06 116.08 44.54Q118.51 46.02 119.77 48.1Q121.03 50.17 121.03 53.3ZM172.98 43.95Q172.98 51.29 170.04 56.44Q167.1 61.59 161.34 63.55L170.91 73.52H163.69L155.96 64.5Q155.62 64.5 155.26 64.53Q154.9 64.56 154.56 64.56Q148.34 64.56 144.23 61.98Q140.11 59.41 138.1 54.76Q136.08 50.11 136.08 43.9Q136.08 37.74 138.1 33.14Q140.11 28.55 144.23 25.98Q148.34 23.4 154.62 23.4Q160.61 23.4 164.7 25.95Q168.78 28.5 170.88 33.12Q172.98 37.74 172.98 43.95ZM141.4 43.95Q141.4 51.51 144.59 55.85Q147.78 60.19 154.56 60.19Q161.39 60.19 164.53 55.85Q167.66 51.51 167.66 43.95Q167.66 36.39 164.53 32.11Q161.39 27.82 154.62 27.82Q147.84 27.82 144.62 32.11Q141.4 36.39 141.4 43.95ZM190.83 64V24.02H195.87V59.52H213.34V64ZM251.52 64H229.18V24.02H251.52V28.44H234.22V40.93H250.51V45.3H234.22V59.58H251.52ZM281.97 64H276.93V28.44H264.44V24.02H294.4V28.44H281.97Z"
    />
  </svg>
</button>

<style>
  .logo {
    flex: none;
    display: grid;
    place-items: center;
    padding: 0 4px;
    border: 0;
    background: none;
    border-radius: var(--sx-radius-l);
  }
  .logo:hover {
    background: var(--sx-hover);
  }
  svg {
    display: block;
    height: 32px;
    width: auto;
    aspect-ratio: 372 / 112;
    /* The drawing has its stroke below the name: level the name with the switch beside it. */
    transform: translateY(2px);
  }
  .name {
    fill: var(--sx-ink);
  }
  .mark {
    fill: none;
    stroke: var(--sx-accent);
    stroke-width: 6.5;
    stroke-linecap: round;
  }
</style>

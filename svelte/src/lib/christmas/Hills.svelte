<!--
  @component
  Snowy hills with pines and a cabin, on the bottom edge of the front page header.
-->
<script lang="ts">
  import { area, line } from './drawing.ts';
  import { forest, LANDSCAPE, ridge } from './landscape.ts';
  import Pines from './Pines.svelte';

  const HEIGHT = 256;
  const WIDE_CABIN_X = -478;
  /** Small screens only show the middle of the landscape. */
  const NARROW_CABIN_X = -110;
  const PUFF_COUNT = 9;
  const PUFF_SECONDS = 7;

  let far = ridge(158, 15, 1.2, 42);
  let middle = ridge(188, 11, 4.1, 34);
  let near = ridge(218, 6, 2.4, 22);
  let bottom = () => HEIGHT;
  /** Lower edge of the snow in the foreground. In light mode it has the color of the page, which hides it. */
  let edge = (x: number) => 246 + Math.sin(x / 63) * 3 + Math.sin(x / 27 + 1) * 1.5 + Math.sin(x / 210) * 3;

  let farPines = forest(far, { seed: 11, gap: 15, minHeight: 12, maxHeight: 26 });
  let middlePines = forest(middle, {
    seed: 5,
    gap: 52,
    minHeight: 20,
    maxHeight: 46,
    clearings: [[WIDE_CABIN_X, WIDE_CABIN_X + 60]],
  });
  let nearPines = forest(near, {
    seed: 23,
    gap: 74,
    minHeight: 34,
    maxHeight: 78,
    clearings: [
      [WIDE_CABIN_X - 62, WIDE_CABIN_X + 78],
      [-150, 200],
    ],
  });

  let cabins = [
    { x: WIDE_CABIN_X, y: near(WIDE_CABIN_X) + 3, layout: 'wide' },
    { x: NARROW_CABIN_X, y: near(NARROW_CABIN_X) + 3, layout: 'narrow' },
  ];
</script>

<div class="hills">
  <svg
    width={LANDSCAPE.to - LANDSCAPE.from}
    height={HEIGHT}
    data-test-christmas-hills
    viewBox="{LANDSCAPE.from} 0 {LANDSCAPE.to - LANDSCAPE.from} {HEIGHT}"
    style:left="{LANDSCAPE.from}px"
  >
    <defs>
      <linearGradient id="christmas-hills-snow" gradientUnits="userSpaceOnUse" x1="0" x2="0" y1="170" y2="240">
        <stop offset="0" class="snow-top" />
        <stop offset="1" class="snow-bottom" />
      </linearGradient>
    </defs>

    <g class="far">
      <Pines pines={farPines} />
      <path d={area(far, bottom, LANDSCAPE)} class="slope" />
    </g>
    <g class="middle">
      <Pines pines={middlePines} />
      <path d={area(middle, bottom, LANDSCAPE)} class="slope" />
    </g>
    <Pines pines={nearPines} />

    {#each cabins as { x, y, layout } (layout)}
      <g class={layout} transform="translate({x} {y})">
        <path class="still-smoke" d="M26-52q-7-8 0-15t0-16" />
        <path fill="#5b3a22" d="M22-52h8v18h-8zM-18-28h52V0h-52z" />
        <path stroke="#45290f" stroke-width="1.5" d="M-18-21h52M-18-14h52M-18-7h52" />
        <path fill="#ffcf4d" d="M-10-20H2v11h-12zM20-20h9v11h-9z" />
        <path stroke="#5b3a22" stroke-width="1.5" d="M-4-20v11M-10-14.5H2M24.5-20v11" />
        <path fill="#8a2a22" d="M7-20h9V0H7z" />
        <path
          class="roof"
          d="M-25-25Q-26-31-20-33L6-51Q8-53 10-51L37-33Q43-30 41-25 37-21 32-26 27-22 22-26 16-22 10-26 4-21-2-26-8-22-13-26-19-21-25-25Z"
        />
      </g>
    {/each}

    <path d={area(near, bottom, LANDSCAPE)} class="page" />
    <path d={area(near, edge, LANDSCAPE)} fill="url(#christmas-hills-snow)" />
    <path d={line(near, LANDSCAPE)} class="rim" />
  </svg>

  <!-- HTML elements, because not every browser animates SVG elements without repainting the whole landscape. -->
  {#each cabins as { x, y, layout } (layout)}
    <div class={['smoke', layout]} style:left="{x + 26}px" style:top="{y - 49}px">
      {#each { length: PUFF_COUNT }, index}
        <i style:animation-delay="{(-PUFF_SECONDS * index) / PUFF_COUNT}s" style:--drift="{12 + ((index * 7) % 12)}px"
        ></i>
      {/each}
    </div>
  {/each}
</div>

<style>
  .hills {
    --needles: light-dark(#0f3029, #101725);
    --pine-snow: light-dark(#dfeae2, #8d9ab3);

    position: absolute;
    bottom: 0;
    left: 50%;
    height: 256px;
  }

  svg {
    position: absolute;
  }

  .far {
    --needles: light-dark(#28594f, #26304a);
    --pine-snow: transparent;
    --slope: light-dark(#3c6f63, #2d3853);
  }

  .middle {
    --needles: light-dark(#17423a, #1a2236);
    --pine-snow: light-dark(#a9c8bd, #6a7794);
    --slope: light-dark(#93b8ac, #46536f);
  }

  .slope {
    fill: var(--slope);
  }

  .snow-top {
    stop-color: light-dark(#fff, #b4c0d3);
  }

  .snow-bottom {
    stop-color: light-dark(#f9f7ec, #8593ad);
  }

  .rim {
    fill: none;
    stroke: light-dark(#fff, #c9d3e3);
    stroke-width: 1.5;
  }

  .page {
    fill: var(--main-bg);
  }

  .roof {
    fill: light-dark(#f4f8f4, #a3afc5);
  }

  .still-smoke {
    fill: none;
    stroke: light-dark(#dfeae2, #8d9ab3);
    stroke-width: 4;
    stroke-linecap: round;
    opacity: 0.35;
  }

  .smoke {
    position: absolute;
  }

  .smoke i {
    position: absolute;
    inset: -6px;
    border-radius: 50%;
    background: radial-gradient(light-dark(#e6efe9, #a3afc5) 14%, transparent 70%);
    opacity: 0;
  }

  .narrow {
    display: none;
  }

  @media only screen and (max-width: 900px) {
    .hills {
      transform: scale(0.75);
      transform-origin: bottom;
    }

    .wide {
      display: none;
    }

    .narrow {
      display: inline;
    }
  }

  @media (prefers-reduced-motion: no-preference) {
    .still-smoke {
      display: none;
    }

    .smoke i {
      animation: rise 7s linear infinite;
      animation-play-state: var(--play-state, running);
    }
  }

  /* Leaves the chimney in a dense column, then spreads out and drifts off with the wind. */
  @keyframes rise {
    0% {
      transform: scale(0.6);
    }
    8% {
      opacity: 0.75;
    }
    40% {
      transform: translate(calc(var(--drift) * 0.2), -20px) scale(1.1);
    }
    100% {
      transform: translate(var(--drift), -50px) scale(2.4);
    }
  }
</style>

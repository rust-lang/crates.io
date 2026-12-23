<!--
  @component
  Ferris with a Santa hat next to stacked crates, in a snowy landscape.
-->
<script lang="ts">
  import Crate from './Crate.svelte';
  import { area } from './drawing.ts';
  import { forest, LANDSCAPE, ridge } from './landscape.ts';
  import { pauseOffscreen } from './pause-offscreen.ts';
  import Pines from './Pines.svelte';
  import SantaFerris from './SantaFerris.svelte';

  const HEIGHT = 300;

  let far = ridge(172, 13, 5.2, 14);
  let near = ridge(214, 7, 0.4, 14);
  let front = ridge(240, 5, 2.9, 4);
  let bottom = () => HEIGHT - 42;
  let edge = (x: number) => 276 + Math.sin(x / 63) * 6 + Math.sin(x / 27 + 1) * 3 + Math.sin(x / 210) * 6;

  let farPines = forest(far, { seed: 3, gap: 26, minHeight: 18, maxHeight: 46 });
  let nearPines = forest(near, { seed: 31, gap: 84, minHeight: 54, maxHeight: 124, clearings: [[-215, 225]] });
  let frontPines = forest(front, { seed: 77, gap: 300, minHeight: 40, maxHeight: 66, clearings: [[-230, 230]] });

  let svgAttributes = {
    width: LANDSCAPE.to - LANDSCAPE.from,
    height: HEIGHT,
    viewBox: `${LANDSCAPE.from} 0 ${LANDSCAPE.to - LANDSCAPE.from} ${HEIGHT}`,
    style: `left: calc(50% + ${LANDSCAPE.from}px)`,
  };
</script>

<div class="landscape" {@attach pauseOffscreen}>
  <svg {...svgAttributes} data-test-christmas-footer>
    <defs>
      <linearGradient id="christmas-footer-snow" x1="0" x2="0" y1="0" y2="1">
        <stop offset="0" class="snow-top" />
        <stop offset="1" class="snow-bottom" />
      </linearGradient>
    </defs>

    <g class="far">
      <Pines pines={farPines} />
      <path d={area(far, bottom, LANDSCAPE)} class="slope" />
    </g>
    <Pines pines={nearPines} />
    <path d={area(near, bottom, LANDSCAPE)} fill="url(#christmas-footer-snow)" />

    <ellipse cx="114" cy="245" rx="102" ry="9" class="shadow" />
    <Crate x={24} y={245} size={74} ribbon="#2f7d43" />
    <Crate x={97.5} y={245} size={74} />
    <!-- Closes the gap between the lids below the upper crate, which also casts a shadow on them. -->
    <path fill="#f3c566" d="M88 177h20v11H88z" />
    <path d="M62 185l-3 2h82l-8-6h-4z" fill="#5b3a12" opacity=".45" />
    <Crate x={67} y={184} size={62} ribbon="#c8202f" bow />
    <Crate x={160} y={250} size={42} ribbon="#2f7d43" bow />

    <ellipse cx="-88" cy="246" rx="100" ry="10" class="shadow" />
  </svg>

  <!-- In a separate SVG, so that his movement does not repaint the landscape. -->
  <SantaFerris class="ferris" />

  <svg {...svgAttributes}>
    <Pines pines={frontPines} />
    <path d={area(front, edge, LANDSCAPE)} fill="url(#christmas-footer-snow)" />
  </svg>
</div>

<style>
  .landscape {
    --needles: light-dark(#2c5a37, #1c2b2b);
    --pine-snow: light-dark(#fff, #a9b5c9);

    position: absolute;
    inset: 0;

    @media only screen and (max-width: 600px) {
      transform: scale(0.83);
      transform-origin: top;
    }
  }

  .landscape > :global(svg) {
    position: absolute;
  }

  .far {
    --needles: light-dark(#a9c2b0, #323d4f);
    --pine-snow: light-dark(#eef3ec, #56637a);
  }

  .slope {
    fill: light-dark(#f0f4ef, #56637a);
  }

  .snow-top {
    stop-color: light-dark(#fff, #b4c0d3);
  }

  .snow-bottom {
    stop-color: light-dark(#d8e4e6, #7685a0);
  }

  .shadow {
    fill: light-dark(#7f9aa3, #2c374b);
    opacity: 0.35;
  }

  .landscape > :global(.ferris) {
    top: 44px;
    left: calc(50% - 188px);
    width: 200px;

    @media (prefers-reduced-motion: no-preference) {
      transform-origin: 50% 98%;
      animation: sway 2.4s ease-in-out infinite alternate;
      animation-play-state: var(--play-state, running);
    }
  }

  @keyframes sway {
    from {
      transform: rotate(-1.5deg);
    }
    to {
      transform: rotate(1.5deg);
    }
  }
</style>

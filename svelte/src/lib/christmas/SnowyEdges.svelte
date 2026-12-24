<!--
  @component
  Puts snow on the search field, on the buttons of the front page, and in dark mode also on cards.

  The snow consists of pseudo-elements, so it also covers content that is rendered later. The selectors rely on the
  class names of the components, because production builds do not have the `data-test-*` attributes.
-->
<script lang="ts">
  import { getColorScheme } from '#lib/color-scheme.svelte.ts';
  import { snowCap } from './snow.ts';

  const DARK = { top: '#dbe5ef', shade: '#8ba1b8', line: '#7288a0' };
  const LIGHT = { top: '#ffffff', shade: '#c2d6e8', line: '#b4cadd' };
  /** The search field is white in light mode, so its snow has a blue tint. */
  const LIGHT_SEARCH = { top: '#e9f2fa', shade: '#a5bfd6', line: '#94b0c9' };

  let colorScheme = getColorScheme();

  $effect(() => {
    let { classList, style } = document.documentElement;
    let colors = colorScheme.isDark ? DARK : LIGHT;
    let searchColors = colorScheme.isDark ? DARK : LIGHT_SEARCH;

    let caps = {
      '--snow-card-1': snowCap({ seed: 11, width: 290, thickness: 9, drip: 5 }, DARK),
      '--snow-card-2': snowCap({ seed: 29, width: 290, thickness: 9, drip: 5 }, DARK),
      '--snow-card-3': snowCap({ seed: 53, width: 290, thickness: 9, drip: 5 }, DARK),
      '--snow-panel-wide': snowCap({ seed: 7, width: 880, thickness: 12, drip: 7 }, DARK),
      '--snow-panel-narrow': snowCap({ seed: 70, width: 380, thickness: 11, drip: 6 }, DARK),
      '--snow-button-1': snowCap({ seed: 17, width: 180, thickness: 11, drip: 4, radius: 23 }, colors),
      '--snow-button-2': snowCap({ seed: 71, width: 180, thickness: 11, drip: 4, radius: 23 }, colors),
      '--snow-search-wide': snowCap({ seed: 41, width: 590, thickness: 7, drip: 3, radius: 14 }, searchColors),
      '--snow-search-narrow': snowCap({ seed: 42, width: 350, thickness: 8, drip: 3, radius: 14 }, searchColors),
      '--snow-search-big-wide': snowCap({ seed: 43, width: 590, thickness: 13, drip: 6, radius: 22 }, searchColors),
      '--snow-search-big-narrow': snowCap({ seed: 44, width: 350, thickness: 12, drip: 5, radius: 20 }, searchColors),
    };

    classList.add('snowy-edges');
    for (let [name, cap] of Object.entries(caps)) style.setProperty(name, cap);

    return () => {
      classList.remove('snowy-edges');
      for (let name of Object.keys(caps)) style.removeProperty(name);
    };
  });
</script>

<style>
  :global {
    .snowy-edges {
      --snow-panel: var(--snow-panel-wide);
      --snow-search: var(--snow-search-wide);
      --snow-search-big: var(--snow-search-big-wide);

      @media only screen and (max-width: 600px) {
        --snow-panel: var(--snow-panel-narrow);
        --snow-search: var(--snow-search-narrow);
        --snow-search-big: var(--snow-search-big-narrow);
      }
    }

    .snowy-edges :is(.header [role='search'], .hero-button),
    .snowy-edges[data-color-scheme='dark'] :is(.lists .list > li, .blog > .panel, .crate-row, .docs) {
      position: relative;

      &::before {
        content: '';
        position: absolute;
        z-index: 1;
        /* 18px above and 12px below the edge. Must match `snowCap()`. */
        top: -18px;
        height: 30px;
        inset-inline: var(--snow-inset, -3px);
        background: var(--snow-cap, var(--snow-panel)) 0 0 / 100% 100%;
        transform-origin: 50% 18px;
        scale: var(--snow-flip, 1) var(--snow-depth, 1);
        pointer-events: none;
        transition: opacity var(--transition-medium);
      }
    }

    .snowy-edges .header [role='search'] {
      --snow-cap: var(--snow-search);
      --snow-inset: 5px;

      &.size-big {
        --snow-cap: var(--snow-search-big);
      }
    }

    .snowy-edges .hero-button {
      --snow-cap: var(--snow-button-1);
      --snow-inset: 5px;

      &:nth-child(even) {
        --snow-cap: var(--snow-button-2);
      }
    }

    .snowy-edges .lists .list > li {
      --snow-cap: var(--snow-card-1);

      &:nth-child(3n + 2) {
        --snow-cap: var(--snow-card-2);
      }

      &:nth-child(3n) {
        --snow-cap: var(--snow-card-3);
      }

      /* The first card shelters the ones below it, which also keeps the long lists calm. */
      & + li {
        --snow-depth: 0.75;
      }
    }

    /* Mirrors some of the snow, so that neighbors do not look the same. */
    .snowy-edges .lists > :nth-child(3n + 2) li:nth-child(odd),
    .snowy-edges .lists > :nth-child(3n) li:nth-child(even),
    .snowy-edges li:nth-child(even) > .crate-row {
      --snow-flip: -1;
    }

    /* Uncovers the focus ring. */
    .snowy-edges :is(.lists .list > li, .blog > .panel):has(:focus-visible)::before {
      opacity: 0;
    }

    @media only screen and (max-width: 550px) {
      /* The readme extends to the screen edges. */
      .snowy-edges .docs {
        --snow-inset: 0;
      }
    }
  }
</style>

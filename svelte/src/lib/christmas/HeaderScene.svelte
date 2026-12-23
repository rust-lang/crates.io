<!--
  @component
  The winter night behind the header, and the Santa hat on the logo.
-->
<script lang="ts">
  import { random } from './drawing.ts';
  import Hills from './Hills.svelte';
  import { pauseOffscreen } from './pause-offscreen.ts';
  import SnowBank from './SnowBank.svelte';

  interface Props {
    /** Shows the moon and the hills of the front page. */
    hero: boolean;
  }

  let { hero }: Props = $props();

  let next = random(42);
  let stars = Array.from({ length: 90 }, () => ({
    x: next() * 100,
    y: next() ** 1.3 * 78,
    r: 0.5 + next() ** 3 * 1.2,
  }));
</script>

<div class={['scene', { hero }]} aria-hidden="true" data-test-christmas-header {@attach pauseOffscreen}>
  <svg class="stars" width="100%" height="100%">
    {#each stars as { x, y, r } (x)}
      <circle cx="{x}%" cy="{y}%" {r} />
    {/each}
  </svg>

  {#if hero}
    <svg class="moon" viewBox="0 0 100 100">
      <circle cx="50" cy="50" r="50" fill="#f7edcd" />
      <path fill="#e6d8ae" d="M50 0a50 50 0 1 1-46 70A52 52 0 0 0 50 0Z" opacity=".55" />
      <g fill="#dccb9b" opacity=".6">
        <circle cx="34" cy="32" r="9" />
        <circle cx="62" cy="56" r="13" />
        <circle cx="30" cy="66" r="6" />
        <circle cx="66" cy="22" r="5" />
        <circle cx="48" cy="82" r="5" />
      </g>
    </svg>
    <Hills />
  {/if}
</div>

{#if !hero}
  <SnowBank />
{/if}

<style>
  .scene {
    position: absolute;
    /* Reaches below the page to avoid a hairline at fractional header heights. */
    inset: 0 0 -1px;
    overflow: hidden;
  }

  .stars {
    position: absolute;
    fill: #fdf6dc;
    fill-opacity: 0.75;

    .hero & {
      mask: radial-gradient(ellipse 330px 90px at 50% 40%, rgb(0 0 0 / 0.15) 70%, #000);
    }

    @media only screen and (max-width: 700px) {
      & circle:not(:nth-child(3n + 1)) {
        display: none;
      }
    }
  }

  .moon {
    position: absolute;
    top: 84px;
    /* Keeps clear of the search field. */
    left: max(82%, calc(50% + 330px));
    width: 92px;
    border-radius: 50%;
    box-shadow:
      0 0 24px 4px rgb(255 240 190 / 0.35),
      0 0 90px 30px rgb(255 240 190 / 0.14);

    @media only screen and (max-width: 900px) {
      top: auto;
      bottom: 66px;
      left: 74%;
      width: 58px;
    }
  }

  /*
   * Svelte keeps these styles if the scene fails to render. They need `.christmas-header`, which
   * `ChristmasHeader.svelte` removes in that case.
   */
  :global(.christmas-header) {
    :global(.hero-title) {
      text-shadow: 1px 3px 2px rgb(0 0 0 / 0.5);
    }

    /* The page is the snow in the foreground, so there must be no edge between the two. */
    & + :global(.main) {
      box-shadow: none;
    }

    /* The hat shares the grid cell of the logo, so it follows the logo without changing the focus ring of the link. */
    :global(.header-inner)::before {
      content: '';
      grid-area: logo;
      width: calc(var(--space-m) * 1.1);
      aspect-ratio: 120 / 100;
      background: url('./hat.svg') center / contain no-repeat;
      translate: calc(var(--space-m) * 0.36) calc(var(--space-m) * -0.7);
      rotate: 10deg;
      transform-origin: 40% 90%;
      pointer-events: none;
    }

    @media (prefers-reduced-motion: no-preference) {
      :global(.header-inner)::before {
        transition: transform 300ms cubic-bezier(0.3, 2.2, 0.6, 1);
      }

      :global(.header-inner:has(> .index-link:hover))::before {
        transform: translateY(-3px) rotate(-8deg);
      }
    }
  }
</style>

<!--
  @component
  Falling snow in front of the scenery and behind the page content.

  A single snowfall covers the whole page, so flakes fall from the header through the content into the footer without a
  visible border. The browser moves two large patterns with CSS animations, which takes almost no work on the main
  thread. A canvas would have to be redrawn by a script for every frame.
-->
<script lang="ts">
  import { flakePattern } from './flakes.ts';

  // Most flakes are far away. The close ones fall faster.
  let far = flakePattern({ seed: 1, height: 320, density: 1.2, minDepth: 0, maxDepth: 0.35 });
  let near = flakePattern({ seed: 2, height: 400, density: 0.8, minDepth: 0.35, maxDepth: 1 });

  /** Sets `--light-play-state` to `paused` while the header and the footer scene are outside of the viewport. */
  function pauseBehindContent(element: HTMLElement) {
    let visible = new Set<Element>();
    let updateVisible = (entries: IntersectionObserverEntry[]) => {
      for (let { target, isIntersecting } of entries) {
        if (isIntersecting) visible.add(target);
        else visible.delete(target);
      }
      element.style.setProperty('--light-play-state', visible.size === 0 ? 'paused' : 'running');
    };

    // The margin is the height of the scene above the footer.
    let observer = new IntersectionObserver(updateVisible, { rootMargin: '300px' });
    for (let region of document.querySelectorAll('.header, .footer')) observer.observe(region);
    return () => observer.disconnect();
  }
</script>

<div class="snowfall" aria-hidden="true" data-test-christmas-snow {@attach pauseBehindContent}>
  <div class="far" style:background-image={far}></div>
  <div class="near" style:background-image={near}></div>
</div>

<style>
  /* Makes the snowfall as high as the page instead of the viewport. */
  :global(body:has(.snowfall)) {
    position: relative;
  }

  .snowfall {
    position: absolute;
    inset: 0;
    overflow: clip;
    pointer-events: none;
  }

  .far,
  .near {
    position: absolute;
    /* The extra height is the distance of the fall, the extra width makes room for the sway. */
    inset: calc(-1 * var(--pattern-height)) -12px 0;

    @media (prefers-reduced-motion: no-preference) {
      animation:
        fall var(--fall-duration) linear infinite,
        sway var(--sway-duration) ease-in-out infinite alternate;

      /* The content area hides the snow in light mode. */
      :global([data-color-scheme='light']) & {
        animation-play-state: var(--light-play-state, running);
      }
    }
  }

  .far {
    --pattern-height: 320px;
    --fall-duration: 17s;
    --sway-duration: 5s;
  }

  .near {
    --pattern-height: 400px;
    --fall-duration: 10s;
    --sway-duration: 4s;
  }

  @keyframes fall {
    to {
      transform: translateY(var(--pattern-height));
    }
  }

  @keyframes sway {
    from {
      translate: -12px;
    }
    to {
      translate: 12px;
    }
  }

  /* Lifts the page content above the snow. The backgrounds and the scenery stay below it. */
  :global(footer.footer:has(~ .snowfall)),
  :global(.christmas-header:has(~ .snowfall) > .header),
  :global(.main:has(~ .snowfall) > .inner-main) {
    position: relative;
    z-index: 1;
  }

  /*
   * Translucent layers in the color of the background below the snow. They dim the flakes to keep the text readable,
   * and fade in and out, so that the brightness does not jump at the borders. A mask or `opacity` on the snow would
   * double the GPU load.
   */
  :global(.main:has(~ .snowfall))::before {
    content: '';
    position: absolute;
    inset: 0;
    z-index: 1;
    background: var(--main-bg);
  }

  :global([data-color-scheme='dark'] .main:has(~ .snowfall)) {
    &::before,
    & > :global(.inner-main) {
      --dimmed: color-mix(in srgb, var(--main-bg) var(--dimming), transparent);

      background: linear-gradient(transparent, var(--dimmed) 120px calc(100% - 120px), transparent);
    }

    &::before {
      --dimming: 33%;
    }

    /* The column with the text. */
    & > :global(.inner-main) {
      --dimming: 55%;
    }
  }

  :global(footer.footer:has(~ .snowfall)) {
    background: linear-gradient(transparent, color-mix(in srgb, var(--header-bg-color) 50%, transparent) 60px);
  }
</style>

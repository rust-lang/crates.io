<!--
  @component
  Wraps the page header and puts the winter night behind it.

  This component is always loaded, so it only has the styles that prevent a layout shift or a flash of the regular
  header while the art is loading.
-->
<script lang="ts">
  import type { Snippet } from 'svelte';

  import { christmasTheme as theme } from './theme.svelte.ts';

  interface Props {
    /** Shows the large scene of the front page. */
    hero: boolean;
    /** The page header. */
    children: Snippet;
  }

  let { hero, children }: Props = $props();
</script>

<!-- The wrapper stays if the art fails to load, because the header would lose its state otherwise. -->
<div class={{ 'christmas-header': theme.active, hero }}>
  {#if theme.active && theme.art}
    <svelte:boundary onerror={theme.onRenderError}>
      <theme.art.HeaderScene {hero} />
    </svelte:boundary>
  {/if}
  {@render children()}
</div>

<style>
  .christmas-header {
    position: relative;
    background: linear-gradient(light-dark(#10242c, #0c0f19), light-dark(#1c423c, #1c2438));

    &.hero {
      background: linear-gradient(
        light-dark(#0e212c, #0a0d17),
        light-dark(#17393d, #161d30) 50%,
        light-dark(#34695a, #364361)
      );
    }

    /* Keeps the header content in front of the scene. */
    > :global(.header) {
      position: relative;
    }

    /* Room for the hills below the search field. */
    &.hero > :global(.header) {
      padding-bottom: clamp(80px, 7vw, 92px);
    }
  }

  /* Without this, the positioned header would cover the progress bar. */
  :global(.progress-bar:has(~ .christmas-header)) {
    z-index: 1;
  }
</style>

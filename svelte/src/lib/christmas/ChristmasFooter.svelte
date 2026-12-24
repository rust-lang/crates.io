<!--
  @component
  Puts Ferris and a winter landscape above the page footer.

  This component is always loaded, so it only has the styles that prevent a layout shift while the art is loading.
-->
<script lang="ts">
  import { christmasTheme as theme } from './theme.svelte.ts';
</script>

{#if theme.active}
  <div class="scene" aria-hidden="true">
    {#if theme.art}
      <svelte:boundary onerror={theme.onRenderError}>
        <theme.art.FooterScene />
      </svelte:boundary>
    {/if}
  </div>
{/if}

<style>
  .scene {
    position: relative;
    height: 300px;
    /* Avoids a hairline at fractional page heights. */
    margin-top: -1px;
    overflow: hidden;
    /* The snow covers the end of the gradient. Below the snow, the color of the footer shows through. */
    background: linear-gradient(var(--main-bg), light-dark(#e3ebe4, #27303f)) no-repeat 0 0 / 100% 230px;

    @media only screen and (max-width: 600px) {
      height: 250px;
      background-size: 100% 191px;
    }
  }
</style>

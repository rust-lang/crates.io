<!--
  @component
  Lets it snow on the whole page.

  Must come after the page header, content and footer, because `Snowfall.svelte` selects them as preceding siblings.
-->
<script lang="ts">
  import { christmasTheme as theme } from './theme.svelte.ts';
</script>

{#if theme.active && theme.art}
  <svelte:boundary onerror={theme.onRenderError}>
    <theme.art.Snowfall />
  </svelte:boundary>
{/if}

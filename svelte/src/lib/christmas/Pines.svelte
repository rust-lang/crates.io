<!--
  @component
  Draws a group of pines inside an SVG. The colors come from the `--needles` and `--pine-snow` custom properties.
-->
<script lang="ts">
  import type { Pine } from './landscape.ts';

  import { pinePaths } from './landscape.ts';

  let { pines }: { pines: Pine[] } = $props();

  let { needles, shade, snow } = $derived(pinePaths(pines));
</script>

<path d={needles} class="needles" />
<path d={shade} class="shade" />
<path d={snow} class="snow" />

<style>
  .needles {
    fill: var(--needles);
  }

  .shade {
    opacity: 0.16;
  }

  .snow {
    fill: var(--pine-snow);
  }
</style>

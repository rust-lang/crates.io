<!--
  @component
  Ferris with a Santa hat.
-->
<script lang="ts">
  import type { SVGAttributes } from 'svelte/elements';

  import Ferris from '#lib/components/Ferris.svelte';
  import hat from './hat.svg';

  let props: SVGAttributes<SVGSVGElement> = $props();
</script>

<!-- Same units as `Ferris.svelte`, with room for the hat above the shell. -->
<svg viewBox="0 -1300 4417 4559" {...props}>
  <Ferris width="4417" height="3259" />
  <!-- The shadow of the brim makes the hat look like it sits on the shell. -->
  <path d="M1290 480Q2150 860 2960 470Q2250 1080 1290 480Z" fill="#8f1e1c" opacity=".55" />
  <image href={hat} x="1010" y="-1300" width="2400" height="2000" transform="rotate(-5 2200 300)" />
</svg>

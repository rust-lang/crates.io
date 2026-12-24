<!--
  @component
  Snow that lies on the bottom edge of the compact header and hangs over it.
-->
<script lang="ts">
  import { snowBank } from './snow.ts';

  let width = $state(0);
  let paths = $derived(snowBank(width));
</script>

<div class="bank" aria-hidden="true" bind:clientWidth={width}>
  <svg height="1">
    <path class="distant" d={paths.distant} />
    <path class="shade" d={paths.shade} />
    <path class="lit" d={paths.lit} />
  </svg>
</div>

<style>
  .bank {
    position: absolute;
    inset: 100% 0 auto;
    /* Lifts the snow over the main area. */
    z-index: 2;
    pointer-events: none;
  }

  svg {
    display: block;
    overflow: visible;
  }

  .distant {
    fill: light-dark(#bfd3e2, #60738a);
  }

  .shade {
    fill: light-dark(#c2d6e8, #8ba1b8);
  }

  .lit {
    fill: light-dark(#fff, #dbe5ef);
  }
</style>

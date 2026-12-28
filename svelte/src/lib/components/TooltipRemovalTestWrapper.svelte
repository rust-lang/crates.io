<script lang="ts">
  import Tooltip from './Tooltip.svelte';

  interface Props {
    open: boolean;
    delay: number;
  }

  let { open, delay }: Props = $props();
</script>

{#if open}
  <button type="button">
    Anchor
    <Tooltip text="Tooltip" {delay} />
  </button>
{/if}

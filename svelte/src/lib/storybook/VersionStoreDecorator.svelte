<script lang="ts">
  import type { Snippet } from 'svelte';

  import {
    setSharedVersionStore,
    SharedVersionStore,
  } from '#lib/components/version-switcher/shared-version-store.svelte.ts';

  let { children, crateName }: { children: Snippet; crateName: string } = $props();

  setSharedVersionStore(new SharedVersionStore(() => crateName));
</script>

{@render children()}

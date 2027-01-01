<script lang="ts">
  import PageTitle from '#lib/components/PageTitle.svelte';
  import {
    setSharedVersionStore,
    SharedVersionStore,
  } from '#lib/components/version-switcher/shared-version-store.svelte.ts';

  let { data, children } = $props();

  setSharedVersionStore(new SharedVersionStore(() => data.crate.id));
</script>

<svelte:head>
  {#if data.crate.description}
    <meta name="description" content={data.crate.description} />
  {/if}
</svelte:head>

<PageTitle title={data.crate.name} />

{@render children()}

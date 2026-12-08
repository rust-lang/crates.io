<script module lang="ts">
  import { defineMeta } from '@storybook/sveltekit';

  import HeroButtons from './HeroButtons.svelte';

  const { Story } = defineMeta({
    title: 'Frontpage/HeroButtons',
    component: HeroButtons,
    tags: ['autodocs'],
  });
</script>

<Story name="Default" />

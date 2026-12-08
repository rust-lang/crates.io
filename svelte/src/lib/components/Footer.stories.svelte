<script module lang="ts">
  import { defineMeta } from '@storybook/sveltekit';

  import Footer from './Footer.svelte';

  const { Story } = defineMeta({
    title: 'Footer',
    component: Footer,
    tags: ['autodocs'],
  });
</script>

<Story name="Default" />

<script module>
  import { defineMeta } from '@storybook/sveltekit';

  import ReadmePlaceholder from './ReadmePlaceholder.svelte';

  const { Story } = defineMeta({
    title: 'ReadmePlaceholder',
    component: ReadmePlaceholder,
    tags: ['autodocs'],
  });
</script>

<Story name="Default" />

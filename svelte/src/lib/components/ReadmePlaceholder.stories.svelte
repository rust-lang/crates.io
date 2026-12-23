<script module>
  import preview from '../../../.storybook/preview';
  import ReadmePlaceholder from './ReadmePlaceholder.svelte';

  const { Story } = preview.meta({
    title: 'ReadmePlaceholder',
    component: ReadmePlaceholder,
    tags: ['autodocs'],
  });
</script>

<Story name="Default" />

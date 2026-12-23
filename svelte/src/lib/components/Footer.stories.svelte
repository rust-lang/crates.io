<script module lang="ts">
  import preview from '../../../.storybook/preview';
  import Footer from './Footer.svelte';

  const { Story } = preview.meta({
    title: 'Footer',
    component: Footer,
    tags: ['autodocs'],
  });
</script>

<Story name="Default" />

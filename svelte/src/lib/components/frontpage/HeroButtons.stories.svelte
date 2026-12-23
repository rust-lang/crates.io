<script module lang="ts">
  import preview from '../../../../.storybook/preview';
  import HeroButtons from './HeroButtons.svelte';

  const { Story } = preview.meta({
    title: 'Frontpage/HeroButtons',
    component: HeroButtons,
    tags: ['autodocs'],
  });
</script>

<Story name="Default" />

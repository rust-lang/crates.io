<script module lang="ts">
  import preview from '../../../../.storybook/preview';
  import ListItemPlaceholder from './ListItemPlaceholder.svelte';

  const { Story } = preview.meta({
    title: 'Frontpage/ListItemPlaceholder',
    component: ListItemPlaceholder,
    tags: ['autodocs'],
  });
</script>

<Story name="Default" />

<Story name="With Subtitle" args={{ withSubtitle: true }} />

<Story name="With Trailing" args={{ withTrailing: true }} />

<Story name="With Subtitle And Trailing" args={{ withSubtitle: true, withTrailing: true }} />

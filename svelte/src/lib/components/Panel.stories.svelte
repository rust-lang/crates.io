<script module lang="ts">
  import preview from '../../../.storybook/preview';
  import Panel from './Panel.svelte';

  const { Story } = preview.meta({
    title: 'Panel',
    component: Panel,
    tags: ['autodocs'],
    argTypes: {
      children: { table: { disable: true } },
    },
  });
</script>

<Story name="Default" parameters={{ chromatic: { disableSnapshot: true } }}>
  <Panel class="p-m">Panel content</Panel>
</Story>

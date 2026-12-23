<script module lang="ts">
  import preview from '../../../.storybook/preview';
  import CopyButton from './CopyButton.svelte';

  const { Story } = preview.meta({
    title: 'CopyButton',
    component: CopyButton,
    tags: ['autodocs'],
    argTypes: {
      children: { table: { disable: true } },
    },
  });
</script>

<Story name="Default" args={{ copyText: 'cargo add serde' }}>Click to Copy</Story>

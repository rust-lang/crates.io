<script module>
  import preview from '../../../.storybook/preview';
  import LoadingSpinner from './LoadingSpinner.svelte';

  const { Story } = preview.meta({
    title: 'LoadingSpinner',
    component: LoadingSpinner,
    tags: ['autodocs'],
    argTypes: {
      theme: {
        control: 'inline-radio',
        options: [undefined, 'light'],
      },
    },
  });
</script>

<Story name="Default" />

<Story name="Light Theme" args={{ theme: 'light' }} />

<Story name="Custom Size" asChild>
  <LoadingSpinner style="--spinner-size: 32px;" />
</Story>

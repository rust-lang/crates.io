<script module>
  import preview from '../../../../.storybook/preview';
  import CrateReportForm from './CrateReportForm.svelte';

  const { Story } = preview.meta({
    title: 'support/CrateReportForm',
    component: CrateReportForm,
    tags: ['autodocs'],
    argTypes: {
      crate: {
        control: 'text',
      },
    },
  });
</script>

<Story name="Default" />

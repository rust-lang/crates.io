<script module>
  import preview from '../../../.storybook/preview';
  import SettingsPage from './SettingsPage.svelte';

  const { Story } = preview.meta({
    title: 'SettingsPage',
    component: SettingsPage,
    tags: [],
  });
</script>

<Story name="Default" asChild parameters={{ chromatic: { disableSnapshot: true } }}>
  <SettingsPage>
    <h2>Profile</h2>
    <p>Settings page content goes here.</p>
  </SettingsPage>
</Story>

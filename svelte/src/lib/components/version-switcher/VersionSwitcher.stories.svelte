<script module lang="ts">
  import { resolve } from '$app/paths';

  import preview from '../../../../.storybook/preview';
  import VersionSwitcher from './VersionSwitcher.svelte';

  const { Story } = preview.meta({
    title: 'version-switcher/VersionSwitcher',
    component: VersionSwitcher,
    parameters: { controls: { disable: true } },
  });

  const STORE = {
    versions: Array.from({ length: 30 }, (_, i) => ({
      num: `1.0.${29 - i}`,
      created_at: `2026-05-${String(30 - i).padStart(2, '0')}T12:00:00Z`,
      yanked: i % 7 === 3,
    })),
    releaseTracks: [],
    total: 30,
    isComplete: true,
    error: false,
    isReleaseTrackLoaded: () => true,
    loadMore: () => Promise.resolve(),
    loadAll: () => Promise.resolve(),
    loadThrough: () => Promise.resolve(),
  };

  function versionHref(num: string) {
    return resolve('/crates/[crate_id]/[version_num]', { crate_id: 'serde', version_num: num });
  }
</script>

<!-- Opens the popover, so the visual regression snapshot shows the panel instead of only the button -->
<Story
  name="Default"
  asChild
  play={async ({ canvas, userEvent }) => {
    await userEvent.click(canvas.getByRole('button', { name: 'v1.0.20' }));
  }}
>
  <h1 class="header">
    serde
    <VersionSwitcher store={STORE} crateName="serde" currentNum="1.0.20" defaultNum="1.0.29" {versionHref} />
  </h1>
</Story>

<style>
  .header {
    height: 560px;
  }
</style>

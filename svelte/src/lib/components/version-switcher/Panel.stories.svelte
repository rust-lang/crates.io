<script module lang="ts">
  import { resolve } from '$app/paths';
  import { action } from 'storybook/actions';

  import preview from '../../../../.storybook/preview';
  import Panel from './Panel.svelte';

  const { Story } = preview.meta({
    title: 'version-switcher/Panel',
    component: Panel,
    parameters: { controls: { disable: true } },
  });

  const VERSIONS = ['1.3.0', '1.2.3', '1.2.2', '1.2.1', '1.2.0', '1.1.0', '1.0.0'].map((num, i) => ({
    num,
    created_at: `2026-05-0${7 - i}T12:00:00Z`,
    yanked: num === '1.2.1',
  }));

  // A second release track with enough versions for the panel to show the tracks
  const TRACK_VERSIONS = [
    ...VERSIONS,
    ...Array.from({ length: 14 }, (_, i) => ({
      num: `0.9.${13 - i}`,
      created_at: `2025-${String(12 - Math.floor(i / 2)).padStart(2, '0')}-01T12:00:00Z`,
      yanked: false,
    })),
  ];

  const RELEASE_TRACKS = [
    {
      name: '1',
      highest: '1.3.0',
      yanked: false,
      count: 7,
      first_published: '2026-05-01T12:00:00Z',
      last_published: '2026-05-07T12:00:00Z',
    },
    {
      name: '0.9',
      highest: '0.9.13',
      yanked: false,
      count: 14,
      first_published: '2025-06-01T12:00:00Z',
      last_published: '2025-12-01T12:00:00Z',
    },
  ];

  function versionHref(num: string) {
    return resolve('/crates/[crate_id]/[version_num]', { crate_id: 'serde', version_num: num });
  }

  const EXAMPLES = [
    { isComplete: true, error: false },
    { isComplete: false, error: false },
    { isComplete: false, error: true },
    { isComplete: true, error: false, versions: TRACK_VERSIONS, total: TRACK_VERSIONS.length },
  ];

  const onLoadMore = async () => action('onLoadMore')();
  const onLoadAll = async () => action('onLoadAll')();
  const onLoadThrough = async (name: string) => action('onLoadThrough')(name);
</script>

<!-- This is using a single Story with multiple examples to reduce the amount of snapshots generated for visual regression testing -->
<Story name="Default" asChild>
  <div class="examples">
    {#each EXAMPLES as example, i (i)}
      <div class="frame">
        <Panel
          versions={VERSIONS}
          releaseTracks={RELEASE_TRACKS}
          total={VERSIONS.length}
          isReleaseTrackLoaded={() => true}
          currentNum="1.2.3"
          defaultNum="1.3.0"
          {versionHref}
          {onLoadMore}
          {onLoadAll}
          {onLoadThrough}
          {...example}
        />
      </div>
    {/each}
  </div>
</Story>

<style>
  .examples {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-m);
  }

  .frame {
    display: flex;
    flex-direction: column;
    width: 360px;
    height: 288px;
    background: var(--surface);
  }
</style>

<script module lang="ts">
  import { resolve } from '$app/paths';
  import { action } from 'storybook/actions';

  import preview from '../../../../.storybook/preview';
  import ReleaseTracks from './ReleaseTracks.svelte';

  const { Story } = preview.meta({
    title: 'version-switcher/ReleaseTracks',
    component: ReleaseTracks,
    parameters: { controls: { disable: true } },
  });

  const TRACKS = [
    { name: '1', highest: '1.1.0', count: 3, first: '2020-12-25', last: '2026-10-04', yanked: false },
    { name: '0.4', highest: '0.4.2', count: 3, first: '2026-02-01', last: '2026-05-07', yanked: false },
    { name: '0.3', highest: '0.3.1', count: 2, first: '2019-05-01', last: '2019-05-20', yanked: true },
  ].map(({ first, last, ...track }) => ({
    ...track,
    first_published: `${first}T12:00:00Z`,
    last_published: `${last}T12:00:00Z`,
  }));

  const VERSIONS = [
    { num: '1.1.0', date: '2026-10-04' },
    { num: '1.0.1', date: '2023-06-10', yanked: true },
    { num: '1.0.0', date: '2020-12-25' },
    { num: '0.4.2', date: '2026-05-07' },
    { num: '0.4.1', date: '2026-03-12' },
    { num: '0.4.0', date: '2026-02-01' },
  ].map(({ num, date, yanked = false }) => ({ num, created_at: `${date}T12:00:00Z`, yanked }));

  const EXAMPLES = [
    { expanded: new Set(['1']), isLoaded: () => true, error: false, showYanked: false },
    { expanded: new Set(['1', '0.4']), isLoaded: (name: string) => name !== '0.4', error: false, showYanked: true },
    { expanded: new Set(['0.4']), isLoaded: () => false, error: true, showYanked: false },
  ];

  function versionHref(num: string) {
    return resolve('/crates/[crate_id]/[version_num]', { crate_id: 'serde', version_num: num });
  }
</script>

<!-- This is using a single Story with multiple examples to reduce the amount of snapshots generated for visual regression testing -->
<Story name="Default" asChild>
  <div class="examples">
    {#each EXAMPLES as example, i (i)}
      <div class="frame">
        <ReleaseTracks
          tracks={TRACKS}
          versions={VERSIONS}
          currentNum="1.0.0"
          defaultNum="1.1.0"
          {versionHref}
          onToggle={action('onToggle')}
          onRetry={action('onRetry')}
          onSelect={action('onSelect')}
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
    width: 360px;
    background: var(--surface);
  }
</style>

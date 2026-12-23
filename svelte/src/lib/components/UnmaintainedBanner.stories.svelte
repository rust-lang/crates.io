<script module lang="ts">
  import preview from '../../../.storybook/preview';
  import UnmaintainedBanner from './UnmaintainedBanner.svelte';

  const { Story } = preview.meta({
    title: 'UnmaintainedBanner',
    component: UnmaintainedBanner,
    tags: ['autodocs'],
    args: {
      unmaintained: {
        id: 'RUSTSEC-2021-0139',
        url: 'https://rustsec.org/advisories/RUSTSEC-2021-0139.html',
      },
    },
  });
</script>

<Story name="Default" />

<script module lang="ts">
  import preview from '../../../../.storybook/preview';
  import IntroBlurb from './IntroBlurb.svelte';

  const { Story } = preview.meta({
    title: 'Frontpage/IntroBlurb',
    component: IntroBlurb,
    tags: ['autodocs'],
  });
</script>

<Story name="Loading" />

<Story
  name="Loaded"
  args={{
    summary: {
      num_downloads: 123_456_789,
      num_crates: 150_000,
      new_crates: [],
      most_downloaded: [],
      most_recently_downloaded: [],
      just_updated: [],
      popular_keywords: [],
      popular_categories: [],
    },
  }}
/>

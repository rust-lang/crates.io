import { defineMain } from '@storybook/sveltekit/node';

export default defineMain({
  core: {
    disableTelemetry: true,
  },
  framework: '@storybook/sveltekit',
  stories: ['../src/**/*.stories.@(js|ts|svelte)'],
  addons: ['@chromatic-com/storybook', '@storybook/addon-vitest', '@storybook/addon-a11y', '@storybook/addon-docs'],
});

import addonChromatic from '@chromatic-com/storybook';
import addonA11y from '@storybook/addon-a11y';
import addonDocs from '@storybook/addon-docs';
import addonVitest from '@storybook/addon-vitest';
import { definePreview } from '@storybook/sveltekit';
import { themes } from 'storybook/theming';

import 'virtual:uno.css';
import '../src/lib/css/global.css';

import ColorSchemeDecorator from '../src/lib/storybook/ColorSchemeDecorator.svelte';
import HeaderSearchDecorator from '../src/lib/storybook/HeaderSearchDecorator.svelte';
import NotificationDecorator from '../src/lib/storybook/NotificationDecorator.svelte';
import SessionDecorator from '../src/lib/storybook/SessionDecorator.svelte';

const THEME_ITEMS = [
  { value: 'light', icon: 'sun' },
  { value: 'dark', icon: 'moon' },
  { value: 'system', icon: 'mirror' },
] as const;

export default definePreview({
  addons: [addonChromatic(), addonVitest(), addonA11y(), addonDocs()],
  decorators: [
    (_, context) => {
      let { theme } = context.globals;
      return {
        Component: ColorSchemeDecorator,
        props: {
          theme: theme === '_reset' ? 'system' : theme,
        },
      };
    },
    () => ({ Component: HeaderSearchDecorator }),
    () => ({ Component: NotificationDecorator }),
    () => ({ Component: SessionDecorator }),
  ],
  globalTypes: {
    theme: {
      description: 'Global theme for components',
      toolbar: {
        title: 'Theme',
        icon: 'mirror',
        items: THEME_ITEMS.map(c => ({
          ...c,
          title: c.value.charAt(0).toUpperCase() + c.value.slice(1),
        })),
        dynamicTitle: true,
      },
    },
  },
  initialGlobals: {
    backgrounds: { value: 'content' },
    theme: { value: 'system' },
  },
  parameters: {
    backgrounds: {
      options: {
        content: { name: 'Dynamic', value: 'var(--main-bg)' },
        header: { name: 'Header', value: 'var(--header-bg-color)' },
      },
    },
    controls: {
      matchers: {
        color: /(background|color)$/i,
        date: /Date$/i,
      },
    },
    docs: {
      // Storybook's docs pages default to light theme regardless of system preference.
      // The `normal` theme adapts to system preference, so we set it here to keep things consistent.
      theme: themes.normal,
    },
  },
});

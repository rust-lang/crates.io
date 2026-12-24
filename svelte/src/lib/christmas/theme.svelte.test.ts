import { afterEach, describe, expect, test, vi } from 'vitest';

import { ChristmasTheme } from './theme.svelte.ts';

vi.mock('./art.ts', () => {
  throw new TypeError('Failed to fetch dynamically imported module');
});

describe('ChristmasTheme', () => {
  afterEach(() => {
    vi.useRealTimers();
  });

  test('turns off if the art fails to load', async () => {
    vi.useFakeTimers({ now: new Date('2026-12-24T12:00:00'), toFake: ['Date'] });

    let theme = new ChristmasTheme();
    expect(theme.active).toBe(true);

    await expect.poll(() => theme.active).toBe(false);
    expect(theme.art).toBeUndefined();
  });
});

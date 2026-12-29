import { afterEach, describe, expect, test, vi } from 'vitest';

import { ChristmasTheme } from './theme.svelte.ts';

vi.mock('./art.ts', () => {
  throw new TypeError('Failed to fetch dynamically imported module');
});

describe('ChristmasTheme', () => {
  afterEach(() => {
    localStorage.clear();
    vi.useRealTimers();
  });

  test('turns off if the art fails to load', async () => {
    vi.useFakeTimers({ now: new Date('2026-12-24T12:00:00'), toFake: ['Date'] });

    let theme = new ChristmasTheme();
    expect(theme.active).toBe(true);

    await expect.poll(() => theme.active).toBe(false);
    expect(theme.art).toBeUndefined();

    // The failure is not a choice of the visitor, so the next page load tries again.
    expect(new ChristmasTheme().active).toBe(true);
  });

  test('remembers that it was disabled', () => {
    vi.useFakeTimers({ now: new Date('2026-12-24T12:00:00'), toFake: ['Date'] });

    let theme = new ChristmasTheme();
    theme.toggle();
    expect(theme.active).toBe(false);
    expect(new ChristmasTheme().active).toBe(false);

    theme.toggle();
    expect(theme.active).toBe(true);
    expect(new ChristmasTheme().active).toBe(true);
  });
});

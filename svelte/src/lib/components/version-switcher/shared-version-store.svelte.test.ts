import { describe, expect, test } from 'vitest';

import { SharedVersionStore } from './shared-version-store.svelte';

describe('SharedVersionStore', () => {
  test('keeps the store until another crate is opened', () => {
    let crate = $state.raw({ id: 'foo' });
    let sharedStore = new SharedVersionStore(() => crate.id);
    let store = sharedStore.current;

    // Reloaded layout data contains a new object for the same crate.
    crate = { id: 'foo' };
    expect(sharedStore.current).toBe(store);

    crate = { id: 'bar' };
    expect(sharedStore.current).not.toBe(store);
  });

  test('replaces the store after a reset', () => {
    let crate = $state.raw({ id: 'foo' });
    let sharedStore = new SharedVersionStore(() => crate.id);
    let store = sharedStore.current;

    sharedStore.reset();
    let newStore = sharedStore.current;
    expect(newStore).not.toBe(store);

    crate = { id: 'foo' };
    expect(sharedStore.current).toBe(newStore);

    crate = { id: 'bar' };
    expect(sharedStore.current).not.toBe(newStore);
  });

  test('allows a reset after the crate data is gone', () => {
    let data = $state.raw<{ crate?: { id: string } }>({ crate: { id: 'foo' } });
    let sharedStore = new SharedVersionStore(() => data.crate!.id);
    expect(sharedStore.current).toBeDefined();

    // A yank request can finish after the user left the crate's pages.
    data = {};
    expect(() => sharedStore.reset()).not.toThrow();
  });
});

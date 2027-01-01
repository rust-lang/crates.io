import { createContext } from 'svelte';

import { VersionStore } from './version-store.svelte';

/** Shares one `VersionStore` between the pages of a crate. */
export class SharedVersionStore {
  #crateName: string;
  #resetCount = $state(0);

  /** The store of the current crate. Opening another crate or calling `reset()` replaces it. */
  readonly current: VersionStore;

  constructor(getCrateName: () => string) {
    this.#crateName = $derived(getCrateName());
    this.current = $derived.by(() => {
      void this.#resetCount;
      return new VersionStore(this.#crateName);
    });
  }

  /** Discards the loaded versions, for example because one of them was yanked. */
  reset() {
    this.#resetCount += 1;
  }
}

export const [getSharedVersionStore, setSharedVersionStore] = createContext<SharedVersionStore>();

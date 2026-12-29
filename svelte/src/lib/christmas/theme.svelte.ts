import * as storage from '#lib/utils/local-storage.ts';
import { isChristmasSeason } from './season.ts';

const STORAGE_KEY = 'christmas-theme';

/**
 * Decides whether the Christmas theme is shown, and loads its art only if it is. The season is checked once per page
 * load, so open tabs keep their look when it starts or ends. During the season, the theme is on until the visitor
 * disables it.
 */
export class ChristmasTheme {
  /** Whether the visitor can turn the theme on and off. */
  readonly inSeason = isChristmasSeason();

  /** Whether the pages reserve space for the decorations and show them. */
  active = $state(false);

  /** The decorations. `undefined` until they are loaded. */
  art = $state.raw<typeof import('./art.ts')>();

  constructor() {
    if (this.inSeason && storage.getItem(STORAGE_KEY) !== 'off') this.#activate();
  }

  /** Turns the theme on or off, and remembers the choice for the next page load. */
  toggle() {
    if (this.active) this.active = false;
    else this.#activate();

    storage.setItem(STORAGE_KEY, this.active ? 'on' : 'off');
  }

  #activate() {
    this.active = true;

    // The site has no SSR, but SvelteKit still creates a server build and links the styles of all its imports in
    // `200.html`. This line removes the import from that build. Otherwise every visitor would download the styles.
    if (import.meta.env.SSR) return;

    // The page works without decorations, so a failed download only turns the theme off.
    import('./art.ts').then(
      art => (this.art = art),
      () => (this.active = false),
    );
  }

  /** Turns the theme off if the art throws an error while rendering. */
  onRenderError = (error: unknown) => {
    console.error(error);
    this.active = false;
  };
}

export const christmasTheme = new ChristmasTheme();

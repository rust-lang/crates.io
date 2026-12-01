import type { components } from '@crates-io/api-client';

import { createClient } from '@crates-io/api-client';

import { compareReleaseTracks, releaseTrackName } from './release-track';

type Version = components['schemas']['Version'];
type ReleaseTrackDetails = components['schemas']['ReleaseTrackDetails'];
export type ReleaseTrack = ReleaseTrackDetails & { name: string };

// A smaller first page fills the list sooner.
const PER_PAGE_FIRST = 25;
const PER_PAGE = 50;
const PER_PAGE_ALL = 100;

/** Loads the versions of a crate in semver order, one page at a time. */
export class VersionStore {
  #crateName: string;
  #nextPage: string | null = $state('?sort=semver');
  #request: Promise<void> | null = null;

  versions: Version[] = $state.raw([]);
  /** The release tracks of the crate, highest first. Loaded with the first page. */
  releaseTracks: ReleaseTrack[] = $state.raw([]);
  /** The number of versions of the crate, or `null` until the first page is loaded. */
  total: number | null = $state(null);
  isLoading = $state(false);
  error = $state(false);

  constructor(crateName: string) {
    this.#crateName = crateName;
  }

  get isComplete(): boolean {
    return this.#nextPage === null;
  }

  /** Loads the next page, unless a request is already running or all versions are loaded. */
  loadMore(): Promise<void> {
    return this.#loadNextPage(this.versions.length === 0 ? PER_PAGE_FIRST : PER_PAGE);
  }

  /** Loads all remaining pages with larger page sizes, until all versions are loaded or a request fails. */
  async loadAll(): Promise<void> {
    do {
      await this.#loadNextPage(PER_PAGE_ALL);
    } while (this.#nextPage !== null && !this.error);
  }

  /**
   * Loads pages with larger page sizes until all versions of the release track `name` (`1`, `0.4`) are
   * loaded or a request fails. Versions are loaded in semver order, so this also loads all higher tracks.
   */
  async loadThrough(name: string): Promise<void> {
    while (!this.isReleaseTrackLoaded(name)) {
      await this.#loadNextPage(PER_PAGE_ALL);
      if (this.error) return;
    }
  }

  /** Returns whether all versions of the release track `name` (`1`, `0.4`) are loaded. */
  isReleaseTrackLoaded(name: string): boolean {
    if (this.isComplete) return true;

    let lastVersion = this.versions.at(-1);
    return lastVersion !== undefined && compareReleaseTracks(releaseTrackName(lastVersion.num), name) < 0;
  }

  #loadNextPage(perPage: number): Promise<void> {
    if (this.#nextPage === null) return Promise.resolve();

    this.#request ??= this.#load(this.#nextPage, perPage).finally(() => (this.#request = null));
    return this.#request;
  }

  async #load(nextPage: string, perPage: number) {
    this.isLoading = true;
    this.error = false;
    try {
      let client = createClient();
      // `next_page` repeats the `include` parameter, but only the first page needs the release tracks.
      // eslint-disable-next-line svelte/prefer-svelte-reactivity
      let searchParams = new URLSearchParams(nextPage);
      searchParams.delete('include');
      let params = Object.fromEntries(searchParams) as Record<string, string>;
      let isFirstPage = this.versions.length === 0;
      let query = { ...params, per_page: perPage, ...(isFirstPage && { include: 'release_tracks' }) };
      let response = await client.GET('/api/v1/crates/{name}/versions', {
        params: { path: { name: this.#crateName }, query },
      });

      if (response.error) {
        this.error = true;
      } else {
        let { versions, meta } = response.data;
        this.versions = [...this.versions, ...versions];
        this.#nextPage = meta.next_page ?? null;
        // The API reports a total of 0 for empty pages.
        if (isFirstPage) this.total = meta.total;
        if (meta.release_tracks) this.releaseTracks = sortReleaseTracks(meta.release_tracks);
      }
    } catch {
      this.error = true;
    } finally {
      this.isLoading = false;
    }
  }
}

// JS enumerates integer-like keys (`48`) before other keys (`0.152`), so the order of the API response is lost.
function sortReleaseTracks(tracks: Record<string, ReleaseTrackDetails>): ReleaseTrack[] {
  return Object.entries(tracks)
    .map(([name, details]) => ({ name, ...details }))
    .toSorted((a, b) => compareReleaseTracks(b.name, a.name));
}

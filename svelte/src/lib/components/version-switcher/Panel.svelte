<script lang="ts">
  import type { ResolvedPathname } from '$app/types';
  import type { VersionRowData } from './Row.svelte';
  import type { ReleaseTrack } from './version-store.svelte';

  import { onMount, untrack } from 'svelte';
  import { SvelteSet } from 'svelte/reactivity';

  import LoadingSpinner from '#lib/components/LoadingSpinner.svelte';
  import { filterVersions } from './filter-versions';
  import { releaseTrackName } from './release-track';
  import ReleaseTracks from './ReleaseTracks.svelte';
  import Row from './Row.svelte';

  // Crates with more versions show their release tracks instead of a flat list, if they have several tracks.
  const MAX_FLAT_VERSIONS = 20;

  interface Props {
    versions: VersionRowData[];
    /** The release tracks of the crate, highest first. */
    releaseTracks: ReleaseTrack[];
    /** The number of versions of the crate, or `null` until the first page is loaded. */
    total: number | null;
    isComplete: boolean;
    isReleaseTrackLoaded: (name: string) => boolean;
    error: boolean;
    currentNum: string;
    defaultNum?: string;
    versionHref: (num: string) => ResolvedPathname;
    /** Called to load the first page, and when the user retries after the first page failed. */
    onLoadMore: () => Promise<void>;
    /** Called to load all remaining pages when the panel shows the flat list, including while the user searches. */
    onLoadAll: () => Promise<void>;
    /** Called to load the versions of an expanded release track, and when the user retries. */
    onLoadThrough: (name: string) => Promise<void>;
    /** Focuses the search field when the panel is shown. */
    focusSearch?: boolean;
    /** Called when a version link is clicked. */
    onSelect?: () => void;
  }

  let {
    versions,
    releaseTracks,
    total,
    isComplete,
    isReleaseTrackLoaded,
    error,
    currentNum,
    defaultNum,
    versionHref,
    onLoadMore,
    onLoadAll,
    onLoadThrough,
    focusSearch = false,
    onSelect,
  }: Props = $props();

  let isDestroyed = false;

  async function load() {
    if (versions.length === 0) {
      await onLoadMore();
      if (error || isDestroyed) return;
    }
    if (showReleaseTracks) {
      await Promise.all([...expandedTracks].map(name => onLoadThrough(name)));
    } else {
      await onLoadAll();
    }
  }

  onMount(() => () => (isDestroyed = true));

  // Props can be invalidated without changing. `$derived` only triggers the effect below for a different version.
  let currentVersion = $derived(currentNum);

  // The current version can change while the panel is open, for example after navigating back.
  $effect(() => {
    let name = releaseTrackName(currentVersion);
    untrack(() => {
      expandedTracks.add(name);
      if (!isComplete && !error) load();
    });
  });

  let showYanked = $state(false);
  let filteredVersions = $derived(
    showYanked ? versions : versions.filter(version => !version.yanked || version.num === currentNum),
  );

  let query = $state('');
  let isSearching = $derived(query.trim() !== '');
  let visibleVersions = $derived(filterVersions(filteredVersions, query, isComplete));

  let showReleaseTracks = $derived(
    !isSearching && total !== null && total > MAX_FLAT_VERSIONS && releaseTracks.length > 1,
  );

  let expandedTracks = new SvelteSet<string>();

  function toggleTrack(name: string) {
    if (expandedTracks.delete(name)) return;

    expandedTracks.add(name);
    // After an error, this also resumes loading the other expanded tracks.
    load();
  }

  // A popover renders its content before it is shown, and hidden elements can't be focused yet.
  function focusOnShow(input: HTMLInputElement) {
    if (!focusSearch) return;

    let frame = requestAnimationFrame(() => input.focus());
    return () => cancelAnimationFrame(frame);
  }

  function search() {
    if (isSearching) onLoadAll();
  }
</script>

<div class="panel">
  <input
    type="search"
    class="search"
    placeholder="Search versions, e.g. 1.3 or rc"
    aria-label="Search versions"
    autocomplete="off"
    bind:value={query}
    oninput={search}
    {@attach focusOnShow}
  />

  <!-- Preloading on hover would load every version page that scrolls past the pointer. -->
  <div class="scroll" data-sveltekit-preload-data="tap">
    {#if showReleaseTracks}
      <ReleaseTracks
        tracks={releaseTracks}
        {versions}
        expanded={expandedTracks}
        isLoaded={isReleaseTrackLoaded}
        {error}
        {showYanked}
        {currentNum}
        {defaultNum}
        {versionHref}
        onToggle={toggleTrack}
        onRetry={load}
        {onSelect}
      />
    {:else}
      <ul class="list">
        {#each visibleVersions as version (version.num)}
          <li>
            <Row
              {version}
              href={versionHref(version.num)}
              isCurrent={version.num === currentNum}
              isDefault={version.num === defaultNum}
              onClick={onSelect}
            />
          </li>
        {/each}
      </ul>

      {#if error}
        <div class="status" data-test-error>
          Failed to load versions.
          <button type="button" class="button-reset retry" onclick={load}>Try again</button>
        </div>
      {:else if isSearching}
        {#if !isComplete}
          <div class="status" data-test-search-status><LoadingSpinner label={null} /> Searching…</div>
        {:else if visibleVersions.length === 0}
          <div class="status" data-test-search-status>No matching versions</div>
        {/if}
      {:else if !isComplete}
        <div class="status" data-test-loading>
          <LoadingSpinner label={null} /> <span class="loading-label">Loading…</span>
        </div>
      {/if}
    {/if}
  </div>

  <div class="footer">
    <label class="toggle">
      <input type="checkbox" bind:checked={showYanked} />
      Show yanked
    </label>
  </div>
</div>

<style>
  /* Fills the remaining space of a flex column container, so the container can limit its height. */
  .panel {
    display: flex;
    flex-direction: column;
    flex: 1;
    min-height: 0;
  }

  .search {
    margin: var(--space-2xs);
    padding: var(--space-3xs) var(--space-2xs);
    font-size: 14px;
  }

  .scroll {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    overscroll-behavior: contain;
  }

  .list {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .status {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-2xs);
    padding: var(--space-xs);
    color: var(--main-color-light);
    font-size: 12px;
  }

  /* Centers the spinner on the capital letters. Centered on the line box, it looks too low. */
  .loading-label {
    text-box: trim-both cap alphabetic;
  }

  .retry {
    color: var(--link-color);
    text-decoration: underline;
    cursor: pointer;
  }

  .footer {
    display: flex;
    align-items: center;
    padding: 0 var(--space-xs);
    border-top: 1px solid var(--gray-border);
    font-size: 12px;
  }

  .toggle {
    display: flex;
    align-items: center;
    gap: var(--space-3xs);
    min-height: 32px;
    cursor: pointer;

    @media (max-width: 550px) {
      min-height: 48px;
    }
  }
</style>

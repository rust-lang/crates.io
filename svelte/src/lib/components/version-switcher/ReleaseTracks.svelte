<script lang="ts">
  import type { ResolvedPathname } from '$app/types';
  import type { VersionRowData } from './Row.svelte';
  import type { ReleaseTrack } from './version-store.svelte';

  import Icon from '#lib/components/Icon.svelte';
  import LoadingSpinner from '#lib/components/LoadingSpinner.svelte';
  import { formatMonthRange } from './format-month-range';
  import { releaseTrackName } from './release-track';
  import Row from './Row.svelte';

  interface Props {
    /** The release tracks of the crate, highest first. */
    tracks: ReleaseTrack[];
    /** The loaded versions, highest first. */
    versions: VersionRowData[];
    /** The names of the expanded tracks. */
    expanded: ReadonlySet<string>;
    /** Returns whether all versions of a track are loaded. */
    isLoaded: (name: string) => boolean;
    error: boolean;
    showYanked: boolean;
    currentNum: string;
    defaultNum?: string;
    versionHref: (num: string) => ResolvedPathname;
    /** Called when a track is clicked. */
    onToggle: (name: string) => void;
    /** Called when the user retries loading after an error. */
    onRetry: () => void;
    /** Called when a version link is clicked. */
    onSelect?: () => void;
  }

  let {
    tracks,
    versions,
    expanded,
    isLoaded,
    error,
    showYanked,
    currentNum,
    defaultNum,
    versionHref,
    onToggle,
    onRetry,
    onSelect,
  }: Props = $props();

  let id = $props.id();

  let visibleTracks = $derived(
    showYanked ? tracks : tracks.filter(track => !track.yanked || releaseTrackName(currentNum) === track.name),
  );
  let visibleVersions = $derived(
    showYanked ? versions : versions.filter(version => !version.yanked || version.num === currentNum),
  );

  function trackVersions(name: string) {
    return visibleVersions.filter(version => releaseTrackName(version.num) === name);
  }
</script>

<ul class="tracks">
  {#each visibleTracks as track (track.name)}
    {let isExpanded = $derived(expanded.has(track.name))}
    <li>
      <button
        type="button"
        class="track"
        aria-expanded={isExpanded}
        aria-controls="{id}-{track.name}"
        onclick={() => onToggle(track.name)}
        data-test-track
      >
        <Icon class="i-mdi:chevron-right chevron" />
        <span class="name">{track.name}.x</span>
        <span class="meta">{formatMonthRange(track.first_published, track.last_published)}</span>
      </button>

      <div id="{id}-{track.name}" class="versions" hidden={!isExpanded}>
        {#if isExpanded}
          <ul class="list">
            {#each trackVersions(track.name) as version (version.num)}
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

          {#if !isLoaded(track.name)}
            {#if error}
              <div class="status" data-test-error>
                Failed to load versions.
                <button type="button" class="button-reset retry" onclick={onRetry}>Try again</button>
              </div>
            {:else}
              <div class="status" data-test-loading>
                <LoadingSpinner label={null} /> <span class="loading-label">Loading…</span>
              </div>
            {/if}
          {/if}
        {/if}
      </div>
    </li>
  {/each}
</ul>

<style>
  .tracks,
  .list {
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .track {
    display: flex;
    align-items: baseline;
    gap: var(--space-3xs);
    width: 100%;
    padding: var(--space-3xs) var(--space-xs) var(--space-3xs) var(--space-2xs);
    border: none;
    background: none;
    color: inherit;
    font: inherit;
    font-variant-numeric: tabular-nums;
    text-align: left;
    cursor: pointer;

    &:hover {
      background: light-dark(var(--main-bg), hsl(0, 1%, 13%));
    }

    @media (max-width: 550px) {
      padding-block: var(--space-xs);
    }

    :global(.chevron) {
      align-self: center;
      color: var(--main-color-light);
    }

    &[aria-expanded='true'] :global(.chevron) {
      rotate: 90deg;
    }
  }

  .name {
    font-weight: 600;
  }

  .meta {
    flex-shrink: 0;
    margin-left: auto;
    color: var(--main-color-light);
    font-size: 12px;
  }

  /* Aligns the version numbers with the track name. */
  .versions {
    --row-indent: calc(var(--space-2xs) + 1em + var(--space-3xs));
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
</style>

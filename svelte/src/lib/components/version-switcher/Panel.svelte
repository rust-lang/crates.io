<script lang="ts">
  import type { ResolvedPathname } from '$app/types';
  import type { VersionRowData } from './Row.svelte';

  import LoadingSpinner from '#lib/components/LoadingSpinner.svelte';
  import Row from './Row.svelte';

  interface Props {
    versions: VersionRowData[];
    isComplete: boolean;
    error: boolean;
    currentNum: string;
    defaultNum?: string;
    versionHref: (num: string) => ResolvedPathname;
    /** Called when the end of the list scrolls into view, or when the user retries after an error. */
    onLoadMore: () => void;
    /** Called when a version link is clicked. */
    onSelect?: () => void;
  }

  let { versions, isComplete, error, currentNum, defaultNum, versionHref, onLoadMore, onSelect }: Props = $props();

  function loadWhenVisible(loadingRow: HTMLElement) {
    let options = { root: loadingRow.parentElement, rootMargin: '100px' };
    let observer = new IntersectionObserver(entries => {
      let isVisible = entries.some(entry => entry.isIntersecting);
      if (isVisible) onLoadMore();
    }, options);
    observer.observe(loadingRow);
    return () => observer.disconnect();
  }

  let showYanked = $state(false);
  let visibleVersions = $derived(
    showYanked ? versions : versions.filter(version => !version.yanked || version.num === currentNum),
  );
</script>

<div class="panel">
  <div class="scroll">
    <!-- Preloading on hover would load every version page that scrolls past the pointer. -->
    <ul class="list" data-sveltekit-preload-data="tap">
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
        <button type="button" class="button-reset retry" onclick={onLoadMore}>Try again</button>
      </div>
    {:else if !isComplete}
      <!-- Create a new loading row for each page. If all new versions are hidden, the row stays in view, and only a new observer loads the next page. -->
      {#key versions.length}
        <div class="status" {@attach loadWhenVisible} data-test-loading>
          <LoadingSpinner label={null} /> <span class="loading-label">Loading…</span>
        </div>
      {/key}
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

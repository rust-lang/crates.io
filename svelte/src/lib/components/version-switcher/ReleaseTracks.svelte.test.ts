import type { ResolvedPathname } from '$app/types';
import type { ComponentProps } from 'svelte';
import type { ReleaseTrack } from './version-store.svelte';

import { describe, expect, it, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page } from 'vitest/browser';

import ReleaseTracks from './ReleaseTracks.svelte';

function createTrack(
  name: string,
  highest: string,
  firstPublished: string,
  lastPublished: string,
  yanked = false,
): ReleaseTrack {
  return {
    name,
    highest,
    yanked,
    count: 2,
    first_published: firstPublished,
    last_published: lastPublished,
  };
}

const TRACKS = [
  createTrack('1', '1.1.0', '2020-12-15T12:00:00Z', '2026-10-15T12:00:00Z'),
  createTrack('0.4', '0.4.1', '2026-02-15T12:00:00Z', '2026-05-15T12:00:00Z'),
  createTrack('0.3', '0.3.0', '2019-05-15T12:00:00Z', '2019-05-20T12:00:00Z', true),
];

const VERSIONS = ['1.1.0', '1.0.0', '0.4.1', '0.4.0'].map(num => ({
  num,
  created_at: '2026-05-04T00:00:00Z',
  yanked: false,
}));

async function renderTracks(props: Partial<ComponentProps<typeof ReleaseTracks>> = {}) {
  let onToggle = vi.fn();
  let onRetry = vi.fn();
  let result = await render(ReleaseTracks, {
    tracks: TRACKS,
    versions: VERSIONS,
    expanded: new Set<string>(),
    isLoaded: () => true,
    error: false,
    showYanked: false,
    currentNum: '1.0.0',
    versionHref: num => `/crates/foo/${num}` as ResolvedPathname,
    onToggle,
    onRetry,
    ...props,
  });
  return { ...result, onToggle, onRetry };
}

describe('version-switcher/ReleaseTracks', () => {
  let tracks = page.getByCSS('[data-test-track]');
  let rows = page.getByCSS('[data-test-row]');
  let loading = page.getByCSS('[data-test-loading]');
  let errorMessage = page.getByCSS('[data-test-error]');

  it('shows a collapsed row per track with its date range', async () => {
    await renderTracks();

    expect(tracks.all()).toHaveLength(2);
    await expect.element(tracks.nth(0)).toHaveTextContent('1.x Dec 2020 – Oct 2026');
    await expect.element(tracks.nth(1)).toHaveTextContent('0.4.x Feb – May 2026');
    await expect.element(tracks.nth(0)).toHaveAttribute('aria-expanded', 'false');
    expect(rows.all()).toHaveLength(0);
  });

  it('calls `onToggle` when a track is clicked', async () => {
    let { onToggle } = await renderTracks();

    await tracks.nth(1).click();
    expect(onToggle).toHaveBeenCalledExactlyOnceWith('0.4');
  });

  it('shows the versions of the expanded tracks', async () => {
    await renderTracks({ expanded: new Set(['0.4']) });

    await expect.element(tracks.nth(0)).toHaveAttribute('aria-expanded', 'false');
    await expect.element(tracks.nth(1)).toHaveAttribute('aria-expanded', 'true');
    let versions = document.getElementById(tracks.nth(1).element().getAttribute('aria-controls')!);
    expect(versions?.querySelectorAll('[data-test-row]')).toHaveLength(2);
    expect(rows.all().map(row => row.element().getAttribute('href'))).toEqual([
      '/crates/foo/0.4.1',
      '/crates/foo/0.4.0',
    ]);
  });

  it('shows pre-releases in their track', async () => {
    let versions = ['1.0.0', '1.0.0-rc.1', '0.4.1'].map(num => ({
      num,
      created_at: '2026-05-04T00:00:00Z',
      yanked: false,
    }));
    await renderTracks({ versions, expanded: new Set(['1']) });

    expect(rows.all().map(row => row.element().getAttribute('href'))).toEqual([
      '/crates/foo/1.0.0',
      '/crates/foo/1.0.0-rc.1',
    ]);
  });

  it('shows versions with numbers that are too large for JS in their track', async () => {
    let num = '18446744073709551615.0.0';
    let track = createTrack('18446744073709551615', num, '2022-06-25T12:00:00Z', '2022-06-25T12:00:00Z');
    let versions = [{ num, created_at: '2022-06-25T12:00:00Z', yanked: false }, ...VERSIONS];
    await renderTracks({ tracks: [track, ...TRACKS], versions, expanded: new Set([track.name]) });

    expect(rows.all().map(row => row.element().getAttribute('href'))).toEqual([`/crates/foo/${num}`]);
  });

  it('marks the current and the default version', async () => {
    await renderTracks({ expanded: new Set(['1']), defaultNum: '1.1.0' });

    await expect.element(rows.nth(0)).toHaveTextContent('1.1.0 Default May 4, 2026');
    await expect.element(rows.nth(1)).toHaveAttribute('aria-current', 'page');
  });

  it('shows a loading row until all versions of an expanded track are loaded', async () => {
    let isLoaded = (name: string) => name !== '0.4';
    await renderTracks({ expanded: new Set(['1', '0.4']), isLoaded, versions: VERSIONS.slice(0, 2) });

    expect(loading.all()).toHaveLength(1);
    let versions = document.getElementById(tracks.nth(1).element().getAttribute('aria-controls')!);
    expect(versions?.querySelector('[data-test-loading]')).not.toBeNull();
  });

  it('offers to try again after an error', async () => {
    let isLoaded = (name: string) => name !== '0.4';
    let { onRetry } = await renderTracks({ expanded: new Set(['1', '0.4']), isLoaded, error: true });

    await expect.element(errorMessage).toHaveTextContent('Failed to load versions. Try again');
    await expect.element(loading).not.toBeInTheDocument();

    await page.getByRole('button', { name: 'Try again' }).click();
    expect(onRetry).toHaveBeenCalledOnce();
  });

  it('hides tracks with only yanked versions unless "Show yanked" is on', async () => {
    let { rerender } = await renderTracks();
    expect(tracks.all()).toHaveLength(2);

    await rerender({ showYanked: true });
    expect(tracks.all()).toHaveLength(3);
    await expect.element(tracks.nth(2)).toHaveTextContent('0.3.x May 2019');
  });

  it('hides yanked versions unless "Show yanked" is on', async () => {
    let versions = [
      { num: '1.2.0', created_at: '2026-05-04T00:00:00Z', yanked: true },
      { num: '1.1.0', created_at: '2026-05-04T00:00:00Z', yanked: false },
      { num: '1.0.0', created_at: '2026-05-04T00:00:00Z', yanked: true },
    ];
    let { rerender } = await renderTracks({ expanded: new Set(['1']), versions });
    // The current version stays visible even when it is yanked.
    expect(rows.all().map(row => row.element().getAttribute('href'))).toEqual([
      '/crates/foo/1.1.0',
      '/crates/foo/1.0.0',
    ]);

    await rerender({ showYanked: true });
    expect(rows.all()).toHaveLength(3);
  });

  it('shows the track of the current version even if all its versions are yanked', async () => {
    await renderTracks({ currentNum: '0.3.0' });

    expect(tracks.all()).toHaveLength(3);
  });
});

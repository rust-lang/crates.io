import type { ResolvedPathname } from '$app/types';
import type { ComponentProps } from 'svelte';

import { describe, expect, it, onTestFinished, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';

import Panel from './Panel.svelte';

function createVersions(count: number, { major = 1, minor = 0, yanked = false } = {}) {
  return Array.from({ length: count }, (_, i) => ({
    num: `${major}.${minor}.${count - 1 - i}`,
    created_at: '2026-05-04T00:00:00Z',
    yanked,
  }));
}

function createTrack(name: string, highest: string) {
  return {
    name,
    highest,
    yanked: false,
    count: 12,
    first_published: '2026-02-04T00:00:00Z',
    last_published: '2026-05-04T00:00:00Z',
  };
}

// 24 versions in two release tracks, which is enough for the panel to show the tracks
const TRACKS_PROPS = {
  versions: [...createVersions(12, { major: 2 }), ...createVersions(12)],
  total: 24,
  releaseTracks: [createTrack('2', '2.0.11'), createTrack('1', '1.0.11')],
};

async function renderPanel(props: Partial<ComponentProps<typeof Panel>> = {}) {
  // A fixed height makes the list scroll, so that the end of a long list is out of view.
  let target = document.createElement('div');
  target.style.cssText = 'display: flex; flex-direction: column; height: 200px';
  document.body.append(target);
  onTestFinished(() => target.remove());

  // Pending promises keep the panel from moving on to the next loading step.
  let onLoadMore = vi.fn(() => new Promise<void>(() => {}));
  let onLoadAll = vi.fn(() => new Promise<void>(() => {}));
  let onLoadThrough = vi.fn<(name: string) => Promise<void>>(() => new Promise(() => {}));
  let { rerender, unmount } = await render(Panel, {
    target,
    props: {
      versions: [],
      releaseTracks: [],
      total: null,
      isComplete: false,
      isReleaseTrackLoaded: () => false,
      error: false,
      currentNum: '1.0.1',
      versionHref: num => `/crates/foo/${num}` as ResolvedPathname,
      onLoadMore,
      onLoadAll,
      onLoadThrough,
      ...props,
    },
  });
  return { onLoadMore, onLoadAll, onLoadThrough, rerender, unmount };
}

function nextFrame() {
  return new Promise(resolve => requestAnimationFrame(resolve));
}

describe('version-switcher/Panel', () => {
  let rows = page.getByCSS('[data-test-row]');
  let loading = page.getByCSS('[data-test-loading]');
  let errorMessage = page.getByCSS('[data-test-error]');
  let showYanked = page.getByRole('checkbox', { name: 'Show yanked' });
  let search = page.getByRole('searchbox', { name: 'Search versions' });
  let searchStatus = page.getByCSS('[data-test-search-status]');
  let tracks = page.getByCSS('[data-test-track]');

  it('shows a row per version', async () => {
    await renderPanel({ versions: createVersions(3), isComplete: true, defaultNum: '1.0.2' });

    await expect.element(rows.nth(0)).toHaveAttribute('href', '/crates/foo/1.0.2');
    await expect.element(rows.nth(0)).toHaveTextContent('1.0.2 Default May 4, 2026');
    await expect.element(rows.nth(1)).toHaveAttribute('aria-current', 'page');
    await expect.element(rows.nth(2)).toHaveTextContent('1.0.0 May 4, 2026');
    expect(rows.all()).toHaveLength(3);
    await expect.element(loading).not.toBeInTheDocument();
  });

  it('calls `onSelect` when a version is clicked', async () => {
    let onSelect = vi.fn();
    // Fragment links keep the test page from navigating away.
    let versionHref = (num: string) => `#${num}` as ResolvedPathname;
    await renderPanel({ versions: createVersions(3), isComplete: true, versionHref, onSelect });

    await userEvent.click(rows.nth(1));
    expect(onSelect).toHaveBeenCalledOnce();
  });

  it('loads the first page right away', async () => {
    let { onLoadMore, onLoadAll } = await renderPanel();

    await expect.element(loading).toHaveTextContent('Loading…');
    await expect.poll(() => onLoadMore).toHaveBeenCalledOnce();
    expect(onLoadAll).not.toHaveBeenCalled();
  });

  it('loads all remaining pages without scrolling', async () => {
    let { onLoadMore, onLoadAll } = await renderPanel({ versions: createVersions(50) });

    await expect.element(loading).toHaveTextContent('Loading…');
    await expect.poll(() => onLoadAll).toHaveBeenCalledOnce();
    expect(onLoadMore).not.toHaveBeenCalled();
  });

  it('stops loading once all versions are loaded', async () => {
    let { onLoadMore, onLoadAll } = await renderPanel({ versions: createVersions(3), isComplete: true });

    await nextFrame();
    expect(onLoadMore).not.toHaveBeenCalled();
    expect(onLoadAll).not.toHaveBeenCalled();
  });

  it('loads all remaining pages once the first page arrives', async () => {
    let firstPage = Promise.withResolvers<void>();
    let onLoadMore = vi.fn(() => firstPage.promise);
    let { onLoadAll } = await renderPanel({ onLoadMore });
    await expect.poll(() => onLoadMore).toHaveBeenCalledOnce();
    expect(onLoadAll).not.toHaveBeenCalled();

    firstPage.resolve();
    await expect.poll(() => onLoadAll).toHaveBeenCalledOnce();
    expect(onLoadMore).toHaveBeenCalledOnce();
  });

  it('stops loading after the first page fails', async () => {
    let firstPage = Promise.withResolvers<void>();
    let onLoadMore = vi.fn(() => firstPage.promise);
    let { onLoadAll, rerender } = await renderPanel({ onLoadMore });
    await expect.poll(() => onLoadMore).toHaveBeenCalledOnce();

    await rerender({ error: true });
    firstPage.resolve();
    await expect.element(errorMessage).toBeInTheDocument();
    expect(onLoadAll).not.toHaveBeenCalled();
  });

  it('stops loading when it is closed before the first page arrives', async () => {
    let firstPage = Promise.withResolvers<void>();
    let onLoadMore = vi.fn(() => firstPage.promise);
    let { onLoadAll, unmount } = await renderPanel({ onLoadMore });
    await expect.poll(() => onLoadMore).toHaveBeenCalledOnce();

    await unmount();
    firstPage.resolve();
    await nextFrame();
    expect(onLoadAll).not.toHaveBeenCalled();
  });

  it('hides yanked versions unless "Show yanked" is checked', async () => {
    let versions = [...createVersions(2, { minor: 1 }), ...createVersions(2, { yanked: true })];
    await renderPanel({ versions, isComplete: true, currentNum: '1.0.0' });

    await expect.element(showYanked).not.toBeChecked();
    // The current version stays visible even when it is yanked.
    expect(rows.all().map(row => row.element().getAttribute('href'))).toEqual([
      '/crates/foo/1.1.1',
      '/crates/foo/1.1.0',
      '/crates/foo/1.0.0',
    ]);

    await showYanked.click();
    await expect.poll(() => rows.all()).toHaveLength(4);
  });

  it('offers to try again after an error', async () => {
    let { onLoadMore, onLoadAll } = await renderPanel({ versions: createVersions(3), error: true });

    await expect.element(errorMessage).toHaveTextContent('Failed to load versions. Try again');
    await expect.element(loading).not.toBeInTheDocument();

    onLoadAll.mockClear();
    await page.getByRole('button', { name: 'Try again' }).click();
    expect(onLoadAll).toHaveBeenCalledOnce();
    expect(onLoadMore).not.toHaveBeenCalled();
  });

  it('retries the first page after an error', async () => {
    let { onLoadMore, onLoadAll } = await renderPanel({ error: true });

    onLoadMore.mockClear();
    await page.getByRole('button', { name: 'Try again' }).click();
    expect(onLoadMore).toHaveBeenCalledOnce();
    expect(onLoadAll).not.toHaveBeenCalled();
  });

  it('filters the versions by the search query', async () => {
    let versions = [...createVersions(3, { minor: 1 }), ...createVersions(3)];
    let { onLoadAll } = await renderPanel({ versions, isComplete: true });

    await search.fill('1.1');
    await expect.poll(() => rows.all()).toHaveLength(3);
    await expect.element(rows.nth(0)).toHaveAttribute('href', '/crates/foo/1.1.2');
    expect(onLoadAll).toHaveBeenCalled();

    await search.fill('');
    await expect.poll(() => rows.all()).toHaveLength(6);
  });

  it('loads all versions while searching', async () => {
    let { onLoadAll } = await renderPanel({ versions: createVersions(3) });

    await search.fill('1.0');
    expect(onLoadAll).toHaveBeenCalled();
    await expect.element(searchStatus).toHaveTextContent('Searching…');
    await expect.element(loading).not.toBeInTheDocument();
  });

  it('only shows versions that start with the query followed by a separator while searching', async () => {
    let { rerender } = await renderPanel({ versions: createVersions(3) });

    await search.fill('1.0.');
    await expect.element(searchStatus).toHaveTextContent('Searching…');
    expect(rows.all()).toHaveLength(0);

    await rerender({ isComplete: true });
    await expect.poll(() => rows.all()).toHaveLength(3);
  });

  it('shows a hint when no version matches', async () => {
    await renderPanel({ versions: createVersions(3), isComplete: true });

    await search.fill('2.0');
    await expect.element(searchStatus).toHaveTextContent('No matching versions');
    expect(rows.all()).toHaveLength(0);
  });

  it('retries loading all versions after an error while searching', async () => {
    let { onLoadMore, onLoadAll } = await renderPanel({ versions: createVersions(3), error: true });

    await search.fill('1.0');
    onLoadAll.mockClear();
    await page.getByRole('button', { name: 'Try again' }).click();
    expect(onLoadAll).toHaveBeenCalledOnce();
    expect(onLoadMore).not.toHaveBeenCalled();
  });

  it('focuses the search field if `focusSearch` is set', async () => {
    await renderPanel({ versions: createVersions(3), isComplete: true, focusSearch: true });
    await expect.element(search).toHaveFocus();
  });

  it('shows the release tracks with the current track expanded for crates with many versions', async () => {
    let { onLoadAll, onLoadThrough } = await renderPanel(TRACKS_PROPS);

    expect(tracks.all()).toHaveLength(2);
    await expect.element(tracks.nth(0)).toHaveAttribute('aria-expanded', 'false');
    await expect.element(tracks.nth(1)).toHaveAttribute('aria-expanded', 'true');
    expect(rows.all()).toHaveLength(12);
    await expect.element(rows.nth(0)).toHaveAttribute('href', '/crates/foo/1.0.11');
    await expect.poll(() => onLoadThrough).toHaveBeenCalledExactlyOnceWith('1');
    expect(onLoadAll).not.toHaveBeenCalled();
  });

  it('calls `onSelect` when a version in a release track is clicked', async () => {
    let onSelect = vi.fn();
    let versionHref = (num: string) => `#${num}` as ResolvedPathname;
    await renderPanel({ ...TRACKS_PROPS, versionHref, onSelect });

    await userEvent.click(rows.nth(1));
    expect(onSelect).toHaveBeenCalledOnce();
  });

  it('expands the `0.x` release track of the current version', async () => {
    let { onLoadThrough } = await renderPanel({
      versions: [...createVersions(12), ...createVersions(12, { major: 0, minor: 4 })],
      total: 24,
      releaseTracks: [createTrack('1', '1.0.11'), createTrack('0.4', '0.4.11')],
      currentNum: '0.4.1',
    });

    await expect.element(tracks.nth(0)).toHaveAttribute('aria-expanded', 'false');
    await expect.element(tracks.nth(1)).toHaveAttribute('aria-expanded', 'true');
    await expect.poll(() => onLoadThrough).toHaveBeenCalledExactlyOnceWith('0.4');
  });

  it('expands and loads the release track of the current version when it changes', async () => {
    let { onLoadThrough, rerender } = await renderPanel({ ...TRACKS_PROPS, currentNum: '2.0.1' });
    await expect.poll(() => onLoadThrough).toHaveBeenCalledExactlyOnceWith('2');
    await expect.element(tracks.nth(1)).toHaveAttribute('aria-expanded', 'false');

    // Navigating back to another version of the crate keeps the panel open.
    await rerender({ currentNum: '1.0.1' });
    await expect.element(tracks.nth(0)).toHaveAttribute('aria-expanded', 'true');
    await expect.element(tracks.nth(1)).toHaveAttribute('aria-expanded', 'true');
    await expect.poll(() => onLoadThrough).toHaveBeenLastCalledWith('1');
  });

  it('expands a collapsed release track when the current version changes within it', async () => {
    let { rerender } = await renderPanel({ ...TRACKS_PROPS, currentNum: '1.0.11' });
    await expect.element(tracks.nth(1)).toHaveAttribute('aria-expanded', 'true');
    await userEvent.click(tracks.nth(1));
    await expect.element(tracks.nth(1)).toHaveAttribute('aria-expanded', 'false');

    await rerender({ currentNum: '1.0.1' });
    await expect.element(tracks.nth(1)).toHaveAttribute('aria-expanded', 'true');
  });

  it('loads the versions if the numbers of the current version are too large for JS', async () => {
    let currentNum = '18446744073709551615.0.0';
    let releaseTracks = [createTrack('18446744073709551615', currentNum), createTrack('1', '1.0.11')];
    let { onLoadThrough } = await renderPanel({ ...TRACKS_PROPS, releaseTracks, currentNum });

    await expect.element(tracks.nth(0)).toHaveAttribute('aria-expanded', 'true');
    await expect.poll(() => onLoadThrough).toHaveBeenCalledExactlyOnceWith('18446744073709551615');
  });

  it('loads the current track once the first page arrives', async () => {
    let firstPage = Promise.withResolvers<void>();
    let onLoadMore = vi.fn(() => firstPage.promise);
    let { onLoadAll, onLoadThrough, rerender } = await renderPanel({ onLoadMore });
    await expect.poll(() => onLoadMore).toHaveBeenCalledOnce();

    await rerender(TRACKS_PROPS);
    firstPage.resolve();
    await expect.poll(() => onLoadThrough).toHaveBeenCalledExactlyOnceWith('1');
    expect(onLoadAll).not.toHaveBeenCalled();
  });

  it('shows a flat list for crates with at most 20 versions', async () => {
    await renderPanel({ ...TRACKS_PROPS, total: 20 });

    expect(tracks.all()).toHaveLength(0);
    expect(rows.all()).toHaveLength(24);
  });

  it('shows a flat list for crates with a single release track', async () => {
    await renderPanel({ ...TRACKS_PROPS, releaseTracks: [createTrack('1', '1.0.11')] });

    expect(tracks.all()).toHaveLength(0);
    expect(rows.all()).toHaveLength(24);
  });

  it('loads the versions of a track when it is expanded', async () => {
    let { onLoadThrough } = await renderPanel(TRACKS_PROPS);
    await expect.poll(() => onLoadThrough).toHaveBeenCalledOnce();

    await tracks.nth(0).click();
    await expect.element(tracks.nth(0)).toHaveAttribute('aria-expanded', 'true');
    expect(onLoadThrough).toHaveBeenLastCalledWith('2');
    expect(rows.all()).toHaveLength(24);

    onLoadThrough.mockClear();
    await tracks.nth(1).click();
    await expect.element(tracks.nth(1)).toHaveAttribute('aria-expanded', 'false');
    expect(onLoadThrough).not.toHaveBeenCalled();
    expect(rows.all()).toHaveLength(12);
  });

  it('shows flat search results and keeps the expanded tracks', async () => {
    let { onLoadAll } = await renderPanel(TRACKS_PROPS);
    await tracks.nth(0).click();

    await search.fill('1.0.1');
    await expect.poll(() => rows.all()).toHaveLength(1);
    expect(tracks.all()).toHaveLength(0);
    expect(onLoadAll).toHaveBeenCalled();

    await search.fill('');
    await expect.poll(() => tracks.all()).toHaveLength(2);
    await expect.element(tracks.nth(0)).toHaveAttribute('aria-expanded', 'true');
    await expect.element(tracks.nth(1)).toHaveAttribute('aria-expanded', 'true');
  });

  it('retries loading all versions after an error while searching the release tracks', async () => {
    let { onLoadAll, onLoadThrough } = await renderPanel({ ...TRACKS_PROPS, error: true });

    await search.fill('1.0');
    onLoadAll.mockClear();
    onLoadThrough.mockClear();
    await page.getByRole('button', { name: 'Try again' }).click();
    expect(onLoadAll).toHaveBeenCalledOnce();
    expect(onLoadThrough).not.toHaveBeenCalled();
  });

  it('retries loading every expanded track after an error', async () => {
    let { onLoadAll, onLoadThrough } = await renderPanel({ ...TRACKS_PROPS, error: true });
    await tracks.nth(0).click();

    onLoadThrough.mockClear();
    await page.getByRole('button', { name: 'Try again' }).first().click();
    expect(onLoadThrough).toHaveBeenCalledTimes(2);
    expect(onLoadThrough).toHaveBeenCalledWith('1');
    expect(onLoadThrough).toHaveBeenCalledWith('2');
    expect(onLoadAll).not.toHaveBeenCalled();
  });
});

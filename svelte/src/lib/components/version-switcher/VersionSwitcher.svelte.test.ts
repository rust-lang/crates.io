import type { ResolvedPathname } from '$app/types';

import { db, handlers } from '@crates-io/msw';
import { http, HttpResponse } from 'msw';
import { afterEach, describe, expect, vi } from 'vitest';
import { render } from 'vitest-browser-svelte';
import { page, userEvent } from 'vitest/browser';

import { test } from '../../../test/msw';
import { VersionStore } from './version-store.svelte';
import VersionSwitcher from './VersionSwitcher.svelte';

afterEach(() => db.reset());

async function renderSwitcher(nums = ['1.0.0', '1.1.0', '1.2.0']) {
  let crate = await db.crate.create({ name: 'foo' });
  for (let num of nums) {
    await db.version.create({ crate, num });
  }

  // Fragment links keep the test page from navigating away.
  let versionHref = (num: string) => `#${num}` as ResolvedPathname;
  let store = new VersionStore('foo');
  let { rerender } = await render(VersionSwitcher, { store, crateName: 'foo', currentNum: '1.1.0', versionHref });
  return { store, rerender };
}

describe('version-switcher/VersionSwitcher', () => {
  let trigger = page.getByRole('button', { name: 'v1.1.0' });
  let rows = page.getByCSS('[data-test-row]');
  let dialog = page.getByRole('dialog', { name: 'foo versions' });
  let search = page.getByRole('searchbox', { name: 'Search versions' });
  let errorMessage = page.getByCSS('[data-test-error]');
  let tracks = page.getByCSS('[data-test-track]');
  let loading = page.getByCSS('[data-test-loading]');

  test('shows the versions in a popover on wide screens', async ({ worker }) => {
    worker.use(...handlers);
    await page.viewport(1280, 800);
    await renderSwitcher();

    await expect.element(trigger).toHaveAttribute('aria-expanded', 'false');
    await userEvent.click(trigger);
    await expect.element(trigger).toHaveAttribute('aria-expanded', 'true');
    await expect.poll(() => rows.all()).toHaveLength(3);
    await expect.element(rows.nth(1)).toHaveAttribute('aria-current', 'page');
    await expect.element(dialog).not.toBeInTheDocument();
    await expect.element(search).toHaveFocus();

    await userEvent.click(rows.nth(0));
    await expect.element(rows.nth(0)).not.toBeInTheDocument();
    await expect.element(trigger).toHaveAttribute('aria-expanded', 'false');
  });

  test('shows the versions in a fullscreen dialog on narrow screens', async ({ worker }) => {
    worker.use(...handlers);
    await page.viewport(400, 800);
    await renderSwitcher();

    await userEvent.click(trigger);
    await expect.element(dialog).toBeVisible();
    await expect.poll(() => rows.all()).toHaveLength(3);
    // The on-screen keyboard would cover the list.
    await expect.element(search).not.toHaveFocus();

    await userEvent.click(rows.nth(0));
    await expect.element(dialog).not.toBeInTheDocument();
  });

  test('loads the first page when the trigger is hovered', async ({ worker }) => {
    worker.use(...handlers);
    await page.viewport(1280, 800);
    let { store } = await renderSwitcher();

    await userEvent.hover(trigger);
    await expect.poll(() => store.versions).toHaveLength(3);
    await expect.element(trigger).toHaveAttribute('aria-expanded', 'false');

    // Hovering again doesn't load more pages.
    let loadMore = vi.spyOn(store, 'loadMore');
    await userEvent.unhover(trigger);
    await userEvent.hover(trigger);
    expect(loadMore).not.toHaveBeenCalled();
  });

  test('keeps the error when the trigger is hovered while the panel is open', async ({ worker }) => {
    worker.use(...handlers);
    worker.use(http.get('/api/v1/crates/:name/versions', () => HttpResponse.json({}, { status: 500 })));
    await page.viewport(1280, 800);
    let { store } = await renderSwitcher();

    await userEvent.click(trigger);
    await expect.element(errorMessage).toBeInTheDocument();

    // Only "Try again" also loads the remaining pages.
    let loadMore = vi.spyOn(store, 'loadMore');
    await userEvent.hover(search);
    await userEvent.hover(trigger);
    expect(loadMore).not.toHaveBeenCalled();
    await expect.element(errorMessage).toBeInTheDocument();
  });

  test('loads the remaining versions when the panel is opened again after an error', async ({ worker }) => {
    worker.use(...handlers);
    await page.viewport(1280, 800);
    let { store } = await renderSwitcher(Array.from({ length: 30 }, (_, i) => `1.1.${i}`));

    // Hovering only loads the first page. The panel loads the remaining versions when it is opened.
    await userEvent.hover(trigger);
    await expect.poll(() => store.versions).toHaveLength(25);

    worker.use(http.get('/api/v1/crates/:name/versions', () => HttpResponse.json({}, { status: 500 }), { once: true }));
    await userEvent.click(trigger);
    await expect.element(errorMessage).toBeInTheDocument();
    expect(rows.all()).toHaveLength(25);

    await userEvent.keyboard('{Escape}');
    await expect.element(errorMessage).not.toBeInTheDocument();
    await userEvent.click(trigger);
    await expect.poll(() => rows.all()).toHaveLength(30);
    await expect.element(errorMessage).not.toBeInTheDocument();
  });

  test('loads the versions of another crate while the panel is open', async ({ worker }) => {
    worker.use(...handlers);
    await page.viewport(1280, 800);
    let { rerender } = await renderSwitcher();
    let crate = await db.crate.create({ name: 'bar' });
    await db.version.create({ crate, num: '1.1.0' });

    await userEvent.click(trigger);
    await expect.poll(() => rows.all()).toHaveLength(3);

    // Navigating back to another crate keeps the panel open.
    await rerender({ store: new VersionStore('bar'), crateName: 'bar' });
    await expect.poll(() => rows.all()).toHaveLength(1);
  });

  test('loads and searches all versions of the crate', async ({ worker }) => {
    worker.use(...handlers);
    await page.viewport(1280, 800);
    await renderSwitcher(Array.from({ length: 120 }, (_, i) => `1.0.${i}`));

    await userEvent.click(trigger);
    await expect.poll(() => rows.all()).toHaveLength(120);

    await userEvent.type(search, '1.0.5');
    await expect.poll(() => rows.all()).toHaveLength(1);
    await expect.element(rows.nth(0)).toHaveAttribute('href', '#1.0.5');
  });

  test('shows the release tracks with the current track expanded', async ({ worker }) => {
    worker.use(...handlers);
    await page.viewport(1280, 800);
    let nums = [
      ...Array.from({ length: 14 }, (_, i) => `1.0.${i}`),
      '1.1.0',
      ...Array.from({ length: 15 }, (_, i) => `2.0.${i}`),
    ];
    let { store } = await renderSwitcher(nums);

    await userEvent.click(trigger);
    await expect.poll(() => tracks.all()).toHaveLength(2);
    await expect.element(tracks.nth(0)).toHaveAttribute('aria-expanded', 'false');
    await expect.element(tracks.nth(1)).toHaveAttribute('aria-expanded', 'true');
    // The first page ends in the middle of the `1.x` track.
    await expect.poll(() => rows.all()).toHaveLength(15);
    await expect.element(rows.nth(0)).toHaveAttribute('href', '#1.1.0');
    await expect.element(loading).not.toBeInTheDocument();
    expect(store.isComplete).toBe(true);
  });

  test('resumes loading all expanded tracks when a track is expanded after an error', async ({ worker }) => {
    worker.use(...handlers);
    await page.viewport(1280, 800);
    let nums = [
      ...Array.from({ length: 110 }, (_, i) => `1.0.${i}`),
      '1.1.0',
      ...Array.from({ length: 40 }, (_, i) => `2.0.${i}`),
    ];
    let { store } = await renderSwitcher(nums);

    await userEvent.hover(trigger);
    await expect.poll(() => store.versions).toHaveLength(25);

    worker.use(http.get('/api/v1/crates/:name/versions', () => HttpResponse.json({}, { status: 500 }), { once: true }));
    await userEvent.click(trigger);
    await expect.element(errorMessage).toBeInTheDocument();

    // The next page completes the `2.x` track, but not the `1.x` track.
    await userEvent.click(tracks.nth(0));
    await expect.poll(() => rows.all()).toHaveLength(151);
    await expect.element(loading).not.toBeInTheDocument();
    await expect.element(errorMessage).not.toBeInTheDocument();
  });
});

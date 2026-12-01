import { db, handlers } from '@crates-io/msw';
import { http, HttpResponse } from 'msw';
import { afterEach, describe, expect } from 'vitest';

import { test } from '../../../test/msw';
import { VersionStore } from './version-store.svelte';

afterEach(() => db.reset());

async function createCrate(numVersions: number) {
  let crate = await db.crate.create({ name: 'foo' });
  for (let i = 0; i < numVersions; i++) {
    await db.version.create({ crate, num: `1.0.${i}` });
  }
}

function expectedNums(from: number, to: number) {
  let nums = [];
  for (let i = from; i >= to; i--) {
    nums.push(`1.0.${i}`);
  }
  return nums;
}

describe('VersionStore', () => {
  test('loads 25 versions first and then 50 per page in semver order', async ({ worker }) => {
    worker.use(...handlers);
    await createCrate(100);

    let store = new VersionStore('foo');
    expect(store.versions).toEqual([]);
    expect(store.isComplete).toBe(false);

    await store.loadMore();
    expect(store.versions.map(v => v.num)).toEqual(expectedNums(99, 75));
    expect(store.isComplete).toBe(false);

    await store.loadMore();
    expect(store.versions.map(v => v.num)).toEqual(expectedNums(99, 25));
    expect(store.isComplete).toBe(false);

    await store.loadMore();
    expect(store.versions.map(v => v.num)).toEqual(expectedNums(99, 0));
    expect(store.isComplete).toBe(true);
  });

  test('is complete after the first page for crates with few versions', async ({ worker }) => {
    worker.use(...handlers);
    await createCrate(3);

    let store = new VersionStore('foo');
    await store.loadMore();
    expect(store.versions.map(v => v.num)).toEqual(['1.0.2', '1.0.1', '1.0.0']);
    expect(store.isComplete).toBe(true);
  });

  test('sends a single request for concurrent calls', async ({ worker }) => {
    worker.use(...handlers);
    await createCrate(3);

    let requests: string[] = [];
    worker.events.on('request:start', ({ request }) => requests.push(request.url));

    let store = new VersionStore('foo');
    let first = store.loadMore();
    expect(store.isLoading).toBe(true);
    await Promise.all([first, store.loadMore()]);
    expect(store.isLoading).toBe(false);
    expect(requests).toHaveLength(1);

    await store.loadMore();
    expect(requests).toHaveLength(1);
    expect(store.versions).toHaveLength(3);

    worker.events.removeAllListeners();
  });

  test('keeps the loaded versions and allows retrying after a failed request', async ({ worker }) => {
    worker.use(...handlers);
    await createCrate(60);

    let store = new VersionStore('foo');
    await store.loadMore();

    worker.use(http.get('/api/v1/crates/:name/versions', () => HttpResponse.json({}, { status: 500 }), { once: true }));
    await store.loadMore();
    expect(store.error).toBe(true);
    expect(store.isLoading).toBe(false);
    expect(store.isComplete).toBe(false);
    expect(store.versions).toHaveLength(25);

    await store.loadMore();
    expect(store.error).toBe(false);
    expect(store.isComplete).toBe(true);
    expect(store.versions).toHaveLength(60);
  });

  test('loads all remaining pages with 100 versions each', async ({ worker }) => {
    worker.use(...handlers);
    await createCrate(260);

    let perPage: (string | null)[] = [];
    worker.events.on('request:start', ({ request }) => perPage.push(new URL(request.url).searchParams.get('per_page')));

    let store = new VersionStore('foo');
    await store.loadMore();
    await store.loadAll();
    expect(perPage).toEqual(['25', '100', '100', '100']);
    expect(store.versions.map(v => v.num)).toEqual(expectedNums(259, 0));
    expect(store.isComplete).toBe(true);

    worker.events.removeAllListeners();
  });

  test('loads pages with 100 versions each until a release track is complete', async ({ worker }) => {
    worker.use(...handlers);
    let crate = await db.crate.create({ name: 'foo' });
    for (let i = 0; i < 50; i++) {
      await db.version.create({ crate, num: `0.1.${i}` });
    }
    for (let i = 0; i < 150; i++) {
      await db.version.create({ crate, num: `0.2.${i}` });
    }
    for (let i = 0; i < 30; i++) {
      await db.version.create({ crate, num: `1.0.${i}` });
    }

    let perPage: (string | null)[] = [];
    worker.events.on('request:start', ({ request }) => perPage.push(new URL(request.url).searchParams.get('per_page')));

    let store = new VersionStore('foo');
    await store.loadMore();
    await store.loadThrough('0.2');
    expect(perPage).toEqual(['25', '100', '100']);
    expect(store.versions).toHaveLength(225);
    expect(store.versions.at(-1)!.num).toBe('0.1.5');
    expect(store.isComplete).toBe(false);

    await store.loadThrough('1');
    expect(perPage).toHaveLength(3);

    await store.loadThrough('0.1');
    expect(perPage).toEqual(['25', '100', '100', '100']);
    expect(store.isComplete).toBe(true);

    worker.events.removeAllListeners();
  });

  test('knows whether all versions of a release track are loaded', async ({ worker }) => {
    worker.use(...handlers);
    let crate = await db.crate.create({ name: 'foo' });
    await db.version.create({ crate, num: '0.1.0' });
    for (let i = 0; i < 30; i++) {
      await db.version.create({ crate, num: `1.0.${i}` });
    }
    await db.version.create({ crate, num: '2.0.0' });
    await db.version.create({ crate, num: '2.0.0-beta.1' });

    let store = new VersionStore('foo');
    expect(store.isReleaseTrackLoaded('2')).toBe(false);

    await store.loadMore();
    expect(store.isReleaseTrackLoaded('2')).toBe(true);
    expect(store.isReleaseTrackLoaded('1')).toBe(false);
    expect(store.isReleaseTrackLoaded('0.1')).toBe(false);

    await store.loadMore();
    expect(store.isReleaseTrackLoaded('1')).toBe(true);
    expect(store.isReleaseTrackLoaded('0.1')).toBe(true);
  });

  test('knows that a release track is not loaded while the last version is one of its pre-releases', async ({
    worker,
  }) => {
    worker.use(...handlers);
    let crate = await db.crate.create({ name: 'foo' });
    await db.version.create({ crate, num: '1.0.0-alpha.1' });
    await db.version.create({ crate, num: '1.0.0-rc.1' });
    for (let i = 0; i < 24; i++) {
      await db.version.create({ crate, num: `2.0.${i}` });
    }

    let store = new VersionStore('foo');
    await store.loadMore();
    expect(store.versions.at(-1)!.num).toBe('1.0.0-rc.1');
    expect(store.isReleaseTrackLoaded('2')).toBe(true);
    expect(store.isReleaseTrackLoaded('1')).toBe(false);

    await store.loadThrough('1');
    expect(store.versions.at(-1)!.num).toBe('1.0.0-alpha.1');
    expect(store.isReleaseTrackLoaded('1')).toBe(true);
  });

  test('stops loading a release track after a failed request', async ({ worker }) => {
    worker.use(...handlers);
    await createCrate(260);

    let store = new VersionStore('foo');
    await store.loadMore();

    worker.use(http.get('/api/v1/crates/:name/versions', () => HttpResponse.json({}, { status: 500 }), { once: true }));
    await store.loadThrough('1');
    expect(store.error).toBe(true);
    expect(store.versions).toHaveLength(25);

    await store.loadThrough('1');
    expect(store.error).toBe(false);
    expect(store.versions).toHaveLength(260);
  });

  test('loads release tracks with numbers that are too large for JS', async ({ worker }) => {
    let pages = [
      { versions: [{ num: '18446744073709551615.0.0' }], meta: { total: 3, next_page: '?seek=1' } },
      { versions: [{ num: '1.0.0' }], meta: { total: 3, next_page: '?seek=2' } },
      { versions: [{ num: '0.1.0' }], meta: { total: 3, next_page: '?seek=3' } },
    ];
    worker.use(
      http.get('/api/v1/crates/:name/versions', ({ request }) => {
        let seek = new URL(request.url).searchParams.get('seek') ?? '0';
        return HttpResponse.json(pages[Number(seek)]);
      }),
    );

    let store = new VersionStore('foo');
    await store.loadThrough('18446744073709551615');
    expect(store.versions.map(v => v.num)).toEqual(['18446744073709551615.0.0', '1.0.0']);

    await store.loadThrough('1');
    expect(store.versions.map(v => v.num)).toEqual(['18446744073709551615.0.0', '1.0.0', '0.1.0']);
  });

  test('keeps the release tracks and the total of the first page', async ({ worker }) => {
    worker.use(...handlers);
    let crate = await db.crate.create({ name: 'foo' });
    await db.version.create({ crate, num: '0.9.0' });
    await db.version.create({ crate, num: '0.10.0' });
    await db.version.create({ crate, num: '2.0.0' });
    await db.version.create({ crate, num: '10.0.0' });
    for (let i = 0; i < 30; i++) {
      await db.version.create({ crate, num: `1.0.${i}` });
    }

    let includes: (string | null)[] = [];
    worker.events.on('request:start', ({ request }) => includes.push(new URL(request.url).searchParams.get('include')));

    let store = new VersionStore('foo');
    expect(store.releaseTracks).toEqual([]);
    expect(store.total).toBe(null);

    await store.loadMore();
    expect(store.releaseTracks.map(track => track.name)).toEqual(['10', '2', '1', '0.10', '0.9']);
    expect(store.releaseTracks[2]).toMatchObject({ name: '1', highest: '1.0.29', count: 30 });
    expect(store.total).toBe(34);

    await store.loadMore();
    expect(includes).toEqual(['release_tracks', null]);
    expect(store.releaseTracks).toHaveLength(5);
    expect(store.isComplete).toBe(true);

    worker.events.removeAllListeners();
  });

  test('keeps the total when the last page is empty', async ({ worker }) => {
    worker.use(...handlers);
    await createCrate(25);

    let store = new VersionStore('foo');
    await store.loadMore();
    expect(store.total).toBe(25);
    expect(store.isComplete).toBe(false);

    // The API only counts the versions for pages that contain any.
    let emptyPage = { versions: [], meta: { total: 0, next_page: null } };
    worker.use(http.get('/api/v1/crates/:name/versions', () => HttpResponse.json(emptyPage), { once: true }));
    await store.loadMore();
    expect(store.total).toBe(25);
    expect(store.isComplete).toBe(true);
  });

  test('keeps release tracks with numbers that are too large for JS', async ({ worker }) => {
    let track = {
      yanked: false,
      count: 1,
      first_published: '2026-01-01T00:00:00Z',
      last_published: '2026-01-01T00:00:00Z',
    };
    let releaseTracks = {
      '1': { ...track, highest: '1.0.0' },
      '18446744073709551615': { ...track, highest: '18446744073709551615.0.0' },
      '0.1': { ...track, highest: '0.1.0' },
    };
    let firstPage = { versions: [], meta: { total: 3, next_page: null, release_tracks: releaseTracks } };
    worker.use(http.get('/api/v1/crates/:name/versions', () => HttpResponse.json(firstPage)));

    let store = new VersionStore('foo');
    await store.loadMore();
    expect(store.error).toBe(false);
    expect(store.releaseTracks.map(track => track.name)).toEqual(['18446744073709551615', '1', '0.1']);
  });

  test('stops loading all pages after a failed request', async ({ worker }) => {
    worker.use(...handlers);
    await createCrate(260);

    let store = new VersionStore('foo');
    await store.loadMore();

    worker.use(http.get('/api/v1/crates/:name/versions', () => HttpResponse.json({}, { status: 500 }), { once: true }));
    await store.loadAll();
    expect(store.error).toBe(true);
    expect(store.versions).toHaveLength(25);

    await store.loadAll();
    expect(store.error).toBe(false);
    expect(store.versions).toHaveLength(260);
  });
});

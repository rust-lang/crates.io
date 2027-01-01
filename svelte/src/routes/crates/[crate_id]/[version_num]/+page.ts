import type { PageLoadEvent } from './$types';

import { createClient } from '@crates-io/api-client';

import { loadNativeReplacements } from '#lib/data/native-replacements.ts';
import { loadApi } from '#lib/utils/api.ts';
import { cdnBase, loadCdnBase } from '#lib/utils/cdn.ts';
import { loadDocsRsStatus } from '#lib/utils/docs-rs.ts';
import { loadReadme } from '#lib/utils/readme.ts';
import { loadUnmaintained } from '#lib/utils/rustsec.ts';

export async function load({ fetch, params }: PageLoadEvent) {
  let crateName = params.crate_id;
  let versionNum = params.version_num;

  let readmePromise = loadReadme(fetch, crateName, versionNum);
  let downloadsPromise = loadDownloads(fetch, crateName, versionNum);
  let docsRsStatusPromise = loadDocsRsStatus(fetch, crateName, versionNum);
  let [nativeReplacements, unmaintained, cdnBaseUrl] = await Promise.all([
    loadNativeReplacements(fetch),
    loadUnmaintained(fetch, crateName),
    // The download links fall back to the production CDN instead of failing the whole page
    loadCdnBase(fetch).catch(() => cdnBase({})),
  ]);

  return {
    readmePromise,
    downloadsPromise,
    docsRsStatusPromise,
    cdnBase: cdnBaseUrl,
    nativeReplacements,
    unmaintained,
  };
}

/**
 * Loads download data for a specific crate version.
 *
 * This loads the per-day downloads for the last 90 days for that version only.
 */
async function loadDownloads(fetch: typeof globalThis.fetch, name: string, version: string) {
  let client = createClient({ fetch });

  let { version_downloads } = await loadApi(
    client.GET('/api/v1/crates/{name}/{version}/downloads', { params: { path: { name, version } } }),
    { message: 'Failed to load download data' },
  );

  return {
    versionDownloads: version_downloads,
    extraDownloads: [],
  };
}

import type { PageLoadEvent } from './$types';

import { createClient } from '@crates-io/api-client';

import { loadNativeReplacements } from '#lib/data/native-replacements.ts';
import { loadApi } from '#lib/utils/api.ts';
import { cdnBase, loadCdnBase } from '#lib/utils/cdn.ts';
import { loadDocsRsStatus } from '#lib/utils/docs-rs.ts';
import { loadReadme } from '#lib/utils/readme.ts';
import { loadUnmaintained } from '#lib/utils/rustsec.ts';

export async function load({ fetch, params, parent }: PageLoadEvent) {
  let client = createClient({ fetch });

  let crateName = params.crate_id;
  let downloadsPromise = loadDownloads(client, crateName);

  let [{ crate, defaultVersion }, nativeReplacements, unmaintained, cdnBaseUrl] = await Promise.all([
    parent(),
    loadNativeReplacements(fetch),
    loadUnmaintained(fetch, crateName),
    // The download links fall back to the production CDN instead of failing the whole page
    loadCdnBase(fetch).catch(() => cdnBase({})),
  ]);
  let readmePromise = loadReadme(fetch, crate.name, defaultVersion.num);
  let docsRsStatusPromise = loadDocsRsStatus(fetch, crate.name, defaultVersion.num);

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
 * Loads download data for a crate (all versions).
 *
 * This loads the per-day downloads for the last 90 days for the latest 5
 * versions plus the sum of the rest ("Other").
 */
async function loadDownloads(client: ReturnType<typeof createClient>, name: string) {
  let { version_downloads, versions, meta } = await loadApi(
    client.GET('/api/v1/crates/{name}/downloads', {
      params: { path: { name }, query: { include: 'versions' } },
    }),
    { message: 'Failed to load download data' },
  );

  return {
    versionDownloads: version_downloads,
    extraDownloads: meta.extra_downloads,
    versions: versions ?? [],
  };
}

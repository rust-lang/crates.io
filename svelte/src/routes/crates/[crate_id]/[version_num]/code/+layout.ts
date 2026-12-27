import { loadCdnBase } from '#lib/utils/cdn.ts';
import { loadManifest } from '#lib/utils/zip-archive.ts';

export async function load({ fetch, params, parent }) {
  let base = await loadCdnBase(fetch);
  let manifest = await loadManifest(fetch, base, params.crate_id, params.version_num);

  // The CDN only knows the exact crate name, but the API accepts other spellings for `crate_id` too.
  // Only a missing manifest waits for the crate data, so that the usual requests run in parallel.
  if (!manifest) {
    let { crate } = await parent();
    if (crate.name !== params.crate_id) {
      manifest = await loadManifest(fetch, base, crate.name, params.version_num);
    }
  }

  return { cdnBase: base, manifest };
}

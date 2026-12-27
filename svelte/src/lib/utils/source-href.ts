import type { ResolvedPathname } from '$app/types';

import { resolve } from '$app/paths';

/**
 * Builds the link to a file or directory in the code browser. An empty `path`
 * links to the root of the code browser.
 *
 * `path` is the unencoded path inside the crate file. Extra slashes are dropped,
 * because `resolve()` throws for parameters that start or end with one.
 */
export function codeHref(crate_id: string, version_num: string, path: string): ResolvedPathname {
  // `resolve()` inserts parameters without encoding them.
  let encodedPath = path.split('/').filter(Boolean).map(encodeURIComponent).join('/');
  return resolve('/crates/[crate_id]/[version_num]/code/[...path]', { crate_id, version_num, path: encodedPath });
}

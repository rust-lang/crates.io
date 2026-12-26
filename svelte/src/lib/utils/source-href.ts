import type { ResolvedPathname } from '$app/types';

import { resolve } from '$app/paths';

/**
 * Builds the link to a file or directory in the code browser. An empty `path`
 * links to the root of the code browser.
 *
 * @throws Error If `path` starts or ends with a slash.
 */
export function codeHref(crate_id: string, version_num: string, path: string): ResolvedPathname {
  return resolve('/crates/[crate_id]/[version_num]/code/[...path]', { crate_id, version_num, path });
}

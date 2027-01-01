import type { PageLoadEvent } from './$types';

import { redirect } from '@sveltejs/kit';

import { codeHref } from '#lib/utils/source-href.ts';
import { redirectTarget } from './redirect-target';

export async function load({ params, parent }: PageLoadEvent) {
  let { crate, version, manifest } = await parent();

  // The selected file always lives in the URL (so the browser back button can
  // navigate between files). `/code` with no path redirects to the default
  // file, and a directory path redirects to the first file inside it.
  if (manifest) {
    let target = redirectTarget(manifest.files, params.path);
    if (target) {
      redirect(307, codeHref(crate.id, version.num, target.path));
    }
  }

  return { selectedPath: params.path || null };
}

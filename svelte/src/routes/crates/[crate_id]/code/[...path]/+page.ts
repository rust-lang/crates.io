import { redirect } from '@sveltejs/kit';

import { codeHref } from '#lib/utils/source-href.ts';

export async function load({ parent, params }) {
  let { defaultVersion } = await parent();
  redirect(307, codeHref(params.crate_id, defaultVersion.num, params.path));
}

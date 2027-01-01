import type { PageLoadEvent } from './$types';

import { redirect } from '@sveltejs/kit';

export async function load({ parent }: PageLoadEvent) {
  let { crate } = await parent();

  if (crate.documentation) {
    redirect(302, crate.documentation, { external: true });
  }
}

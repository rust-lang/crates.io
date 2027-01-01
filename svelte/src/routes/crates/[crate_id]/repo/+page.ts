import type { PageLoadEvent } from './$types';

import { redirect } from '@sveltejs/kit';

export async function load({ parent }: PageLoadEvent) {
  let { crate } = await parent();

  if (crate.repository) {
    redirect(302, crate.repository, { external: true });
  }
}

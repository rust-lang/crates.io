import type { PageLoadEvent } from './$types';

import { error } from '@sveltejs/kit';

import { enrichAdvisories, fetchAdvisories } from '#lib/utils/rustsec.ts';

export async function load({ fetch, params }: PageLoadEvent) {
  let crateName = params.crate_id;

  try {
    let advisories = await fetchAdvisories(fetch, crateName);
    return { advisories: enrichAdvisories(advisories) };
  } catch {
    error(500, `${crateName}: Failed to load advisories`, { tryAgain: true });
  }
}

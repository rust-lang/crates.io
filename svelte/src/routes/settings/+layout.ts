import type { LayoutLoadEvent } from './$types';

import { error } from '@sveltejs/kit';

export async function load({ parent }: LayoutLoadEvent) {
  let { userPromise } = await parent();
  let user = await userPromise;

  if (!user) {
    error(401, 'This page requires authentication', { loginNeeded: true });
  }
}

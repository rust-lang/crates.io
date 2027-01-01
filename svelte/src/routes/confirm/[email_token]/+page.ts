import type { PageLoadEvent } from './$types';

export function load({ params }: PageLoadEvent) {
  return { email_token: params.email_token };
}

import { db } from '../index.js';

/** Finds a crate by name, ignoring case and treating `-` and `_` as equivalent, like the real API. */
export function findCrateByName(name: string) {
  let canonicalName = toCanonicalName(name);
  return db.crate.findFirst(q => q.where(crate => toCanonicalName(crate.name) === canonicalName));
}

function toCanonicalName(name: string) {
  return name.toLowerCase().replaceAll('-', '_');
}

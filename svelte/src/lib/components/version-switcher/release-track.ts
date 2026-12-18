// Numeric collation also handles `u64` numbers that are too large for JS.
const COLLATOR = new Intl.Collator('en', { numeric: true });

/** Compares the names of two release tracks (`1`, `0.4`), lowest first. */
export function compareReleaseTracks(a: string, b: string): number {
  return COLLATOR.compare(a, b);
}

/** Returns the name of the release track that a version belongs to, like `1` for `1.2.3` and `0.4` for `0.4.5`. */
export function releaseTrackName(num: string): string {
  let [major, minor] = num.split('.', 2);
  return major === '0' ? `0.${minor}` : major!;
}

// Numeric collation also handles `u64` numbers that are too large for JS.
const COLLATOR = new Intl.Collator('en', { numeric: true });

/** Compares the names of two release tracks (`1`, `0.4`), lowest first. */
export function compareReleaseTracks(a: string, b: string): number {
  return COLLATOR.compare(a, b);
}

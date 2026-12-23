// Without a UTC offset, `Date` reads these as local time.
const START = '2026-12-01T00:00:00';
const END = '2027-01-11T00:00:00';

/**
 * Returns whether the Christmas theme is in season, in the visitor's local time.
 *
 * The end is exclusive. The start keeps the theme out of tests that mock an earlier date.
 */
export function isChristmasSeason(now = new Date()): boolean {
  return now >= new Date(START) && now < new Date(END);
}

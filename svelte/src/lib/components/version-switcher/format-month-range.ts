const MONTH_FORMAT = new Intl.DateTimeFormat(undefined, { month: 'short', year: 'numeric' });

/**
 * Formats the months of two timestamps as a locale-adapted range in the local time zone, such as
 * "May 2026", "Feb – May 2026" or "Dec 2020 – Oct 2026".
 */
export function formatMonthRange(first: string, last: string): string {
  return MONTH_FORMAT.formatRange(new Date(first), new Date(last));
}

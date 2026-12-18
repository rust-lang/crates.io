import { describe, expect, it } from 'vitest';

import { formatMonthRange } from './format-month-range';

describe('formatMonthRange()', () => {
  it('formats a single month', () => {
    expect(formatMonthRange('2026-05-04T10:00:00Z', '2026-05-28T10:00:00Z')).toBe('May 2026');
  });

  it('formats a range within a year', () => {
    expect(formatMonthRange('2026-02-04T10:00:00Z', '2026-05-28T10:00:00Z')).toBe('Feb – May 2026');
  });

  it('formats a range across years', () => {
    expect(formatMonthRange('2020-12-25T10:00:00Z', '2026-10-04T10:00:00Z')).toBe('Dec 2020 – Oct 2026');
  });
});

import { afterEach, describe, expect, test, vi } from 'vitest';

import { isChristmasSeason } from './season.ts';

describe('isChristmasSeason()', () => {
  afterEach(() => {
    vi.unstubAllEnvs();
  });

  describe.each(['Pacific/Auckland', 'UTC', 'America/Los_Angeles'])('in %s', timeZone => {
    test.each([
      ['2026-11-30T23:59:59.999', false],
      ['2026-12-01T00:00:00', true],
      ['2027-01-10T23:59:59.999', true],
      ['2027-01-11T00:00:00', false],
    ])('%s local time -> %s', (localTime, expected) => {
      vi.stubEnv('TZ', timeZone);
      expect(isChristmasSeason(new Date(localTime))).toBe(expected);
    });
  });
});

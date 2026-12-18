import { describe, expect, it } from 'vitest';

import { compareReleaseTracks, releaseTrackName } from './release-track';

describe('compareReleaseTracks()', () => {
  it('sorts release tracks from lowest to highest', () => {
    let names = ['48', '18446744073709551615', '0.152', '1', '0.9', '18446744073709551614', '0.10', '0.0', '10'];
    expect(names.toSorted(compareReleaseTracks)).toEqual([
      '0.0',
      '0.9',
      '0.10',
      '0.152',
      '1',
      '10',
      '48',
      '18446744073709551614',
      '18446744073709551615',
    ]);
  });
});

describe('releaseTrackName()', () => {
  it.each([
    ['1.2.3', '1'],
    ['1.0.0-beta.1', '1'],
    ['10.0.0+build.1', '10'],
    ['0.4.5', '0.4'],
    ['0.10.0-rc.1', '0.10'],
    ['0.0.1', '0.0'],
    ['18446744073709551615.0.0', '18446744073709551615'],
    ['0.18446744073709551615.0', '0.18446744073709551615'],
  ])('returns the release track of `%s`', (num, expected) => {
    expect(releaseTrackName(num)).toBe(expected);
  });
});

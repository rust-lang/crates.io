import { describe, expect, it } from 'vitest';

import { compareReleaseTracks } from './release-track';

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

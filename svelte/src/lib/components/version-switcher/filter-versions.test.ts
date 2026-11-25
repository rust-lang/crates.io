import { describe, expect, it } from 'vitest';

import { filterVersions } from './filter-versions';

const NUMS = ['2.0.0-rc.1', '1.30.0', '1.3.1', '1.3.0', '1.3.0-beta.2', '1.2.0', '0.2.5', '0.2.0'];
const VERSIONS = NUMS.map(num => ({ num }));

function filter(query: string) {
  return filterVersions(VERSIONS, query).map(version => version.num);
}

describe('filterVersions()', () => {
  it('returns all versions for an empty query', () => {
    expect(filter('')).toEqual(NUMS);
    expect(filter('  ')).toEqual(NUMS);
  });

  it('matches partial versions as component prefixes', () => {
    expect(filter('1.3')).toEqual(['1.3.1', '1.3.0', '1.3.0-beta.2']);
    expect(filter('1')).toEqual(['1.30.0', '1.3.1', '1.3.0', '1.3.0-beta.2', '1.2.0']);
    expect(filter('1.3.0')).toEqual(['1.3.0', '1.3.0-beta.2']);
  });

  it('matches partial versions with a trailing wildcard like the partial version', () => {
    expect(filter('1.x')).toEqual(filter('1'));
    expect(filter('1.3.*')).toEqual(['1.3.1', '1.3.0', '1.3.0-beta.2']);
    expect(filter('0.2.X')).toEqual(['0.2.5', '0.2.0']);
    expect(filter('x')).toEqual([]);
  });

  it('ignores a leading `v` before a version and surrounding whitespace', () => {
    expect(filter(' v1.3 ')).toEqual(['1.3.1', '1.3.0', '1.3.0-beta.2']);
    expect(filter('v1.3.0-beta')).toEqual(['1.3.0-beta.2']);
    expect(filter('v^1')).toEqual([]);
  });

  it('matches semver requirements', () => {
    expect(filter('^0.2')).toEqual(['0.2.5', '0.2.0']);
    expect(filter('>=1.3, <2')).toEqual(['1.30.0', '1.3.1', '1.3.0']);
  });

  it('includes pre-releases if the requirement contains a pre-release', () => {
    expect(filter('>=1.3.0-beta.1, <1.4')).toEqual(['1.3.1', '1.3.0', '1.3.0-beta.2']);
  });

  it('matches anything else as a substring', () => {
    expect(filter('rc')).toEqual(['2.0.0-rc.1']);
    expect(filter('beta')).toEqual(['1.3.0-beta.2']);
  });
});

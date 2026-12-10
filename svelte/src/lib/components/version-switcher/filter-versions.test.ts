import { describe, expect, it } from 'vitest';

import { filterVersions } from './filter-versions';

const NUMS = [
  '11.3.0',
  '2.0.0-rc.1',
  '1.30.0',
  '1.3.1',
  '1.3.0',
  '1.3.0-beta.2',
  '1.2.0+wasi-0.2',
  '1.2.0',
  '1.0.0-RC1',
  '0.2.0',
];
const VERSIONS = NUMS.map(num => ({ num }));

function filter(query: string, isComplete = true) {
  return filterVersions(VERSIONS, query, isComplete).map(version => version.num);
}

describe('filterVersions()', () => {
  it('returns all versions for an empty query', () => {
    expect(filter('')).toEqual(NUMS);
    expect(filter('  ')).toEqual(NUMS);
  });

  it('matches versions that start with the query followed by a separator', () => {
    expect(filter('1.3')).toEqual(['1.3.1', '1.3.0', '1.3.0-beta.2']);
    expect(filter(' 1.3 ')).toEqual(['1.3.1', '1.3.0', '1.3.0-beta.2']);
    expect(filter('1.3.0')).toEqual(['1.3.0', '1.3.0-beta.2']);
    expect(filter('1.2.0')).toEqual(['1.2.0+wasi-0.2', '1.2.0']);
    expect(filter('1')).toEqual(['1.30.0', '1.3.1', '1.3.0', '1.3.0-beta.2', '1.2.0+wasi-0.2', '1.2.0', '1.0.0-RC1']);
  });

  it('falls back to versions that start with the query', () => {
    expect(filter('1.3.')).toEqual(['1.3.1', '1.3.0', '1.3.0-beta.2']);
    expect(filter('1.3.0-b')).toEqual(['1.3.0-beta.2']);
    expect(filter('1.30.')).toEqual(['1.30.0']);
  });

  it('falls back to versions that contain the query', () => {
    expect(filter('rc')).toEqual(['2.0.0-rc.1', '1.0.0-RC1']);
    expect(filter('wasi')).toEqual(['1.2.0+wasi-0.2']);
    expect(filter('^1.3')).toEqual([]);
  });

  it('ignores case', () => {
    expect(filter('RC')).toEqual(['2.0.0-rc.1', '1.0.0-RC1']);
    expect(filter('1.3.0-BETA')).toEqual(['1.3.0-beta.2']);
  });

  it('only matches the query followed by a separator while versions are still loading', () => {
    expect(filter('1.3', false)).toEqual(['1.3.1', '1.3.0', '1.3.0-beta.2']);
    expect(filter('1.3.', false)).toEqual([]);
    expect(filter('rc', false)).toEqual([]);
  });
});

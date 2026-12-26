import { describe, expect, it } from 'vitest';

import { codeHref } from './source-href';

describe('codeHref()', () => {
  it('links to a file', () => {
    expect(codeHref('foo', '1.2.3', 'src/lib.rs')).toBe('/crates/foo/1.2.3/code/src/lib.rs');
  });

  it('links to the root of the code browser', () => {
    expect(codeHref('foo', '1.2.3', '')).toBe('/crates/foo/1.2.3/code');
  });

  it.each([
    ['src/a#b.rs', 'src/a%23b.rs'],
    ['src/a?b.rs', 'src/a%3Fb.rs'],
    [String.raw`src/a\b.rs`, 'src/a%5Cb.rs'],
    ['src/100%.rs', 'src/100%25.rs'],
    ['src/日本.rs', 'src/%E6%97%A5%E6%9C%AC.rs'],
  ])('encodes `%s`', (path, encodedPath) => {
    expect(codeHref('foo', '1.2.3', path)).toBe(`/crates/foo/1.2.3/code/${encodedPath}`);
  });

  it.each(['src/', '/src'])('drops the extra slash from `%s`', path => {
    expect(codeHref('foo', '1.2.3', path)).toBe('/crates/foo/1.2.3/code/src');
  });
});

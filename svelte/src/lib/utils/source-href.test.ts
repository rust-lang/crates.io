import { describe, expect, it } from 'vitest';

import { codeHref } from './source-href';

describe('codeHref()', () => {
  it('links to a file', () => {
    expect(codeHref('foo', '1.2.3', 'src/lib.rs')).toBe('/crates/foo/1.2.3/code/src/lib.rs');
  });

  it('links to the root of the code browser', () => {
    expect(codeHref('foo', '1.2.3', '')).toBe('/crates/foo/1.2.3/code');
  });

  it.each(['src/a#b.rs', 'src/a?b.rs', String.raw`src/a\b.rs`, 'src/100%.rs', 'src/日本.rs'])(
    'inserts `%s` without encoding it',
    path => {
      expect(codeHref('foo', '1.2.3', path)).toBe(`/crates/foo/1.2.3/code/${path}`);
    },
  );

  it.each(['src/', '/src'])('throws for `%s`', path => {
    expect(() => codeHref('foo', '1.2.3', path)).toThrow();
  });
});

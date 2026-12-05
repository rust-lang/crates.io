import satisfies from 'semver/functions/satisfies';
import validRange from 'semver/ranges/valid';

const PARTIAL_VERSION = /^\d+(\.\d+){0,2}$/;
const REQUIREMENT_OPERATORS = /[\^~<>=*,|]/;

/**
 * Filters versions by a search query, which is matched as:
 *
 * - a partial version (`1.3`, `1.x`) as a component prefix, so `1.3` matches `1.3.1` but not `1.30.0`
 * - a semver requirement (`^0.2`, `>=1.3, <2`), including pre-releases if the requirement contains one
 * - anything else (`rc`, `beta`) as a substring
 */
export function filterVersions<T extends { num: string }>(versions: T[], query: string): T[] {
  // Strips the `v` of `v1.3`, but keeps it in `v^1`, which isn't a valid requirement.
  let q = query.trim().replace(/^v(?=\d)/, '');
  if (!q) return versions;

  // A trailing wildcard like in `1.x` or `1.3.*` matches the same versions as the partial version before it.
  let prefix = q.replace(/\.[*xX]$/, '');
  if (PARTIAL_VERSION.test(prefix)) {
    return versions.filter(({ num }) => num === prefix || num.startsWith(`${prefix}.`) || num.startsWith(`${prefix}-`));
  }

  // Cargo separates the comparators of a requirement with commas, the `semver` package with spaces.
  let range = q.replaceAll(',', ' ');
  if (REQUIREMENT_OPERATORS.test(q) && validRange(range)) {
    let includePrerelease = q.includes('-');
    return versions.filter(({ num }) => satisfies(num, range, { includePrerelease }));
  }

  return versions.filter(({ num }) => num.includes(q));
}

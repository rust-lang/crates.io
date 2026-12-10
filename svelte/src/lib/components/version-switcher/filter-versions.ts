/**
 * Filters versions by a search query, ignoring case, with the first of these rules that matches any version:
 *
 * 1. the query followed by `.`, `-` or `+`, so `1.3` matches `1.3.1` but not `1.30.0`
 * 2. the query as a prefix, so `1.3.0-b` matches `1.3.0-beta.2`
 * 3. the query as a substring, so `rc` matches `2.0.0-rc.1`
 *
 * Until all versions are loaded, only the first rule applies. Otherwise, the looser rules could show unrelated
 * versions, which disappear once a matching version is loaded.
 */
export function filterVersions<T extends { num: string }>(versions: T[], query: string, isComplete: boolean): T[] {
  let q = query.trim().toLowerCase();
  if (!q) return versions;

  let rules = [
    (num: string) => num === q || ['.', '-', '+'].some(separator => num.startsWith(q + separator)),
    (num: string) => num.startsWith(q),
    (num: string) => num.includes(q),
  ];
  if (!isComplete) rules = rules.slice(0, 1);

  for (let rule of rules) {
    let matches = versions.filter(({ num }) => rule(num.toLowerCase()));
    if (matches.length !== 0) return matches;
  }
  return [];
}

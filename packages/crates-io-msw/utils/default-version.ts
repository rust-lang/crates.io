import { compareBuild, isPrerelease } from 'verkit';

/**
 * Returns the highest stable non-yanked version, then the highest non-yanked
 * version, then the highest version.
 */
export function calculateDefaultVersion<T extends { num: string; yanked: boolean }>(versions: T[]): T | undefined {
  let sorted = versions.toSorted((a, b) => compareBuild(b.num, a.num, { loose: true }));
  return (
    sorted.find(it => !it.yanked && !isPrerelease(it.num, { loose: true })) ??
    sorted.find(it => !it.yanked) ??
    sorted[0]
  );
}

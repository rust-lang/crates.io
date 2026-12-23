/** The height of a line at `x`, in pixels. Like in SVG, smaller values are further up. */
export type Contour = (x: number) => number;

/** The part of a contour to draw, in pixels. `step` is the distance between two points. */
export interface Range {
  from: number;
  to: number;
  step: number;
}

/** Returns a random number generator with a fixed sequence, so that the art looks the same on every visit. */
export function random(seed: number): () => number {
  return () => {
    seed += 0x6d_2b_79_f5;
    let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 2 ** 32;
  };
}

function points(contour: Contour, { from, to, step }: Range): string[] {
  let points = [];
  for (let x = from; x < to + step; x += step) points.push(`${x} ${contour(x).toFixed(1)}`);
  return points;
}

/** Returns the SVG path of a line along the contour. */
export function line(contour: Contour, range: Range): string {
  return `M${points(contour, range).join('L')}`;
}

/** Returns the SVG path of the area between two contours. */
export function area(top: Contour, bottom: Contour, range: Range): string {
  return `M${[...points(top, range), ...points(bottom, range).toReversed()].join('L')}Z`;
}

import type { Contour, Range } from './drawing.ts';

import { random } from './drawing.ts';

/** Landscapes are drawn at a fixed scale around `x = 0` and cropped by the viewport. */
export const LANDSCAPE: Range = { from: -2604, to: 2604, step: 12 };

/** Returns a rolling skyline around `y`. `valley` lifts the sides, which leaves room for the page content. */
export function ridge(y: number, amplitude: number, phase: number, valley: number): Contour {
  return x => {
    let waves = Math.sin(x / 170 + phase) * 0.6 + Math.sin(x / 71 + phase * 2.3) * 0.25 + Math.sin(x / 390 - phase);
    return y - amplitude * waves - valley * Math.min(Math.abs(x) / 640, 1.4) ** 1.6;
  };
}

export interface Pine {
  x: number;
  /** The foot of the trunk. */
  y: number;
  height: number;
}

interface ForestOptions {
  seed: number;
  /** Approximate distance between the pines. */
  gap: number;
  minHeight: number;
  maxHeight: number;
  /** `[from, to]` ranges that stay free of pines. */
  clearings?: [from: number, to: number][];
}

/** Plants pines of random height along a contour. */
export function forest(ground: Contour, options: ForestOptions): Pine[] {
  let { seed, gap, minHeight, maxHeight, clearings = [] } = options;
  let next = random(seed);
  let pines = [];
  for (let x = LANDSCAPE.from; x < LANDSCAPE.to; x += gap * (0.5 + next() * 1.3)) {
    let height = minHeight + (maxHeight - minHeight) * next() ** 1.5;
    if (clearings.some(([from, to]) => x > from && x < to)) continue;
    pines.push({ x: Math.round(x), y: ground(x) + 2, height });
  }
  return pines;
}

/**
 * Returns three SVG paths that draw all pines: the needles, the shaded right halves, and the snow on the branches.
 * One path for all pines keeps the DOM small.
 */
export function pinePaths(pines: Pine[]) {
  let needles = '';
  let shade = '';
  let snow = '';

  for (let { x, y, height } of pines) {
    /** Formats numbers for a path command. */
    let n = (...values: number[]) => values.map(value => value.toFixed(1)).join(' ');

    let trunk = height * 0.08;
    needles += `M${n(x - trunk / 2, y - height * 0.2)}h${n(trunk)}v${n(height * 0.2)}h${n(-trunk)}z`;

    // From the lowest tier of branches to the tip.
    for (let tier of [2, 1, 0]) {
      let top = y - height * (1 - tier * 0.23);
      let bottom = top + height * 0.42;
      let middle = top + height * 0.26;
      let sag = bottom + height * 0.05;
      let w = height * (0.17 + tier * 0.075);

      let rightEdge = `M${n(x, top)}Q${n(x + w * 0.35, middle, x + w, bottom)}`;
      needles += `${rightEdge}Q${n(x, sag + height * 0.03, x - w, bottom)}Q${n(x - w * 0.35, middle, x, top)}z`;
      shade += `${rightEdge}Q${n(x + w * 0.5, sag, x + w * 0.1, sag)}Q${n(x + w * 0.25, middle, x, top)}z`;

      let snowTop = top - height * 0.015;
      let snowBottom = top + height * 0.277;
      let snowMiddle = (top + snowBottom) / 2;
      let s = w * 0.46;
      snow += `M${n(x, snowTop)}Q${n(x + s * 0.4, snowMiddle, x + s, snowBottom)}`;
      snow += `q${n(-s * 0.35, height * 0.05, -s * 0.7, 0)}q${n(-s * 0.35, height * 0.08, -s * 0.7, 0)}`;
      snow += `q${n(-s * 0.3, height * 0.05, -s * 0.6, 0)}Q${n(x - s * 0.4, snowMiddle, x, snowTop)}z`;
    }
  }

  return { needles, shade, snow };
}

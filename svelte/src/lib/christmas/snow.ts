import type { Contour } from './drawing.ts';

import { area, random } from './drawing.ts';

/** Returns bumps of random size as heights above 0. `spacing` is their average distance. */
function bumps(next: () => number, width: number, spacing: number, minRadius: number, maxRadius: number): Contour {
  let list: { center: number; radius: number; size: number }[] = [];
  for (let center = spacing * next(); center < width; center += spacing * (0.5 + next())) {
    let radius = minRadius + (maxRadius - minRadius) * next();
    // Squaring makes most bumps small and a few of them stand out.
    list.push({ center, radius, size: 0.15 + 0.85 * next() ** 2 });
  }

  return x => {
    let height = 0;
    for (let { center, radius, size } of list) {
      let distance = Math.abs(x - center) / radius;
      if (distance < 1) height += size * (1 - distance ** 2) ** 2;
    }
    return height;
  };
}

/** Levels off smoothly at `max`. A hard limit would leave visible corners in the dunes. */
function soften(value: number, max: number): number {
  return max * Math.tanh(value / max);
}

/**
 * Returns the SVG paths of a snow bank on a horizontal edge at `y = 0`. It is up to 12 pixels high and hangs over the
 * edge a little. The middle is lower, to leave room for centered content.
 */
export function snowBank(width: number) {
  let next = random(5);
  let dunes = bumps(next, width, 190, 150, 340);
  let distantDunes = bumps(next, width, 230, 160, 320);
  let drips = bumps(next, width, 46, 12, 34);

  let height: Contour = x => 12 * (0.35 + 0.65 * Math.abs((2 * x) / width - 1) ** 1.4);
  let top: Contour = x => -height(x) * soften(0.4 + 0.45 * dunes(x), 1.05);
  let distantTop: Contour = x => -height(x) * soften(0.55 + 0.6 * distantDunes(x), 1.3);
  let bottom: Contour = x => 1.5 + 3 * Math.min(1, drips(x));

  let range = { from: 0, to: width, step: 4 };
  return {
    distant: area(distantTop, () => 0, range),
    shade: area(top, bottom, range),
    lit: area(top, x => bottom(x) - 2, range),
  };
}

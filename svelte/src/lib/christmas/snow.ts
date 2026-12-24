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

/** Space in a snow cap above and below the edge it lies on. Must match the pseudo-elements in `SnowyEdges.svelte`. */
const CAP_ABOVE = 18;
const CAP_BELOW = 12;

interface SnowColors {
  top: string;
  shade: string;
  line: string;
}

interface SnowCapOptions {
  seed: number;
  /** The width for which the shape is made. The browser stretches it to the actual width of the element. */
  width: number;
  thickness: number;
  /** Length of the longest drips below the edge. */
  drip: number;
  /** Corner radius of the element, for snow that hugs its shoulders. */
  radius?: number;
}

/** Returns snow that lies on the top edge of an element, as a CSS `url()`. */
export function snowCap(options: SnowCapOptions, { top, shade, line }: SnowColors): string {
  let { seed, width, thickness, drip, radius = 0 } = options;
  let next = random(seed);
  let mounds = bumps(next, width, 30, 24, 62);
  let drips = bumps(next, width, 24, 8, 17);

  let distanceToEnd: Contour = x => Math.min(x, width - x);
  /** Rounds off both ends. 0 at the tips, 1 further inside. */
  let taper: Contour = x => Math.sqrt(1 - (1 - Math.min(1, distanceToEnd(x) / 22)) ** 2);
  let edge: Contour = x => {
    let inset = Math.max(0, radius - 5 - distanceToEnd(x));
    return CAP_ABOVE + radius - Math.sqrt(radius ** 2 - inset ** 2);
  };
  let crest: Contour = x => edge(x) - taper(x) * thickness * Math.min(1.3, 0.5 + 0.42 * mounds(x));
  let bottom: Contour = x => edge(x) + taper(x) * (1.5 + drip * Math.min(1, drips(x)));
  let litBottom: Contour = x => bottom(x) - taper(x) * (1.2 + thickness * 0.17);

  let range = { from: 0, to: width, step: 2 };
  let size = `viewBox="0 0 ${width} ${CAP_ABOVE + CAP_BELOW}" preserveAspectRatio="none"`;
  let outline = `<path d="${area(crest, bottom, range)}" fill="${shade}" stroke="${line}" stroke-width=".8"/>`;
  let lit = `<path d="${area(crest, litBottom, range)}" fill="${top}"/>`;
  let svg = `<svg xmlns="http://www.w3.org/2000/svg" ${size}>${outline}${lit}</svg>`;
  return `url("data:image/svg+xml,${encodeURIComponent(svg)}")`;
}

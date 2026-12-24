import { random } from './drawing.ts';

/** The pattern only repeats on wider screens. All lengths are in pixels. */
const PATTERN_WIDTH = 2400;

const CRYSTAL_ARM = '<path d="M0 0V-21M-6-17 0-11 6-17"/>';
const CRYSTAL_ARMS = [0, 60, 120, 180, 240, 300].map(angle => `<g transform="rotate(${angle})">${CRYSTAL_ARM}</g>`);
const CRYSTAL = `<g id="c" stroke-width="3.4">${CRYSTAL_ARMS.join('')}</g>`;

interface FlakePatternOptions {
  seed: number;
  /** The pattern repeats seamlessly after this height. */
  height: number;
  /** Flakes per 10,000 square pixels. */
  density: number;
  /** Range from 0 (far away) to 1 (close). Closer flakes are larger and brighter. */
  minDepth: number;
  maxDepth: number;
}

/** Returns a pattern of snowflakes as a CSS `url()`. */
export function flakePattern(options: FlakePatternOptions): string {
  let { seed, height, density, minDepth, maxDepth } = options;
  let next = random(seed);

  let flakes = '';
  let count = (PATTERN_WIDTH * height * density) / 10_000;
  for (let i = 0; i < count; i++) {
    let depth = minDepth + (maxDepth - minDepth) * next();
    let isCrystal = depth > 0.55 && next() < 0.4;
    let size = isCrystal ? 8 + depth * 6 : 2.5 + depth * 5;

    // The margin keeps flakes from being cut off at the edge of the pattern.
    let x = size + next() * (PATTERN_WIDTH - 2 * size);
    let y = size + next() * (height - 2 * size);
    let position = `${x.toFixed(0)} ${y.toFixed(0)}`;

    let opacity = (0.45 + 0.45 * depth).toFixed(2);

    if (isCrystal) {
      let transform = `translate(${position}) rotate(${(next() * 60).toFixed(0)}) scale(${(size / 48).toFixed(2)})`;
      flakes += `<use href="#c" transform="${transform}" opacity="${opacity}"/>`;
    } else {
      // A line without length and with round caps is a dot.
      flakes += `<path d="M${position}h0" stroke-width="${size.toFixed(1)}" opacity="${opacity}"/>`;
    }
  }

  let attributes = `width="${PATTERN_WIDTH}" height="${height}" stroke="#fff" stroke-linecap="round" fill="none"`;
  let svg = `<svg xmlns="http://www.w3.org/2000/svg" ${attributes}><defs>${CRYSTAL}</defs>${flakes}</svg>`;
  return `url("data:image/svg+xml,${encodeURIComponent(svg)}")`;
}

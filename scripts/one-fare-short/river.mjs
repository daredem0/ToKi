// The quay has a still, deep channel and moving light under the arches.
// Keep the motion underneath boats, scenery and the rising causeway.
import {Art, atlas} from './pixels.mjs';

export function water(which) {
  const a = new Art(16, 16);
  a.rect(0, 0, 16, 16, 'r');
  if (which >= 3) {
    // Reflected masonry tapers off unevenly below the far bank.
    const shade = which === 3 ? 'i' : 'R';
    const widths = [16, 16, 16, 15, 12, 14, 12, 11, 8, 11, 7, 5, 7, 3, 1];
    widths.forEach((w, y) => a.rect((16 - w) / 2 + [0, 1, -1, 0, -2][y % 5], y, w, 1, shade));
    a.stamp(4, 4, '..r... rrrrr. .....r');
    a.stamp(7, 11, 'rrr.. ..rrr');
  } else {
    const patches = [
      '..RRR.... .RRRRR.RR RRRRRRR.. ...RRRR.. R.RR.....',
      '....RR... .RRRRRRR. ..RRRR... RRRRR.... .....RR..', '......RR. ...RRRRRR RRRRRRR.. ..RRRR...'
    ];
    a.stamp([1, 5, 2][which], [2, 9, 6][which], patches[which]);
  }
  return a;
}

// The surface folds split and rejoin. Each glint follows its own phase,
// so the edge of a reflected lamp never travels as one continuous stripe.
const patterns = {
  lamp: {
    tones: 'DKJy',
    folds: [
      [14, 1, 4, 0], [17, 4, 6, 1], [12, 7, 4, 1], [18, 8, 3, 2], [15, 11, 7, 2], [20, 14, 3, 1],
      [12, 16, 5, 1], [16, 18, 3, 2], [8, 20, 3, 0], [18, 23, 4, 1], [23, 25, 2, 0], [13, 28, 3, 0],
      [19, 30, 1, 0]
    ]
  },
  vault: {
    tones: 'RWTM',
    folds: [
      [13, 1, 10, 0], [18, 4, 11, 0], [9, 6, 6, 0], [24, 7, 4, 1], [11, 8, 9, 1], [16, 9, 6, 0],
      [5, 11, 3, 0], [22, 12, 8, 0], [18, 14, 5, 1], [23, 16, 4, 2], [10, 17, 6, 0], [7, 19, 3, 1],
      [13, 22, 6, 1], [21, 26, 4, 0], [7, 28, 3, 0]
    ]
  },
  eddy: {
    tones: 'RwtM',
    folds: [
      [18, 6, 3, 0], [17, 7, 5, 1], [21, 8, 3, 0], [10, 10, 4, 1], [8, 11, 4, 1], [6, 12, 2, 2],
      [21, 22, 5, 0], [22, 23, 4, 1], [14, 25, 3, 0]
    ]
  }
};
export function reflection(kind, frame) {
  const {tones, folds} = patterns[kind];
  const a = new Art(32, 32);
  const tide = [0, 1, 2, 2, 1, 0, -1, -1];
  for (const [i, [x, y, r, level]] of folds.entries()) {
    const phase = (frame + i * 3) % 8;
    const strength = tide[(phase + 3) % 8];
    const radius = r + strength - 1;
    if (radius <= 0) continue;
    const u = x + tide[phase], v = y + (strength === 2 ? 1 : 0);
    const color = tones[level + (strength === 2 ? 1 : 0)];
    a.rect(u - radius, v, 2 * radius, 1, tones[0]);
    a.rect(u + 1 - radius, v + 1, radius + 1, 1, tones[0]);
    a.rect(u + 1 - radius, v, radius, 1, color);
    if (strength > 0) a.rect(u + 2, v - 1, 2, 1, tones[level]);
    if (strength === 2) a.rect(u + radius + 2, v, 1, 1, color);
  }
  return a;
}
export function buildReflections() {
  const tiles = {};
  for (const kind of Object.keys(patterns)) {
    for (let i = 0; i < 8; i++) tiles[kind + i] = reflection(kind, i);
  }
  atlas('reflections', tiles, 32);
}

import {palette} from './pixels.mjs';
import {dice, fire, moss, plank, river, stone, wood} from './harbour-paint.mjs';

const floors = [plank, stone, moss];
function level(a, x, y, amount) {
  const color = a.p[y]?.[x];
  const ramp = floors.find(r => r.includes(color));
  if (ramp) a.p[y][x] = ramp[Math.min(7, Math.max(0, ramp.indexOf(color) + amount))];
}

function shadow(a, x, y, w, h) {
  const roll = dice(x + y + h);
  for (let j = 0; j < h; j++) {
    const d = Math.floor(j * .66) + roll(3);
    for (let i = 0; i < w; i++) {
      if (j + roll(4) < h) level(a, x + d + i, y + j, j <= 3 ? -2 : -1);
    }
  }
}

function spills(a, x, y, w, h) {
  const roll = dice(x + y * h);
  for (let j = 0; j < h; j++) {
    const left = x + roll(w) - Math.floor(w / 2);
    for (let i = 0; i < 1 + roll(8); i++) {
      const px = left + i + Math.floor(j * .18);
      const at = a.p[y + j][px];
      if (!floors.some(r => r.includes(at))) continue;
      if (roll(h) < j || roll(3)) continue;
      a.p[y + j][px] = roll(4) ? plank[6] : wood[5 + roll(2)];
    }
  }
}

function tracks(a) {
  const roll = dice(316);
  // Smoother stones along the well-worn approach to the ferry.
  for (let y = 102; y < 514; y += 6) {
    const x = Math.round(381 + Math.sin(.035 * y) * 7);
    for (let i = -29; i < 29;) {
      const n = 6 + roll(9);
      for (let j = 0; j < 5; j++) {
        const xx = x + i;
        for (let u = xx; u < xx + n; u++) {
          const t = stone.indexOf(a.p[y + j][u]);
          if (t >= 3 && t <= 4) a.p[y + j][u] = stone[t + 1];
        }
      }
      i += n + roll(6);
    }
  }
}

export function weathering(a) {
  tracks(a);
  for (const [x, y, w, h] of [
    [287, 96, 59, 12], [407, 96, 56, 13], [50, 237, 129, 10],
    [251, 302, 70, 26], [428, 302, 66, 27], [575, 364, 146, 19], [49, 443, 122, 18],
    [427, 445, 118, 17], [266, 399, 45, 16],
  ]) shadow(a, x, y, w, h);
  for (const [x, y, w, h] of [
    [301, 96, 12, 21], [449, 96, 10, 25], [132, 449, 13, 30], [88, 448, 18, 19],
    [667, 366, 16, 29], [640, 364, 12, 15], [451, 448, 21, 21], [502, 448, 17, 26],
    [270, 317, 12, 20], [232, 394, 10, 17],
  ]) spills(a, x, y, w, h);
}

const luma = Object.fromEntries(Object.entries(palette).map(([id, hex]) => {
  const n = parseInt(hex, 16);
  return [id, ((n >> 16) + ((n >> 8) & 255) * 3 + (n & 255)) / 5];
}));

function reflection(a, x, y, sourceY) {
  const depth = y - sourceY;
  const sampleX = x + Math.round(2 * Math.sin(.5 * y) + 1.5 * Math.cos(.27 * y + x / 7));
  const sampleY = sourceY - Math.floor(depth * 1.2 + 2.8 * Math.sin(.09 * x + 1.8 * y));
  const c = a.p[sampleY]?.[sampleX];
  if (!c || river.includes(c) || fire.includes(c)) return;
  const wave = (Math.sin(y * .94 + .18 * x) + Math.cos(y * 2.67 - .06 * x)) * .7;
  const k = Math.round(luma[c] / 41 + wave);
  const shade = Math.min(5, Math.max(0, k));
  const base = river.indexOf(a.p[y][x]);
  const mix = Math.max(0, (depth - 2) / 46);
  a.p[y][x] = river[Math.round(shade * (1 - mix) + base * mix)];
}

export function reflections(a) {
  for (let x = 0; x < a.w; x++) {
    let edge = -100;
    for (let y = 0; y < a.h; y++) {
      const color = a.p[y][x];
      if (fire.includes(color)) continue;
      if (!river.includes(color)) {
        edge = y;
      } else if (y - edge <= 44) {
        reflection(a, x, y, edge);
      }
    }
  }
}

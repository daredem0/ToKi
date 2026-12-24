import {Art} from './pixels.mjs';
import {dice, fire, ink, moss, plank, post, river, stone, stripe, wood} from './harbour-paint.mjs';

export function isHarbourWater(art, x, y) {
  return river.includes(art.p[y]?.[x]);
}

// Underpaint the entire river before cutting out tiles or drawing a single pier.
// The long fronts and the shorter ripples cross both tile and viewport edges.
export function tide(a) {
  const roll = dice(58);
  for (let y = 0; y < a.h; y++) {
    const d = roll(5);
    for (let x = 0; x < a.w; x++) {
      const current = Math.cos(x * .043 + y * .067) + Math.sin(x * .014 - y * .051);
      const wind = Math.cos(x * .113 + y * .68) + Math.sin(x * .048 - y * .53);
      const level = Math.round(2.83 + .45 * current + .38 * wind + .05 * d);
      a.p[y][x] = river[level];
    }
  }
  for (let i = 0; i < a.w * a.h / 95; i++) {
    const x = roll(a.w), y = roll(a.h), n = 2 + roll(10);
    const mid = river.indexOf(a.p[y][x]);
    a.rect(x, y, n, 1, river[Math.max(0, mid - 1)]);
    a.rect(x + 2, y + 1, Math.ceil(n / 2), 1, river[Math.min(6, mid + 1)]);
    if (!roll(10)) a.rect(x + n, y + 1, 2, 1, river[6]);
  }
}

export function shimmer(a, x, y, height, strength = 1) {
  const roll = dice(x * 91 + y);
  for (let k = 0; k < height; k++) {
    if (!roll(3)) continue;
    const spread = 4 + Math.floor(k / 5);
    const left = x + roll(spread) - Math.floor(spread / 2);
    const width = 2 + roll(3 + spread);
    const color = roll(5) === 0 ? fire : wood;
    const c = color[Math.max(3, Math.round(5 + strength * roll(3) - 2 * k / height))];
    for (let i = 0; i < width; i++) {
      const xx = left + i - Math.floor(width / 2);
      if (isHarbourWater(a, xx, y + k) && roll(8)) a.rect(xx, y + k, 1, 1, c);
    }
  }
}

function cobbles(a, roll, colors) {
  a.rect(0, 0, a.w, a.h, colors[2]);
  for (let y = 0; y < a.h; y += 6) {
    for (let x = -roll(9); x < a.w;) {
      const w = 8 + roll(13);
      const t = 3 + roll(2), left = x + roll(3);
      a.rect(x, y, w - 1, 5, colors[t]);
      a.rect(left, y, w - 4, 1, colors[t + 1]);
      a.rect(x, y + 4, 3, 1, colors[2]);
      a.rect(x + 4, y + 4, w - 7, 2, colors[3]);
      a.rect(x + roll(w), y + roll(4), 2 + roll(3), 1, colors[t - 1]);
      if (!roll(3)) a.rect(left + 1, y, 2 + roll(4), 1, colors[6]);
      if (!roll(9)) a.rect(x + roll(5), y + 4, 2 + roll(5), 1, moss[3]);
      x += w;
    }
  }
}

function puddles(a, roll) {
  for (let i = 0; i < a.w * a.h / 1560; i++) {
    const x = roll(a.w), y = roll(a.h), w = roll(20) + 7;
    const c = roll(2) ? stone[3] : stone[4];
    a.oval(x, y, w, 3 + roll(5), c);
    a.oval(x - w, y + 2, Math.floor(w * .55), 2, c);
    a.rect(x - w - 1, y + 3, 6, 1, stone[6]);
    for (let j = 0; j < 5; j++) {
      a.rect(x + roll(w) - w / 2, y - 3 + roll(8), roll(5) + 1, 1, stone[5 + roll(2)]);
    }
  }
}

export function decking(a, roll, colors = plank) {
  for (let y = 0; y < a.h; y += 5) {
    for (let x = -roll(26); x < a.w;) {
      const w = 21 + roll(38);
      const k = 3 + roll(2);
      stripe(a, x, y, w, [colors[k + 1], colors[k], colors[k], colors[k], colors[1]]);
      a.rect(x, y, 1, 4, colors[2]);
      a.rect(x + 2, y + 1, 1, 2, colors[1]);
      a.rect(x + w - 2, y + 2, 1, 1, colors[2]);
      a.rect(x + 2, y + 2, 6 + roll(w - 12), 1, colors[k - 1]);
      a.rect(x + roll(w - 6), y, 2 + roll(5), 1, colors[k + 2]);
      x += w;
    }
  }
}

function procession(yard) {
  // A line of grave slabs appears through the moss. The gaps widen toward the water.
  const roll = dice(117);
  for (let j = 0; j < 5; j++) {
    const x = 119 + j * 2, y = 243 + j * 10;
    for (let i = 0; i < 3; i++) {
      const px = x + (i - 1) * 15 - 8 + roll(3);
      if (j === 0 && i === 2 || j >= 3 && i === 0) continue;
      yard.rect(px, y, 14, 9, moss[2]);
      yard.rect(px, y, 13, 7, stone[4]);
      yard.rect(px + 1, y + 1, 9, 1, stone[6]);
      yard.rect(px + 2, y + 5, 6 + roll(5), 2, stone[3]);
      yard.rect(px + 10, y + 4, 4, 4, moss[3]);
      yard.rect(px + 12, y + 4, 2, 1, moss[5]);
    }
  }
}

function banks(a, x, y, boards) {
  const side = boards ? plank : stone;
  stripe(a, x, y, 16, [side[6], side[4], side[3], side[1]]);
  a.rect(x, y, 1, 3, side[3]);
  a.rect(x + 1, y, 5, 1, side[7]);
}

function footing(a, x, y, boards) {
  const roll = dice(x + y * 8);
  const c = boards ? wood : stone;
  a.rect(x, y, 16, 11, ink);
  for (let i = 0; i < 13; i++) {
    a.rect(x + roll(14), y + 9 + roll(12), 4, 1, river[1]);
  }
  if (boards) {
    if (!(x % 32)) post(a, x + 6, y + 14, 14);
  } else {
    a.rect(x + 1, y, 14, 6, c[1]);
    a.rect(x + 1, y + 6, 5, 3, c[1]);
    a.rect(x + 2, y + 1, roll(8) + 3, 1, c[3]);
    a.rect(x + 10, y + 3, 4, 2, moss[1]);
  }
  stripe(a, x, y, 16, [c[3], c[2], c[1]]);
  a.rect(x + 1, y, 9 + roll(7), 1, c[4]);
  a.rect(x + 1, y + 1, 6, 1, c[2]);
  a.rect(x, y, 1, 3, c[0]);
}

const ground = c => c && c !== '.' && c !== '+';

export function land(a, shore) {
  const paved = new Art(a.w, a.h), boards = new Art(a.w, a.h), yard = new Art(a.w, a.h);
  cobbles(paved, dice(79), stone);
  puddles(paved, dice(80));
  decking(boards, dice(31));
  cobbles(yard, dice(17), moss);
  procession(yard);
  for (const [j, row] of shore.entries()) {
    for (const [i, type] of [...row].entries()) {
      if (!ground(type)) continue;
      const x = 16 * i, y = 16 * j;
      const texture = type === ';' ? yard : type === '=' ? boards : paved;
      a.stamp(x, y, texture.tile(x, y).p);
      if (!ground(shore[j - 1][i])) banks(a, x, y, type === '=');
      if (!ground(shore[j + 1][i])) {
        banks(a, x, y + 13, type === '=');
        footing(a, x, y + 16, type === '=');
      }
      for (const s of [-1, 1]) {
        if (ground(row[i + s])) continue;
        const u = s < 0 ? x : x + 15;
        a.rect(u, y, 1, 16, ink);
        a.rect(u - s, y, 1, 15, stone[s < 0 ? 6 : 3]);
        a.rect(u - 2 * s, y, 1, 16, stone[2]);
      }
    }
  }
}

// The nave was a dry arcade. The same cut stone appears in the dry walls,
// the margins of the flooded bays and, dimmer, on the submerged paving.
import {dice, moss, wood} from './harbour-paint.mjs';
import {Art, palette} from './pixels.mjs';

let pigment = 0xe740;
function ramp(values) {
  return values.split(' ').map(value => {
    const key = String.fromCharCode(pigment++);
    palette[key] = value;
    return key;
  });
}
export const stone = ramp('0e1327 191d39 222b45 313756 424865 525777 6b6d84 898596 a99e9d c5afa0');
export const tide = ramp('08172b 101e33 152840 1c354e 23415d 2e506a 446985 5c88a0 82a9b5 bcd3cd');
export const rose = ramp('241d36 413044 674457 834e5f ad666f d17d79 e69d91 f3b391 fbc59b ffe2af');
const wet = ramp('181f36 212d46 2c3851 34415a 414c64 4f5c73 5c6e7c 768891 93a1a1 b2b3ad');

// Both the painted edge and the tile collision mask use the same plan.
// The open strip under the rising road is kept clear for the scene barrier.
const plane = Array.from({length: 72}, () => Array(60).fill(0));
function area(x, y, width, height, type = 1) {
  for (const row of plane.slice(y, y + height)) row.fill(type, x, x + width);
}
area(24, 55, 13, 13);
area(26, 64, 9, 6);
area(21, 58, 19, 5);
area(23, 45, 15, 11);
area(18, 39, 25, 7);
area(29, 35, 3, 4, 2);
area(23, 31, 15, 4);
area(22, 21, 17, 10);
area(24, 13, 13, 8);
area(20, 15, 22, 4);
area(34, 14, 19, 4);
area(41, 12, 12, 7);
area(48, 11, 3, 2);
area(42, 18, 9, 8);
area(47, 24, 3, 20);
area(42, 41, 12, 7);
area(38, 42, 9, 3);
area(8, 50, 16, 3);
area(6, 48, 11, 8);
area(8, 54, 7, 4);
area(9, 28, 4, 22);
area(10, 41, 9, 3);
area(6, 26, 11, 6);
area(9, 25, 5, 3);
for (const [x, y, w, h] of [
         [11, 48, 3, 3],
         [7, 53, 2, 1],
         [14, 52, 3, 3],
         [11, 25, 2, 2],
         [6, 28, 2, 2],
         [14, 28, 2, 2],
         [27, 13, 3, 1],
         [31, 13, 3, 1],
         [26, 17, 2, 1],
         [33, 17, 2, 1],
         [43, 22, 3, 1],
         [50, 41, 4, 2],
         [24, 22, 4, 1],
         [33, 22, 4, 1],
         [23, 25, 4, 1],
         [34, 25, 4, 1],
         [23, 29, 4, 1],
         [34, 29, 4, 1],
         [25, 32, 3, 1],
         [33, 32, 3, 1],
         [24, 47, 3, 1],
         [34, 47, 3, 1],
         [24, 54, 3, 1],
         [34, 54, 3, 1],
         [24, 58, 2, 2],
         [35, 58, 2, 2],
         [24, 63, 2, 1],
         [35, 63, 2, 1],
])
  area(x, y, w, h, 3);

export function open(x, y) {
  return plane[y]?.[x] === 1 || plane[y]?.[x] === 2;
}

function reflected(x, y) {
  const phase = Math.sin(.16 * x + .21 * y) + Math.cos(.07 * x - .13 * y);
  const wave = Math.sin(y * .61 + phase) + Math.cos(.27 * y + x * .081 - phase * .55);
  const column = Math.sin(x * .084 + phase * .4) + Math.cos(x * .028 - .024 * y);
  const value = 2.45 + .62 * wave + .48 * column + .35 * Math.cos(y * .1 + phase);
  return tide[Math.max(0, Math.round(value))];
}

function slab(a, x, y, w, h, tone, rand, side) {
  const light = side ? stone : wet;
  const shade = 3 + rand(2) + tone;
  a.rect(x, y, w, h, light[shade]);
  if (rand(3)) a.rect(x + 1, y, w - 2, 1, light[shade + 1]);
  a.rect(x + w - 1, y + 1, 1, h - 1, light[shade - 1]);
  a.rect(x + 1, y + h - 1, w - 1, 1, light[shade - 1]);
  a.rect(x + w - 1, y, 1, 1, light[1]);
  a.rect(x, y + h - 1, rand(3), 1, light[1]);
  for (let i = 0; i < 4; i++)
    a.rect(x + rand(w - 4), y + rand(h - 1), rand(4), 1, light[shade + rand(3) - 1]);
}

export function wall(a, x, y, w, h, offset = 0) {
  const rand = dice(x * 43 + y);
  a.rect(x, y, w, h, stone[1]);
  for (let j = 0; j < h - 4; j += 8) {
    for (let i = 0; i < w - 5;) {
      const len = Math.min(w - i, 9 + rand(14));
      slab(a, x + i, y + j, len - 1, 7, offset, rand, true);
      i += len;
    }
  }
}

function bed() {
  const floor = new Art(960, 1152), rand = dice(8764);
  floor.rect(0, 0, 960, 1152, wet[1]);
  for (let y = 0; y < 1152; y += 8) {
    for (let x = 0; x < 960;) {
      const len = 12 + rand(14);
      const shade = Math.round(Math.sin(.028 * x - .011 * y) * .68 + Math.sin(.067 * y) * .33);
      slab(floor, x, y, len - 1, 7, shade, rand, false);
      x += len;
    }
  }
  weather(floor);
  return floor;
}

// Water collects between the cobbles. Keep the centre of each travelling
// lane relatively quiet and let the exposed side aisles break into islands.
function weather(a) {
  const rand = dice(973);
  for (let j = 0; j < 310; j++) {
    const x = rand(a.w), y = rand(a.h);
    const outer = Math.abs(x - 488) > 44;
    const w = outer ? 7 + rand(25) : 3 + rand(9);
    const d = 2 + rand(8);
    const color = [tide, tide, wet][rand(3)];
    for (let v = 0; v < d; v++) {
      const len = Math.round((w * .7 + rand(.4 * w)) * Math.sin(Math.PI * (v + 1) / (d + 1)));
      const u = x - len / 2 + rand(6);
      a.rect(u, y + v, len, 1, color[2 + rand(2)]);
      if (!rand(3)) a.rect(u + 1, y + v, 1 + rand(5), 1, color[5]);
    }
    a.rect(x - 1, y, 4, 1, wet[6]);
    if (outer) a.rect(x + 2, y + d, 2, 1, tide[8]);
  }
  for (let i = 0; i < 320; i++) {
    let x = rand(960), y = rand(1152);
    const left = rand(2) ? -1 : 1;
    const len = 2 + rand(6);
    for (let j = 0; j < len; j++) {
      const u = x + left * (1 + rand(4)), v = y + rand(4) - 1;
      a.line(x, y + 1, u, v + 1, wet[5]);
      a.line(x, y, u, v, wet[2]);
      x = u;
      y = v;
    }
  }
  for (let i = 0; i < 430; i++) {
    const x = rand(960), y = rand(1152);
    if (Math.abs(x - 488) < 48) continue;
    const palette = rand(4) ? moss : stone;
    for (let j = 0; j < 8; j++) {
      const u = x + rand(13), v = y + rand(6);
      a.rect(u, v, rand(6), 2, palette[1 + rand(3)]);
      a.rect(u + 1, v, 1 + rand(2), 1, palette[4 + rand(2)]);
    }
  }
}

function coping(a, x, y, sx, sy) {
  // A cut on the sunken stone lip, with a much darker submerged face.
  const rand = dice(x + y * 97);
  const w = sx ? 4 : 16, h = sy ? 4 : 16;
  a.rect(x, y, w, h, stone[1]);
  a.rect(x + 1, y + 1, w - 1, h - 1, stone[5]);
  if (sy > 0) a.rect(x, y + 4, 16, 4, tide[1]);
  a.rect(x + 1, y, w - 2, 1, stone[7]);
  if (sx) a.rect(x + 1, y + 1, 1, 11, stone[6]);
  if (rand(2)) a.rect(x + rand(w - 2), y + rand(h), 2, 1, stone[4]);
  if (rand(6) === 0) a.stamp(x, y, '..o.. .opo. qpqp. p..o. ...p.');
}

export function basin() {
  const a = new Art(960, 1152), floor = bed(), rand = dice(499);
  for (let y = 0; y < a.h; y++) {
    for (let x = 0; x < a.w; x++) {
      const dry = plane[y >> 4][x >> 4] % 2;
      a.p[y][x] = dry ? floor.p[y][x] : reflected(x, y);
    }
  }
  for (let i = 0; i < 6900; i++) {
    const x = rand(a.w), y = rand(a.h);
    if (!plane[y >> 4][x >> 4]) a.rect(x, y, 1 + rand(10), 1, tide[3 + rand(3)]);
  }
  for (let y = 0; y < 72; y++) {
    for (let x = 0; x < 60; x++) {
      if (plane[y][x] % 2 === 0) continue;
      for (const [sx, sy] of [[-1, 0], [1, 0], [0, -1], [0, 1]]) {
        if (!plane[y + sy]?.[x + sx])
          coping(a, 16 * x + (sx > 0 ? 12 : 0), 16 * y + (sy > 0 ? 12 : 0), sx, sy);
      }
    }
  }
  return a;
}

export function ivy(a, x, y, w, length, flowers = false) {
  const rand = dice(31 * x + y);
  for (let start = 0; start < w; start += 2 + rand(6)) {
    const drop = 4 + rand(length);
    let at = x + start;
    for (let j = 0; j < drop; j += 2) {
      at += rand(3) - 1;
      const sign = rand(2) ? -1 : 1;
      a.rect(at, y + j, 1, 3, moss[1]);
      const value = 1 + rand(4);
      a.rect(at + sign - 1, y + j, 3, 2, moss[value]);
      a.rect(at + sign, y + j - 1, 2, 1, moss[value + 1]);
      if (flowers && !rand(11)) a.stamp(at - 1, y + j, '.c. cec .q.');
    }
  }
}

// The arcade rises in cusps. Following each voussoir around the arch keeps
// the dark mortar continuous even when one side has fallen away.
export function arch(a, x, y, rise, half, depth, view = false) {
  const rand = dice(x + 17 * y);
  const edge = dx =>
      Math.floor(rise * (1 - Math.sqrt(Math.max(0, 1 - Math.abs(dx / half) ** 1.43))));
  for (let dx = -half; dx <= half; dx++) {
    const top = edge(dx);
    const bottom = y + rise + depth;
    for (let py = y + top; py < bottom; py++) {
      const v = (py - y) / (bottom - y);
      const pigment = view ? (v > .94 ? 8 : v > .66 ? 7 : v > .38 ? 6 : 5) : v > .84 ? 2 : 1;
      a.rect(x + dx, py, 1, 1, view ? tide[pigment] : stone[pigment]);
    }
    const shade = 4 + (dx < 0 ? 1 : 0) + (Math.floor((dx + half) / 8) % 3 === 0 ? 1 : 0);
    const x1 = x + dx, y1 = y + top;
    a.rect(x1, y1 - 7, 1, 9, stone[1]);
    a.rect(x1, y1 - 6, 1, 5, stone[shade]);
    a.rect(x1, y1 - 5, 1, 1, stone[shade + 1]);
    if ((dx + half) % 8 === 0) a.rect(x1, y1 - 7, 1, 6, stone[2]);
    if (!rand(3)) a.rect(x1, y1 - 4, 1, 2, stone[shade - 1]);
  }
  for (const sign of [-1, 1]) {
    const u = x + sign * half;
    a.rect(u - 3, y + rise - 2, 7, depth + 2, stone[1]);
    a.rect(u - 2, y + rise - 4, 5, depth + 4, stone[4]);
    a.rect(u - 2, y + rise - 4, 1, depth + 4, stone[6]);
    for (let j = 0; j < depth; j += 10) a.rect(u - 2, y + rise + j, 5, 1, stone[2]);
    a.rect(u - 4, y + rise - 4, 9, 4, stone[5]);
    a.rect(u - 4, y + rise - 4, 8, 1, stone[7]);
  }
}

export function pier(a, x, foot, h, broken = false) {
  const rand = dice(foot * 17 + x);
  const top = foot - h;
  a.oval(x + 2, foot, 19, 4, stone[1]);
  for (let i = 0; i < 22; i++) {
    const v = [2, 3, 4, 5, 4, 3, 5, 6, 5, 4, 3, 4, 5, 6, 5, 4, 3, 2, 3, 4, 3, 2][i];
    const chip = broken ? rand(8) : 0;
    a.rect(x + i - 11, top + chip, 1, h - chip, stone[v]);
  }
  for (let i = top + 11; i < foot - 10; i += 10) {
    a.rect(x - 11, i, 22, 1, stone[2]);
    a.rect(x - 7 + rand(10), i - 2, 3, 2, stone[4]);
  }
  const rings = [[foot - 5, 32], [foot - 10, 28], [foot - 14, 24]];
  if (!broken) rings.push([top, 32], [top + 5, 28], [top + 10, 25], [top + 14, 23]);
  for (const [y, w] of rings) {
    a.rect(x - w / 2, y, w, 5, stone[1]);
    a.rect(x - w / 2 + 1, y, w - 2, 3, stone[4]);
    a.rect(x - w / 2 + 2, y, w - 6, 1, stone[7]);
    a.rect(x - w / 2 + 3, y + 1, w / 3, 1, stone[5]);
  }
  if (broken || rand(2)) ivy(a, x - 14, top + 2, 24, Math.min(32, h / 2), true);
  ivy(a, x - 16, foot - 9, 24, 8);
}

export function glint(a, x, y, w, h, light = rose) {
  const rand = dice(x + 4 * y);
  for (let j = 0; j < h; j++) {
    const spread = Math.round(w * (.2 + j / h));
    if (rand(5) < 2) continue;
    const px = x - spread + rand(spread * 2 + 1), len = 2 + rand(5 + Math.floor(w / 3));
    a.rect(px, y + j, len, 1, light[2 + rand(4)]);
    if (!rand(3)) a.rect(px, y + j, Math.max(1, len - 4), 1, light[6 + rand(3)]);
  }
}

export function pew(a, x, y, w, broken = false) {
  const rand = dice(x + 3 * y);
  for (let j = 0; j < 4; j++) a.rect(x + 2 + j, y + 15 + j, w - j * 2, 1, stone[1 + j % 2]);
  a.rect(x, y, w, 16, stone[1]);
  a.rect(x + 2, y + 2, w - 4, 6, wood[4]);
  a.rect(x + 2, y + 1, w - 4, 1, wood[6]);
  a.rect(x + 2, y + 9, w - 4, 3, wood[5]);
  for (let i = 0; i < w; i += 10) a.rect(x + i + 2, y + 2, 1, 6, wood[2]);
  for (let j = 0; j < w / 4; j++) {
    const u = x + 3 + rand(w - 11);
    a.rect(u, y + 2 + rand(5), 1 + rand(4), 1, wood[3 + rand(3)]);
    a.rect(u, y + 10, 1 + rand(5), 1, wood[4 + rand(3)]);
  }
  a.rect(x + 5, y + 7, w - 10, 1, wood[3]);
  a.rect(x + 4, y + 11, w - 8, 1, wood[6]);
  for (const u of [x + 6, x + w - 8]) {
    a.rect(u, y + 3, 2, 2, wood[1]);
    a.rect(u, y + 3, 1, 1, wood[6]);
  }
  if (broken) {
    for (let i = 0; i < 16; i++) a.rect(x + i + 8, y, 1, rand(9), stone[2]);
    ivy(a, x + 8, y + 5, 10, 7);
  }
  for (const x1 of [x, x + w - 5]) {
    a.rect(x1, y - 1, 5, 16, wood[1]);
    a.rect(x1 + 1, y - 1, 3, 14, wood[4]);
    a.rect(x1 + 1, y, 1, 11, wood[6]);
    a.stamp(x1, y - 3, '..g.. .gzg. .BBJ. .KSJ.');
  }
}

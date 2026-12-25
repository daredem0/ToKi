// The open watchman's iron ribs, copper ties and barred visor seen from the apron.
// The clapper, hem, pauldrons and helmet have different distances to the floor.
import {fabric, fire} from './harbour-paint.mjs';
import {Art} from './pixels.mjs';
import {clay, gradient, iron, oak, roll, shape, smooth, tide, unit, wall} from './prologue-brushes.mjs';

function chain(a, x, offset, links) {
  for (let i = 0; i < links; i++) {
    const y = offset + i * 9;
    for (let n = 0; n < 3; n++)
      a.oval(x, y, (i % 2 ? 2 : 4) - n, 7 - n, [iron[0], iron[4], oak[4]][n], false);
    a.rect(x - 1, y - 6, 2, 1, iron[7]);
  }
}
function lamp(a, x) {
  a.rect(x - 5, 0, 10, 87, oak[1]);
  for (let j = 0; j < 90; j += 6) a.line(x - 2, j, x + 4, j + 2, oak[4]);
  a.oval(x, 69, 6, 6, oak[6], false);
  shape(
      a, oak[0],
      [[x - 4, 69], [x - 12, 80], [x - 9, 105], [x + 10, 105], [x + 12, 80], [x + 4, 69]]);
  a.rect(x - 8, 80, 17, 20, fire[4]);
  a.rect(x - 6, 81, 13, 16, fire[6]);
  a.rect(x - 4, 85, 7, 10, fire[7]);
  for (const s of [-1, 1]) {
    a.line(x + s * 3, 71, x + s * 11, 79, oak[6]);
    a.line(x + s * 6, 80, x + s * 4, 100, oak[3]);
  }
  for (const y of [78, 98, 103]) {
    a.rect(x - 12, y, 25, 3, oak[3]);
    a.rect(x - 11, y, 23, 1, oak[6]);
  }
  a.rect(x - 3, 105, 6, 5, oak[1]);
  a.rect(x - 2, 105, 3, 4, oak[5]);
}

function jamb(a, s) {
  const x = u => 160 + s * u;
  const pick = roll(310 + s);
  for (const d of [83, 112, 137]) {
    const u = x(d);
    wall(a, u - 12, 0, 26, 143, 12, iron.slice(0, 5));
    a.rect(u - 10, 0, 4, 136, iron[2]);
    a.rect(u + 8, 0, 3, 136, oak[2]);
    for (let j = 0; j < 7; j++) {
      const y = j * 21 + pick(10);
      a.rect(u - 13, y, 27, 6, iron[0]);
      a.rect(u - 11, y, 23, 1, iron[4]);
      a.rect(u - 10, y + 2, 21, 2, iron[2]);
    }
  }
  const h = s > 0 ? 107 : 138;
  const u = x(136);
  shape(
      a, fabric[1],
      [[u - 21, 0], [u + 18, 0], [u + 11, h - 7], [u - 5, h - 25], [u - 12, h], [u - 15, h - 63]]);
  for (let j = 0; j < 10; j++) {
    const v = u + 3 * j - 16, w = v + 3;
    const b = h - 11 - pick(29);
    shape(
        a, fabric[j % 4 === 0 ? 1 : 2 + j % 2],
        [[v, 0], [w + 1, 0], [w - 1, b - 20], [v + 2, b + 6], [v - 1, b]]);
  }
  for (let j = 0; j < 3; j++) {
    const y = 31 + j * 19;
    a.line(u - 9, y, u, y + 8, oak[5]);
    a.line(u, y + 8, u + 9, y, oak[5]);
  }
  chain(a, x(124), s * 3, 10);
  chain(a, x(77), 0, 13);
  lamp(a, x(107));
}

export function chamber() {
  const a = new Art(320, 192);
  gradient(a, 0, 192, tide.slice(0, 4));
  wall(a, 0, 0, 320, 158, 13, iron.slice(0, 4));
  a.oval(160, 77, 85, 91, iron[0]);
  a.oval(160, 77, 80, 84, oak[4]);
  a.oval(160, 77, 79, 83, iron[1]);
  a.oval(160, 77, 74, 78, iron[3], false);
  a.oval(160, 77, 69, 73, tide[1]);
  for (let i = 0; i < 27; i++) {
    const t = i * Math.PI / 14;
    const x = 160 + Math.sin(t) * 74, y = 77 + Math.cos(t) * 78;
    a.oval(x, y, 2, 2, oak[2]);
    a.oval(x, y - 1, 1, 1, oak[6]);
  }
  for (let j = 0; j < 139; j++) {
    const w = Math.round(Math.sqrt(68 ** 2 - ((j - 77) * .86) ** 2));
    a.rect(160 - w, j, w * 2, 1, tide[2 + Math.floor((139 - j) / 42)]);
    for (const x of [133, 187])
      if (j > 20) a.rect(x, j, 5, 1, tide[1]);
  }
  const pick = roll(882);
  for (let i = 0; i < 80; i++) {
    const x = 113 + pick(78), y = 18 + pick(114);
    a.rect(x, y, 1 + pick(16), 1, tide[2 + Math.floor((140 - y) / 42) + pick(3) - 1]);
  }
  for (const s of [-1, 1]) jamb(a, s);
  wall(a, 0, 136, 320, 59, 12, iron.slice(0, 5));
  for (let j = 0; j < 9; j++) {
    const x = pick(313), y = 136 + pick(44);
    a.oval(x, y, 27, 2, tide[1]);
    a.rect(x - 14, y, 18, 1, tide[4]);
  }
  for (const s of [-1, 1]) {
    const x = s > 0 ? 279 : 0;
    a.rect(x, 122, 41, 21, iron[0]);
    a.rect(x, 123, 41, 4, iron[2]);
    a.rect(x, 123, 41, 1, iron[5]);
    chain(a, x + 19, 114, 10);
    for (let j = 0; j < 6; j++) {
      const u = 160 + s * (76 + j * 8), v = 154 + 3 * j;
      a.oval(u, v, 8, 6, oak[1]);
      a.oval(u, v - 1, 7, 4, oak[3]);
      for (let i = 0; i < 4; i++)
        a.line(u + i * 3 - 5, v - 2, u + i * 3 - 7, v + 1, oak[6 - i % 3]);
    }
    for (const d of [3, 11, 15, 19]) {
      const v = 160 + s * (88 + d * 2);
      a.rect(v, 146, 2, 1, clay[6]);
      a.rect(v - 4, 148, 4, 1, clay[4]);
    }
  }
  a.oval(160, 153, 85, 12, iron[0]);
  a.oval(160, 154, 73, 8, iron[1]);
  return a;
}

function rope(a, t, y) {
  const u = smooth(t / 43), v = smooth((t - 63) / 38);
  const skew = Math.sin(t * .09) * u * (1 - v);
  for (let i = 0; i < y; i++) {
    const f = i / y, w = Math.sin(Math.PI * f);
    const x = 96 + w * (u * 16 + skew * 8) + u * Math.sin(f * 7) * 11 + v * f * 21;
    a.rect(x - 5, i, 11, 1, oak[1]);
    a.rect(x - 4, i, 8, 1, oak[3]);
    for (let j = -3; j < 4; j++)
      a.rect(x + j, i, 1, 1, oak[(i + 2 * j + 9) % 7 < 2 ? 3 : j < 1 ? 6 : 5]);
  }
}

// Follow a widening arc into a loose stack on each side of the empty helmet.
function ribs(a, t, s) {
  const fall = unit((t - 29) / 43) ** 2;
  const joint = 96 + s * (34 + 21 * fall), y = 68 + 75 * fall;
  const x = d => 96 + s * d;
  shape(a, iron[0], [
    [x(9 + 20 * fall), y - 13], [joint, y - 9], [x(57 + 19 * fall), 149], [x(7 + 30 * fall), 151]
  ]);
  for (let i = 0; i < 5; i++) {
    const f = unit((t - 32 + i * 2) / 41) ** 2;
    const X = x(16 + 4 * i + f * (27 - i * 2)), Y = 61 + i * 2 + f * (85 - i * 2);
    const U = x(17 + 10 * i + f * (13 - i)), V = 150 - 4 * (i % 2) + f * 5;
    for (let j = -5; j <= 5; j++) {
      const l = j + 5;
      const shift = j * s;
      const color = iron[[0, 2, 4, 6, 5, 4, 3, 3, 2, 1, 0][l]];
      a.line(X + shift, Y + j * f, U + shift, V + j * f, color);
    }
    a.oval(U, V, 4, 2, iron[1]);
    a.oval(U, V - 2, 2, 1, oak[6]);
  }
  for (let i = 0; i < 4; i++) {
    const tuck = unit((t - 29) / 43) ** 2;
    const u = x(18 + 25 * tuck), v = x(36 + 6 * i + 22 * tuck);
    const y = (76 + i * 17) * (1 - tuck) + (128 + 6 * i) * tuck;
    for (let j = 0; j < 5; j++)
      a.line(u, y + j, v, y + j - 6, [oak[1], clay[7], clay[5], oak[4], oak[1]][j]);
    a.oval(u, y + 2, 3, 3, oak[2]);
    a.oval(u, y + 2, 1, 1, clay[7]);
  }
  a.oval(joint, y, 18, 16, iron[0]);
  a.oval(joint, y - 1, 16, 14, iron[6]);
  a.oval(joint, y + 1, 16, 12, iron[4]);
  a.oval(joint, y + 4, 16, 10, iron[2]);
  a.oval(joint, y + 4, 10, 8, iron[3]);
  a.oval(joint, y + 4, 7, 6, oak[3]);
  a.oval(joint, y + 3, 4, 4, oak[5]);
  a.rect(joint - 2, y, 4, 2, oak[7]);
  for (let j = 0; j < 4; j++)
    a.line(joint - 10 * s + j * s * 5, y - 11, joint - 6 * s + j * s * 5, y - 7, oak[7]);
}
function helm(a, t) {
  const fall = unit((t - 40) / 40) ** 2;
  const jump = t > 80 && t < 98 ? Math.sin((t - 80) * Math.PI / 18) : 0;
  const x = 96 + 19 * fall + 4 * smooth((t - 80) / 37), y = 42 + 95 * fall - 5 * jump;
  const angle = .04 * Math.sin(t * .1) + .72 * fall - .16 * jump;
  const u = (i, j) => x + i * Math.cos(angle) - j * Math.sin(angle);
  const v = (i, j) => y + i * Math.sin(angle) + j * Math.cos(angle);
  const bar = (i, j, z, k, c) => a.line(u(i, j), v(i, j), u(z, k), v(z, k), c);
  a.oval(x, y, 23, 23, iron[0]);
  a.oval(x, y - 1, 21, 21, iron[5]);
  a.oval(x, y - 2, 19, 19, iron[4]);
  a.oval(x, y + 3, 19, 17, iron[2]);
  a.oval(x, y + 3, 17, 14, iron[0]);
  for (let j = -8; j < 16; j++) bar(-17, j, 17, j, iron[0]);
  for (let i = -13; i < 17; i += 8) {
    for (let k = 0; k < 4; k++) bar(i + k, -6, i + k, 16, [iron[6], iron[4], iron[3], iron[2]][k]);
  }
  for (let i = 0; i < 5; i++)
    bar(-21, i - 10, 21, i - 10, [oak[3], oak[7], oak[6], oak[5], oak[1]][i]);
  bar(-11, -15, -5, -18, iron[8]);
  bar(-6, -18, -2, -18, iron[7]);
  bar(2, -13, 4, -10, iron[1]);
  bar(4, -10, 7, -4, iron[1]);
  for (const s of [-1, 1]) a.oval(u(s * 18, -8), v(s * 18, -8), 1, 1, clay[8]);
}

function clapper(a, t) {
  const fall = unit((t - 15) / 49) ** 2;
  const bounce = Math.max(0, 1 - (t - 64) / 25) * Math.abs(Math.sin((t - 64) * .17));
  const x = 96 - 9 * fall - 9 * smooth((t - 65) / 27);
  const y = 102 + 65 * fall - (t > 64 ? 12 * bounce : 0);
  const d = unit((t - 38) / 39) ** 2;
  const X = x - 27 * d, Y = y - 39 * (1 - d) - 4;
  for (let j = -3; j < 4; j++)
    a.line(
        X + j * (1 - d), Y + j * d, x + j * (1 - d), y + j * d,
        [oak[2], fire[5], fire[6], fire[5], fire[4], fire[2], oak[2]][j + 3]);
  a.oval(X, Y, 4, 4, oak[2]);
  a.oval(X, Y, 2, 2, oak[6]);
  a.oval(x, y, 12, 14, iron[0]);
  a.oval(x, y, 10, 12, fire[2]);
  a.oval(x - 1, y - 2, 9, 10, fire[4]);
  a.oval(x - 3, y - 3, 6, 8, fire[5]);
  a.oval(x - 4, y - 5, 3, 4, 'z');
  a.rect(x - 5, y - 8, 3, 2, 'e');
  a.line(x + 3, y, x + 1, y + 9, fire[3]);
}
// The dark straps and overlapping neck plates connect the two sides. Once
// released they fold flat under the weight of the helmet.
function lining(a, t) {
  const drop = unit((t - 31) / 43) ** 2;
  for (let i = 0; i < 5; i++) {
    const top = 54 + i * 18;
    const y = top * (1 - drop) + (128 + i * 7) * drop;
    const w = 30 + i * 3 + drop * (30 - i);
    const depth = 24 - 15 * drop;
    shape(a, iron[0], [
      [96 - w, y], [96 - w + 17, y - 5], [96 + w - 17, y - 5], [96 + w, y], [96 + w - 8, y + depth],
      [96 - w + 8, y + depth]
    ]);
    a.rect(106 - w, y + 1, w * 2 - 19, depth - 1, iron[1]);
    for (const s of [-1, 1]) {
      const x = 96 + s * w;
      a.line(x, y - 1, 96 + s * 8, y + 6, iron[4]);
      a.line(x, y, 96 + s * 8, y + 7, iron[3]);
      a.line(x, y + 3, 96 + s * 8, y + 10, iron[2]);
    }
    if (i === 4) a.line(96 - w, y + 4, 95 + w, y + 7, oak[4]);
  }
}
export function collapse(a, t) {
  rope(a, t, 40 + 99 * unit((t - 38) / 42) ** 2);
  lining(a, t);
  for (const s of [-1, 1]) ribs(a, t, s);
  helm(a, t);
  clapper(a, t);
  const pick = roll(113);
  for (let i = 0; i < 23; i++) {
    const u = (t - 63 - pick(16)) / 33;
    const x = 27 + pick(135), d = pick(55) - 28, h = pick(32);
    if (u > 0 && u < 1)
      a.rect(x + d * u, 158 - 4 * h * u * (1 - u), 2, 1, i % 3 ? iron[7] : oak[7]);
  }
}

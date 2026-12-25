import {cord, dice, fabric, fire, ice, ink, moss, post, river, stone, stripe, wood} from './harbour-paint.mjs';
import {barrel, ivy, lantern, reeds} from './harbour-props.mjs';
import {land, shimmer, tide} from './harbour-river.mjs';
import {beam, masonry} from './harbour-walls.mjs';
import {pack} from './harbour.mjs';
import {Art, atlas, objects} from './pixels.mjs';
import {clay, iron, leaf, oak, shape} from './prologue-brushes.mjs';
import {northSteps} from './stairs.mjs';

// The watchman's iron ribs curl open like the fingers of an empty glove.
export function sexton(open, frame) {
  const a = new Art(48, 48);
  const y = 2 + Math.round(1.6 * Math.sin(frame * Math.PI / 4)), t = Math.sin(frame * Math.PI / 4);
  a.oval(24, 43, 17, 3, ink);
  a.oval(24, 42, 12, 2, iron[2]);
  shape(a, ink, [[10, y + 13], [16, y + 7], [31, y + 7], [38, y + 13], [43, y + 38], [6, y + 38]]);
  for (const s of [-1, 1]) {
    const x = k => 24 + s * k;
    for (let i = 0; i < 5; i++) {
      const u = x(5 + i * 2), v = x(5 + i * 3 + Math.round(t));
      for (let k = 0; k < 4; k++)
        a.line(
            u + k * s, y + 12, v + k * s, y + 39 - (i % 3) * 2,
            [iron[2], iron[3], iron[4], ink][k]);
    }
    a.oval(x(12), y + 14, 6, 6, ink);
    a.oval(x(12), y + 13, 5, 5, iron[5]);
    a.oval(x(12), y + 15, 5, 4, iron[2]);
    for (let j = 0; j < 3; j++) a.line(x(10 + j * 2), y + 9 + j, x(12 + j * 2), y + 12 + j, oak[6]);
  }
  a.oval(24, 24 + y, 9, 13, ink);
  a.oval(24, 9 + y, 8, 8, ink);
  a.oval(24, 9 + y, 7, 7, iron[5]);
  a.oval(25, 11 + y, 6, 6, iron[2]);
  a.rect(18, 9 + y, 12, 7, ink);
  for (let i = 0; i < 4; i++) a.rect(19 + i * 3, 9 + y, 1, 7, iron[5]);
  a.rect(17, 8 + y, 14, 2, oak[6]);
  a.rect(20, 5 + y, 3, 1, iron[8]);
  for (let j = 0; j < 4; j++)
    for (const s of [-1, 1]) {
      const u = 24 + s * (open ? 6 : 1), v = 24 + s * (open ? 12 : 9), z = 18 + y + 4 * j;
      a.line(u, z + 2, v, z, oak[6]);
      a.line(u, z + 3, v, z + 1, clay[3]);
    }
  if (open) {
    a.rect(23, y + 16, 2, 11, fire[5]);
    a.oval(24, y + 27, 5, 6, fire[3]);
    a.oval(24, y + 27, 4, 5, fire[6]);
    a.oval(23, y + 26, 2, 3, fire[7]);
  } else
    stripe(a, 22, y + 17, 4, Array(18).fill(iron[4]));
  return a;
}
function eye(mode) {
  const a = new Art(32, 32), on = mode === 'open', r = on ? fire : mode === 'rung' ? leaf : iron;
  for (const x of [3, 26]) beam(a, x, 4, 4, 25);
  stripe(a, 1, 4, 30, [ink, r[5], r[3], ink]);
  a.oval(16, 16, 10, 10, ink);
  a.oval(16, 16, 9, 9, r[3]);
  a.oval(16, 16, 7, 7, ink);
  if (mode === 'shut') {
    for (let i = 0; i < 4; i++) stripe(a, 9, 10 + i * 4, 15, [iron[4], iron[2], ink]);
  } else {
    a.oval(16, 15, 4, 5, r[5]);
    a.rect(12, 15, 9, 4, r[5]);
    a.rect(10, 19, 13, 2, r[6]);
    a.rect(15, 21, 3, 2, r[6]);
    a.rect(14, 12, 2, 5, r[6]);
    if (on)
      for (let i = 0; i < 3; i++) a.rect(13 + i * 3, 1 - i % 2, 1, 2, fire[7]);
    else
      for (const s of [-1, 1]) a.line(16, 28, 16 + s * 6, 23, leaf[6]);
  }
  return a;
}
function mark(i) {
  const a = new Art(48, 112);
  for (let s of [-1, 1]) {
    for (let y = 24; y < 96; y += 4) a.rect(24 + s * 13, y, 1, 3, clay[5]);
    for (let j = 0; j < 4; j++) {
      const y = 38 + j * 16 + i;
      a.line(24, y, 24 + s * 9, y - 6, fire[6]);
      a.line(24, y + 1, 24 + s * 9, y - 5, fire[3]);
    }
  }
  return a;
}
function portcullis() {
  const a = new Art(80, 48);
  for (let j = 0; j < 10; j++) {
    const x = 8 * j;
    for (let i = 0; i < 5; i++)
      a.rect(x + 1 + i, 5, 1, 36, [ink, iron[5], iron[3], iron[2], ink][i]);
    a.line(x + 3, 39, x + 3, 43, oak[6]);
  }
  for (let y of [5, 14, 31]) {
    stripe(a, 0, y, 80, [ink, clay[6], oak[4], ink]);
    for (let j = 0; j < 10; j++) a.rect(8 * j + 3, y + 1, 1, 1, fire[7]);
  }
  return a;
}
function token() {
  const a = new Art(16, 16);
  a.oval(8, 10, 7, 5, ink);
  a.oval(8, 9, 6, 5, fire[3]);
  a.oval(8, 8, 6, 5, fire[6]);
  a.oval(8, 8, 4, 3, wood[4]);
  a.rect(6, 6, 1, 5, fire[7]);
  a.line(6, 8, 9, 6, fire[7]);
  a.line(6, 8, 9, 10, fire[7]);
  a.rect(4, 3, 2, 2, fire[7]);
  return a;
}
function layout() {
  const grid = Array.from({length: 48}, () => Array(48).fill('.'));
  function path(x, y, w, h, t = ':') {
    for (let i = y; i < y + h; i++) grid[i].fill(t, x, x + w);
  }
  path(22, 39, 5, 7, '=');
  path(20, 34, 9, 8);
  path(18, 35, 3, 5);
  path(11, 36, 9, 3, '=');
  path(7, 34, 6, 6);
  path(6, 35, 2, 3);
  path(15, 18, 18, 12);
  path(14, 20, 20, 8);
  path(23, 21, 2, 2, '.');
  path(22, 5, 5, 14);
  path(20, 10, 9, 6);
  path(27, 10, 6, 3, '=');
  path(31, 8, 5, 6);
  path(33, 7, 2, 1);
  path(19, 11, 2, 4);
  return grid;
}
function chain(a, x, y, end, slope = 0) {
  for (let dy = 0; dy < end - y; dy += 6) {
    const u = x + Math.round(dy * slope), v = y + dy;
    a.oval(u, v, 2, 4, ink);
    a.oval(u, v, 1, 3, oak[4], false);
    a.rect(u - 1, v - 2, 1, 2, oak[6]);
  }
}
function wheel(a, x, y, r) {
  for (let i = 0; i < 8; i++) {
    const k = i * Math.PI / 4, u = Math.round(x + (r + 4) * Math.cos(k)),
          v = Math.round(y + (r + 4) * Math.sin(k));
    for (let j = 0; j < 4; j++) a.line(x + j, y, u + j, v, [ink, wood[6], wood[4], ink][j]);
  }
  for (let i = 0; i < 6; i++)
    a.oval(x, y, r - i, r - i, [ink, oak[6], oak[4], oak[3], clay[3], ink][i], false);
  a.oval(x, y, 7, 7, ink);
  a.oval(x, y, 6, 6, iron[5]);
  a.oval(x, y, 4, 4, iron[1]);
  a.oval(x, y, 2, 2, oak[7]);
  for (let j = 0; j < 6; j++)
    a.line(x - 12 + j, y - r + 3, x + 4 + j, y + r - 2, oak[j % 2 ? 5 : 3]);
}
function bell(a, x, y) {
  const rand = dice(431);
  for (const s of [-1, 1]) {
    const u = x + s * 80;
    beam(a, u - 9, y - 13, 18, 98);
    beam(a, u - 20, y + 65, 40, 9);
    for (let i = 0; i < 8; i++) a.line(u, y + 44 + i, u - s * 42, y - 1 + i, wood[i === 0 ? 5 : 2]);
    lantern(a, u, y + 41);
    chain(a, u - s * 17, y - 18, y + 28, -s * .33);
  }
  for (let j = 0; j < 2; j++)
    stripe(a, x - 106, y - 10 + j * 5, 212, [ink, oak[5], oak[3], oak[2], ink]);
  for (let i = 0; i < 4; i++) a.oval(x, y + 6, 10 - i, 11 - i, oak[6 - i], false);
  a.oval(x, y + 72, 56, 10, ink);
  for (let j = 0; j <= 65; j++) {
    const w = Math.round(23 + 9 * Math.sqrt(Math.min(1, j / 14)) + 22 * Math.pow(j / 65, 3));
    for (let u = -w; u <= w; u++) {
      const v = u / w, k = Math.sin((v + 1) * Math.PI * 1.6);
      const band = [1, 8, 13, 48, 53, 60, 64];
      const val = 2.7 + 1.6 * k + .54 * Math.sin(u * .33) + .4 * rand(3) +
          (band.includes(j)         ? 2 :
               band.includes(j - 1) ? -2 :
                                      0);
      const shade =
          rand(17) === 0 || Math.sin(j * .28 + v * 13) + Math.sin(u * .21) > 1.62 ? leaf : oak;
      a.rect(
          x + u, y + 6 + j + Math.round(4 * v * v), 1, 1,
          Math.abs(u) === w ? ink : shade[Math.min(6, Math.max(1, Math.round(val)))]);
    }
  }
  for (let i = 0; i < 6; i++)
    a.oval(x, y + 72, 56 - i, 8 - i, [ink, clay[6], clay[4], oak[3], ink, ink][i]);
  a.oval(x, y + 73, 8, 8, ink);
  a.oval(x, y + 72, 6, 7, oak[4]);
  a.oval(x - 2, y + 70, 3, 3, oak[7]);
  for (let s of [-1, 1]) {
    for (let i = 0; i < 3; i++) a.oval(x + 11 * s, y + 36, 10 - i, 6 - i, oak[6 - i], false);
    a.line(x + 10 * s, y + 30, x, y + 21, oak[6]);
    a.line(x + 10 * s, y + 42, x, y + 50, oak[6]);
  }
  const crack = [[32, 76], [18, 57], [25, 54], [19, 49], [24, 40], [19, 34]];
  for (let i = 1; i < crack.length; i++)
    for (let j = 0; j < 4; j++) {
      const [u, v] = crack[i - 1], [b, c] = crack[i];
      a.line(x + u + j, y + v, x + b + j, y + c, [oak[7], ink, ink, oak[2]][j]);
    }
}
function approach(a) {
  for (const x of [126, 177, 280, 345, 439, 493]) {
    post(a, x, 636, 47, true);
    shimmer(a, x, 634, 42);
  }
  for (let j = 0; j < 2; j++) cord(a, 148, 540 + j * 4, 315, 495 + j * 6, 39);
  masonry(a, 93, 512, 108, 49);
  beam(a, 114, 506, 7, 54);
  beam(a, 175, 506, 7, 54);
  wheel(a, 144, 534, 31);
  for (let j = 0; j < 4; j++) cord(a, 148, 530 + j * 2, 176, 555 + j * 2, 4);
  ivy(a, 103, 512, 35, true);
  lantern(a, 186, 552);
  barrel(a, 109, 586);
  for (const x of [224, 271]) {
    post(a, x, 584, 28);
    post(a, x, 630, 33);
    lantern(a, x, 560);
  }
  cord(a, 221, 558, 273, 558, 11);
  for (let j = 0; j < 5; j++) reeds(a, 284 + 3 * j, 617 + 4 * (j % 3));
  for (let j = 0; j < 3; j++) stripe(a, 127, 566 + j * 4, 31, [oak[5], oak[3], oak[3], ink]);
  for (let j = 0; j < 2; j++) stripe(a, 131, 568 + j * 4, 21 - j * 8, [oak[7]]);
  bell(a, 392, 469);
  // The chain runs from the hoist along the edge of the approach.
  for (const x of [284, 312, 464, 512]) {
    const y = x === 284 ? 625 : x === 512 ? 598 : 654;
    post(a, x, y, 39, true);
    chain(a, x, y - 37, y + 12);
    for (let n = 0; n < 3; n++) a.oval(x, y + 5 + n * 5, 9 + n * 2, 2, river[5 - n], false);
  }
  cord(a, 284, 587, 312, 616, 14);
  cord(a, 464, 617, 512, 561, 28);
  for (let i = 0; i < 3; i++) cord(a, 437 + i, 679, 465 + i, 618, 8);
  for (let j = 0; j < 4; j++) reeds(a, 455 + j * 7, 684 + j % 2 * 4);
  barrel(a, 329, 639);
  barrel(a, 343, 641);
  for (const x of [348, 436]) {
    post(a, x, 700, 34, true);
    lantern(a, x, 675);
    shimmer(a, x, 699, 42);
  }
  for (let j = 0; j < 4; j++)
    stripe(a, 368, 720 - j * 6, 48, [ink, stone[4], stone[2], stone[1], ink]);
  for (const x of [359, 421]) post(a, x, 571, 28, true);
}
function pit(a) {
  for (const u of [191, 548]) {
    masonry(a, u, 238, 28, 205);
    for (let j = 0; j < 3; j++) {
      const y = 243 + j * 75;
      beam(a, u - 3, y, 34, 10);
      lantern(a, u + 14, y + 13);
      ivy(a, u, y, 29, true);
    }
    chain(a, u + 12, 244, 396);
  }
  const rand = dice(92);
  for (let j = 0; j < 670; j++) {
    const t = rand(628) * .01, r = rand(80) + 17, x = 384 + Math.round(1.32 * r * Math.cos(t)),
          y = 383 + Math.round(r * .78 * Math.sin(t));
    if (j < 320) a.rect(x, y, 1 + rand(4), 1, wood[2 + rand(3)]);
  }
  for (const r of [69, 72, 78, 94]) {
    a.oval(384, 382, r, Math.round(r * .71), stone[1], false);
    a.oval(384, 383, r, Math.round(r * .71), r === 78 ? oak[4] : stone[4], false);
  }
  for (const x of [272, 492]) {
    const y = 401;
    for (let j = 0; j < 2; j++) a.oval(x + 2, 395, 28 + j * 4, 19 + j * 3, oak[4 - j], false);
  }
  a.oval(384, 351, 26, 21, ink);
  a.oval(384, 351, 25, 20, oak[5]);
  a.oval(384, 352, 24, 20, iron[3]);
  a.oval(384, 352, 21, 18, ink);
  a.oval(384, 354, 19, 15, river[1]);
  a.oval(384, 357, 17, 11, river[3]);
  for (let i = 0; i < 23; i++)
    a.rect(371 + rand(20), 351 + rand(13), rand(7), 1, river[rand(5) + 1]);
  for (const x of [247, 516])
    for (const y of [291, 476]) {
      post(a, x, y, 39, true);
      lantern(a, x, y - 25);
    }
  for (let j = 0; j < 3; j++)
    for (const x of [300, 450]) {
      const dx = x + (x > 400 ? 1 : -1) * 21 * j;
      chain(a, dx, 226, 288);
      a.oval(dx, 278, 5, 8, oak[3]);
      a.oval(dx - 1, 276, 4, 6, iron[4]);
    }
}
function stair(a) {
  masonry(a, 292, 0, 203, 113);
  for (let j = 0; j < 4; j++) stripe(a, 286, 4 + j * 6, 215, [ink, stone[4], stone[3], stone[2]]);
  for (let j = 0; j < 3; j++)
    for (let x of [322 - j * 14, 448 + j * 14]) {
      masonry(a, x, 45, 14, 111);
      ivy(a, x, 46, 68, true);
      beam(a, x - 1, 148, 16, 10);
      chain(a, x + 6, 74, 132);
    }
  a.oval(392, 77, 52, 61, stone[1]);
  a.oval(392, 76, 48, 58, stone[4]);
  a.oval(392, 78, 44, 55, stone[1]);
  a.oval(392, 79, 33, 45, ink);
  a.rect(359, 78, 67, 48, ink);
  for (let x of [356, 425]) {
    beam(a, x, 65, 6, 63);
    lantern(a, x, 103);
  }
  for (let j = 0; j < 17; j++) {
    const t = j * Math.PI / 16, u = 392 + Math.round(46 * Math.cos(t)),
          v = 76 - Math.round(54 * Math.sin(t));
    const dx = Math.round(6 * Math.cos(t)), dy = -Math.round(6 * Math.sin(t));
    a.line(u - dx, v - dy, u + dx, v + dy, iron[2]);
    a.line(u + 1 - dx, v - dy, u + 1 + dx, v + dy, iron[6]);
  }
  for (let s of [-1, 1]) {
    const x = 392 + 40 * s;
    for (let j = 0; j < 6; j++)
      stripe(a, x - 7, 71 + 10 * j, 14, [ink, stone[5], ...Array(7).fill(stone[3])]);
    lantern(a, x, 103);
  }
  for (let i = 0; i < 5; i++) stripe(a, 367, 110 + i * 4, 50, [stone[4], stone[2], stone[1], ink]);
  a.stamp(368, 79, northSteps().p);
  for (let x of [465, 494]) {
    post(a, x, 176, 32);
    post(a, x, 215, 35);
    shimmer(a, x, 215, 40);
  }
  masonry(a, 506, 82, 74, 54);
  ivy(a, 509, 83, 42, true);
  lantern(a, 568, 128);
  for (let j = 0; j < 6; j++) stripe(a, 516, 134 + 5 * j, 44, [stone[4], stone[3], stone[1], ink]);
  a.line(535, 134, 541, 164, ink);
  a.line(538, 144, 545, 152, ink);
  for (let x of [353, 425]) {
    post(a, x, 272, 46, true);
    lantern(a, x, 244);
  }
}
export function buildPit() {
  const a = new Art(768, 768), grid = layout();
  tide(a);
  land(a, grid);
  approach(a);
  pit(a);
  stair(a);
  combatFloor(a, grid);
  pack('pit', 'The watch', a, (x, y) => grid[y][x] !== '.');
  const frames = {};
  for (let i = 0; i < 8; i++) {
    frames['iron' + i] = sexton(false, i);
    frames['heart' + i] = sexton(true, i);
  }
  atlas('sexton', frames, 48, 4);
  objects('shutters', {
    votive: votive(),
    open: eye('open'),
    shut: eye('shut'),
    rung: eye('rung'),
    gate: portcullis(),
    token: token(),
    danger: mark(0)
  });
  atlas('wages', {token: token()});
}
function votive() {
  const a = new Art(16, 16);
  a.oval(8, 9, 6, 6, ink);
  a.oval(8, 8, 5, 5, oak[5]);
  a.oval(8, 8, 4, 4, iron[2]);
  a.oval(8, 9, 2, 3, fire[5]);
  a.rect(7, 6, 2, 4, fire[7]);
  return a;
}
function combatFloor(a, grid) {
  const fight = new Art(320, 192);
  fight.stamp(-224, -288, a.p);
  stripe(fight, 124, 5, 72, [ink, oak[5], ...Array(14).fill(oak[2]), oak[4], ink]);
  for (let j = 0; j < 4; j++) {
    fight.oval(136 + j * 16, 15, 7, 7, oak[4]);
    fight.oval(136 + j * 16, 15, 6, 6, ink);
  }
  for (let i = 0; i < 5; i++)
    stripe(fight, 109, 167 + 6 * i, 102, [iron[1], iron[3], iron[2], ink]);
  for (const x of [0, 304]) {
    masonry(fight, x, 29, 16, 106);
    chain(fight, x + 7, 37, 129);
    for (const y of [26, 127]) {
      stripe(fight, x, y, 16, [ink, oak[6], oak[4], oak[3], ink]);
      fight.rect(x + 7, y + 1, 2, 2, fire[6]);
    }
  }
  pack(
      'watch', 'Hold the road', fight,
      (x, y) => grid[y + 18][x + 14] !== '.' && x > 0 && x < 19 && y > 0 && y < 10);
}

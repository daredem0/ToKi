import {cord, dice, fabric, fire, ice, ink, moss, post, river, roof, stone, stripe, wood} from './harbour-paint.mjs';
import {barrel, ivy, lantern, net, pot, reeds, trap} from './harbour-props.mjs';
import {isHarbourWater, land, shimmer, tide} from './harbour-river.mjs';
import {beam, chimney, gable, masonry, sash, slate} from './harbour-walls.mjs';
import {pack} from './harbour.mjs';
import {Art, atlas, objects} from './pixels.mjs';
import {shape} from './prologue-brushes.mjs';
import {northSteps} from './stairs.mjs';

const paths = Array.from({length: 40}, () => Array(56).fill('.'));
function court(x, y, w, h, t = ':') {
  for (let j = y; j < y + h; j++) paths[j].fill(t, x, x + w);
}
court(25, 31, 5, 7);
court(22, 27, 11, 4);
court(11, 27, 34, 4);
court(10, 21, 6, 9);
court(10, 12, 7, 10);
court(10, 9, 9, 7);
court(14, 9, 28, 4);
court(23, 7, 10, 7);
court(26, 5, 3, 4);
court(26, 11, 3, 17, '=');
court(38, 25, 11, 6);
court(41, 15, 5, 10, '=');
court(38, 9, 10, 7, '=');
court(34, 9, 9, 4, '=');
court(39, 20, 7, 4, '=');
court(9, 24, 4, 4);
court(14, 18, 3, 3, 'x');
court(41, 26, 2, 2, 'x');
court(9, 12, 3, 4, '=');
function gate() {
  const a = new Art(48, 48);
  for (let j = 0; j < 2; j++) {
    for (let i = 0; i < 4; i++) beam(a, 1 + 6 * i + j * 24, 9, 6, 27);
    for (const y of [11, 25]) stripe(a, j * 24, y, 24, [stone[0], stone[5], stone[2], ink]);
  }
  for (const x of [0, 42]) post(a, x + 3, 36, 32, true);
  a.rect(17, 17, 15, 5, ink);
  a.rect(18, 18, 13, 2, fire[4]);
  a.oval(24, 22, 4, 5, wood[1]);
  a.oval(24, 21, 3, 4, fire[6]);
  a.rect(23, 19, 2, 5, ink);
  return a;
}
function sheet(i) {
  const a = new Art(96, 96), w = i * Math.PI / 4;
  for (let x = 0; x < 96; x++) {
    const h = 12 + Math.round(9 * Math.sin(x / 30));
    a.rect(x, h, 1, 1, wood[6]);
    if (x < 12 || x > 83) continue;
    const f = Math.sin(x * .29 + w), y = h + 2;
    const d = 23 + Math.round(3 * Math.sin(w + x * .1) + 3 * f);
    for (let j = 0; j < d; j++) {
      const value = Math.sin(x * .32 + w * (.1 + .9 * j / d) + j * .16);
      a.rect(x + Math.round(j * .2 * Math.sin(w)), y + j, 1, 1, ice[6 + Math.round(value)]);
    }
    a.rect(x + Math.round(d * .2 * Math.sin(w)), y + d, 1, 1, ice[4]);
  }
  for (const x of [12, 16, 79, 83]) a.rect(x, 8 + Math.round(9 * Math.sin(x / 30)), 2, 10, wood[5]);
  return a;
}
function pool(a, i) {
  const foam = new Art(96, 96), rand = dice(719);
  for (let j = 0; j < 55; j++) {
    const x = rand(80), y = rand(96), t = Math.sin(i * Math.PI / 4 + x);
    for (let k = 0; k < 6 + t * 5; k++)
      if (isHarbourWater(a, 271 + x + k, 298 + y)) foam.rect(x + k, y, 1, 1, river[4 + rand(4)]);
  }
  return foam;
}
export function buildStreets() {
  const a = new Art(896, 640);
  tide(a);
  land(a, paths);
  district(a);
  pack('streets', 'The uphill tide', a, (x, y) => '=:'.includes(paths[y][x]));
  const motion = {};
  for (let i = 0; i < 8; i++) {
    motion['line' + i] = sheet(i);
    motion['foam' + i] = pool(a, i);
  }
  atlas('uphill', motion, 96, 4);
  objects('highstreet', {floodgate: gate()});
}
function district(a) {
  hillside(a);
  wrongSide(a);
  wagon(a);
  bakery(a);
  arch(a);
}
function fish(a, x, y) {
  post(a, x + 16, y + 18, 47);
  stripe(a, x - 14, y - 23, 36, [wood[6], wood[3], ink]);
  for (const u of [x - 8, x + 6]) a.rect(u, y - 20, 1, 13, wood[4]);
  for (const [dy, c] of [[1, ink], [0, ice[6]]]) {
    a.oval(x, y + dy, 10, 5, c);
    shape(a, c, [[x + 5, y + dy], [x + 14, y - 6 + dy], [x + 14, y + 6 + dy]]);
  }
  a.rect(x - 6, y - 2, 2, 2, ink);
  a.line(x - 2, y - 3, x - 1, y + 3, ice[4]);
  a.line(x + 3, y, x + 6, y - 2, ice[2]);
}
function house(a, x, y, w, k) {
  const h = 35 + (k % 4) * 5, edge = y - h;
  masonry(a, x, edge, w, h);
  for (let u = x + 6; u < x + w - 5; u += 26) {
    beam(a, u, edge, 5, h);
    if (u + 25 < x + w) sash(a, u + 14, y - 19, (u + k) % 4 === 1);
  }
  const rows = 5 + k % 3;
  slate(a, x - 4, edge + 3, w + 8, rows, k % 2 ? -1 : 1);
  chimney(a, x + w - 32, edge - 5, 1 + k % 3);
  if (k % 2 === 0) {
    gable(a, x + 20, edge - 28, 16, 30);
    sash(a, x + 20, edge - 10, false);
  }
  ivy(a, x + 3, edge + 2, h - 7, k % 3 === 0);
  ivy(a, x + w - 11, edge + 1, 19);
  stripe(a, x, y, w, [stone[4], stone[2], ink]);
}
function hillside(a) {
  for (const [x, y, w, k] of [
           [18, 201, 97, 5], [49, 296, 84, 7], [20, 401, 106, 3], [21, 476, 87, 1],
           [72, 605, 125, 2], [218, 599, 78, 3], [525, 606, 103, 7], [691, 601, 102, 2],
           [777, 322, 98, 1], [785, 189, 102, 7], [506, 325, 90, 7], [284, 283, 88, 1],
           [193, 139, 105, 4], [488, 131, 84, 7], [698, 111, 113, 5], [180, 421, 147, 2],
           [493, 416, 92, 5]]) {
    house(a, x, y, w, k);
    if (k % 2) shimmer(a, x + 18, y + 4, 36);
  }
  for (const [x, y] of [
           [61, 297], [105, 409], [501, 338], [209, 581], [316, 285], [585, 331], [118, 211],
           [180, 400], [334, 425], [740, 323], [758, 269], [375, 521], [595, 361], [465, 586],
           [617, 487], [147, 506]]) {
    reeds(a, x, y);
    reeds(a, x + 8, y + 1, 10);
  }
  for (const [x, y] of [
           [149, 335], [145, 417], [151, 459], [271, 484], [383, 485], [470, 369], [414, 250],
           [510, 214], [659, 263], [731, 288], [680, 495], [452, 600]]) {
    post(a, x, y, 18, true);
  }
}
function wrongSide(a) {
  // A skewed door still in its frame. Silt is packed along the upper hinge.
  house(a, 308, 544, 83, 4);
  const x = 363, y = 541;
  for (let i = 0; i < 6; i++) beam(a, x + 4 * i, y - 37, 5, 39);
  for (const j of [9, 31]) stripe(a, x, y - j, 26, [wood[6], wood[3], ink]);
  a.oval(x + 19, y - 17, 2, 2, fire[6]);
  const rand = dice(76);
  for (let i = -5; i < 29; i++) {
    const h = 6 + rand(4);
    a.rect(x + i, y - 28, 1, h, fabric[2 + rand(2)]);
    a.rect(x + i, y - 29, 1, 2, wood[6]);
    a.rect(x + i, y - 28 + rand(h), 1, 2, fabric[5]);
  }
  for (const u of [356, 388]) beam(a, u, 496, 6, 48);
  lantern(a, 391, 512);
  shimmer(a, 378, 547, 43);
  fish(a, 361, 413);
  for (const [x, y] of [[204, 429], [327, 418], [513, 425]]) barrel(a, x, y);
  for (const x of [393, 482]) post(a, x, 594, 44, true);
  for (const x of [396, 474]) lantern(a, x, 560);
  cord(a, 297, 490, 347, 510, 8);
  cord(a, 483, 559, 564, 541, 14);
  for (let j = 0; j < 5; j++)
    stripe(a, 407 + j * 2, 575 + j * 6, 65 - j * 4, [stone[5], stone[3], stone[2], stone[1]]);
  for (let j = 0; j < 2; j++) {
    a.line(432, 580 + j * 5, 439, 583 + j * 5, 'h');
    a.line(439, 583 + j * 5, 446, 580 + j * 5, 'h');
  }
}
function wagon(a) {
  for (const y of [291, 297, 303, 309, 315])
    stripe(a, 225, y, 43, [wood[6], wood[4], wood[3], wood[1]]);
  for (const x of [229, 254]) beam(a, x, 286, 5, 30);
  for (const x of [231, 250]) a.line(x, 303, x - 9, 333, wood[5]);
  for (const x of [226, 259]) {
    a.oval(x, 311, 7, 10, ink);
    for (let i = 0; i < 8; i++)
      a.line(x, 311, x + 6 * Math.cos(i * .79), 311 + 9 * Math.sin(i * .79), wood[5]);
    a.oval(x, 311, 6, 9, wood[4], false);
    a.oval(x, 311, 2, 2, fire[6]);
  }
  trap(a, 229, 298);
  trap(a, 280, 318);
  for (let j = 0; j < 4; j++) a.rect(256 + j * 6, 315 + j * 3, 15, 1, ice[3 + j % 3]);
  fish(a, 124, 297);
  fish(a, 173, 149);
  net(a, 75, 305, 56, 41);
  cord(a, 83, 266, 141, 270, 5);
  lantern(a, 134, 314);
  lantern(a, 115, 460);
  lantern(a, 260, 214);
  for (let y = 351; y <= 392; y += 19) barrel(a, 133, y);
}
function bakery(a) {
  // A bakery oven with an arched brick mouth and a slate leaning on the sacks.
  const x = 624, y = 393;
  house(a, 590, 395, 61, 6);
  a.oval(x, y - 11, 17, 20, fabric[2]);
  a.oval(x, y - 9, 13, 16, ink);
  for (let j = 0; j < 7; j++) a.oval(x - 8 + j * 3, y - 6, 2, 4 + j % 3, fire[4 + j % 4]);
  stripe(a, x - 18, y, 40, [stone[5], stone[4], stone[2], ink]);
  for (let j = 0; j < 3; j++) {
    const u = 662 + j * 10, v = 419 + j % 2 * 4;
    a.oval(u, v, 10, 10, wood[1]);
    a.oval(u, v - 1, 9, 10, fabric[6]);
    a.rect(u - 4, v - 14, 7, 4, fabric[6]);
    a.rect(u - 3, v - 11, 7, 2, wood[3]);
    a.line(u, v + 4, u, v - 6, wood[4]);
    for (let i = 0; i < 3; i++) a.line(u - 3, v + i * 3 - 5, u, v + i * 3 - 3, wood[5]);
  }
  a.rect(670, 414, 20, 22, wood[4]);
  a.rect(672, 416, 16, 18, ink);
  for (let j = 0; j < 4; j++) a.rect(674, 419 + j * 3, 10 - j % 3 * 3, 1, ice[6]);
  lantern(a, 637, 401);
  house(a, 742, 396, 80, 2);
  lantern(a, 757, 424);
  for (let j = 0; j < 9; j++)
    stripe(a, 661 + j, 380 + j * 5, 67 - 2 * j, [wood[6], wood[4], stone[3], wood[1]]);
  for (const x of [648, 734]) slate(a, x - 12, 381, 31, 16, 0);
  for (const x of [635, 745]) chimney(a, x, 335, 2);
  slate(a, 635, 309, 22, 20, 0);
  slate(a, 735, 309, 29, 25, 0);
  for (const x of [642, 752]) chimney(a, x, 252, 2);
  slate(a, 612, 132, 147, 6);
  for (const x of [634, 735]) chimney(a, x, 140, 2);
  for (let j = 0; j < 4; j++)
    stripe(a, 686, 193 + j * 5, 25, [stone[4], stone[5], stone[4], stone[3], stone[2]]);
  stripe(a, 672, 183, 36, [fabric[5], fabric[4], ink]);
  stripe(a, 716, 183, 21, [fabric[4], fabric[3], ink]);
  for (let j = 0; j < 3; j++) a.line(705 + j, 184, 710 + j, 194, fabric[4 + j]);
  cord(a, 574, 125, 650, 118, 16);
}
function arch(a) {
  masonry(a, 333, 39, 207, 69);
  slate(a, 322, 43, 222, 7);
  for (const x of [352, 473]) chimney(a, x, 46, 3);
  for (const x of [357, 391, 486, 518]) sash(a, x, 68, x === 486);
  a.oval(440, 77, 32, 31, stone[6]);
  a.oval(440, 77, 30, 30, stone[2]);
  a.oval(440, 77, 24, 24, ink);
  a.rect(416, 74, 48, 38, ink);
  for (const u of [403, 465]) {
    beam(a, u, 46, 8, 66);
    lantern(a, u + 4, 94);
    ivy(a, u, 45, 33, true);
  }
  a.stamp(416, 80, northSteps().p);
  for (const x of [314, 570]) {
    post(a, x, 147, 50, true);
    lantern(a, x, 116);
  }
  cord(a, 310, 95, 404, 58, 8);
  for (const x of [325, 353]) {
    const y = 95 - (x - 311) * .34;
    for (let i = 0; i < 25; i++)
      a.rect(
          x + i, y - i * .37, 1, 21 + Math.sin(i * .44) * 2,
          ice[6 + Math.round(Math.sin(i * .28))]);
  }
  for (const x of [407, 473])
    for (let y = 247; y < 406; y += 39) post(a, x, y, 27, true);
  for (const u of [408, 474]) {
    lantern(a, u, 275);
    shimmer(a, u, 280, 28);
  }
}

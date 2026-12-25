// The last ferry at the hour when the old streets become visible again.
import {cord, post} from './harbour-paint.mjs';
import {pack} from './harbour.mjs';
import {Art} from './pixels.mjs';
import {clay, gradient, iron, oak, paints, reflect, roll, shape} from './prologue-brushes.mjs';

const sky = paints('0b172b 10213a 172b47 203653 294361 395776 506d8a 75798d a48784 d59978 f4bb83');
const glint = paints('643e48 985347 d78150 fbc479 ffeaa5 fff9cd');
const ink = paints('050e1b 091627 0e1e32 142940 1f3a51 284e66 536e85');
const ivory = paints('904d31 c57c46 e6ae69 f7d99b fcf1c7 fffbe1');
const letters = {
  O: [14, 17, 17, 17, 17, 17, 14],
  N: [17, 25, 25, 21, 19, 19, 17],
  E: [31, 16, 16, 30, 16, 16, 31],
  F: [31, 16, 16, 30, 16, 16, 16],
  A: [4, 10, 17, 17, 31, 17, 17],
  R: [30, 17, 17, 30, 20, 18, 17],
  S: [15, 16, 16, 14, 1, 1, 30],
  H: [17, 17, 17, 31, 17, 17, 17],
  T: [31, 4, 4, 4, 4, 4, 4],
  M: [17, 27, 21, 21, 17, 17, 17],
  D: [30, 17, 17, 17, 17, 17, 30],
  W: [17, 17, 17, 21, 21, 27, 17],
  I: [14, 4, 4, 4, 4, 4, 14],
  K: [17, 18, 20, 24, 20, 18, 17],
  L: [16, 16, 16, 16, 16, 16, 31],
};
export function word(a, text, cx, y, scale) {
  let x = cx - (text.length * 6 - 1) * scale / 2;
  for (const l of text) {
    for (const [j, bits] of (letters[l] ?? []).entries())
      for (let k = 0; k < 5; k++)
        if (bits & (16 >> k)) {
          const u = x + k * scale, v = y + j * scale;
          a.rect(u, v, scale, scale, ivory[4 - Math.floor(j / 3)]);
          if (!j || !(letters[l][j - 1] & (16 >> k))) a.rect(u, v, scale, 1, ivory[5]);
          if (j === 6 || !(letters[l][j + 1] & (16 >> k)))
            a.rect(u, v + scale - 1, scale, 1, ivory[2]);
        }
    x += scale * 6;
  }
}
function village(a) {
  const rand = roll(3471);
  gradient(a, 0, 124, sky);
  a.oval(83, 102, 19, 19, glint[4]);
  for (let i = 0; i < 91; i++) {
    const x = rand(320), y = rand(76);
    if (y < 19 || x > 151 || x < 15) a.rect(x, y, 1, 1, sky[6 + rand(4)]);
  }
  for (let i = 0; i < 55; i++) {
    const y = 70 + rand(40);
    a.rect(rand(280), y, 6 + rand(54), 1 + rand(2), sky[Math.floor(y / 13) + rand(2)]);
  }
  for (let layer = 0; layer < 3; layer++) {
    for (let x = -4; x < 325;) {
      const w = 10 + rand(26), y = 111 + 4 * layer - rand(22) + Math.max(0, 19 - Math.abs(x - 79));
      const c = layer === 0 ? sky[5] : ink[5 - 2 * layer];
      shape(a, c, [[x, y], [x + w * .57, y - 7 - rand(9)], [x + w, y], [x + w, 126], [x, 126]]);
      a.rect(x + 2, y - 9, 3, 14, c);
      for (let j = 0; j < 3; j++)
        if (!rand(3)) a.rect(x + 4 + j * 5, y + rand(4), 2, 3, glint[rand(4)]);
      x += w - 2;
    }
  }
  a.rect(125, 82, 16, 41, ink[2]);
  shape(a, ink[2], [[122, 83], [131, 58], [139, 77], [144, 83]]);
  a.rect(131, 54, 1, 15, ink[2]);
  a.rect(128, 58, 7, 1, ink[2]);
  for (const x of [128, 135]) a.rect(x, 86, 3, 6, glint[2]);
  a.rect(0, 122, 320, 5, ink[1]);
  reflect(
      a, 127, 192, ink.slice(2, 5),
      c => c === glint[4] ? glint[3] :
          ink.includes(c) ? c :
                            ink[4]);
  for (let j = 0; j < 65; j++) {
    const x = 83 + rand(13 + j * .4) - 6 - j * .2;
    if (rand(5)) a.rect(x, 127 + j, 2 + rand(18), 1, glint[rand(3) + (j < 24 ? 2 : 0)]);
  }
}
function skiff(a) {
  shape(
      a, ink[0], [[34, 136], [53, 142], [111, 141], [125, 132], [119, 146], [107, 152], [48, 152]]);
  for (let n = 0; n < 3; n++) {
    a.line(36 + n * 4, 137 + 4 * n, 56, 143 + 3 * n, oak[5 - n]);
    a.line(56, 143 + 3 * n, 107, 142 + 3 * n, oak[6 - n * 2]);
    a.line(107, 142 + 3 * n, 122 - n * 4, 135 + 6 * n, oak[4 - n]);
  }
  a.rect(62, 115, 3, 27, ink[0]);
  a.rect(96, 114, 3, 28, ink[0]);
  shape(a, ink[0], [[53, 119], [65, 111], [98, 111], [109, 119]]);
  a.line(56, 117, 107, 117, oak[4]);
  for (let j = 0; j < 3; j++) {
    const x = 69 + j * 12;
    a.rect(x, 119, 1, 6, ink[1]);
    a.oval(x, 127, 3, 5, ink[0]);
    a.rect(x - 1, 125, 3, 5, glint[j === 2 ? 2 : 4]);
  }
  a.line(81, 139, 112, 157, ink[0]);
  a.line(80, 140, 111, 158, oak[6]);
  a.line(103, 155, 113, 160, ink[0]);
  a.line(102, 155, 112, 160, ink[0]);
  for (const x of [14, 36, 151, 309]) post(a, x, 188, 30 + x % 12, true);
  cord(a, 14, 158, 36, 156, 7, 3);
  cord(a, 36, 156, 151, 162, 20, 2);
}
export function buildNightboat() {
  const a = new Art(320, 192);
  village(a);
  skiff(a);
  const title = new Art(160, 84);
  word(title, 'ONE FARE', 80, 22, 2);
  word(title, 'SHORT', 80, 42, 4);
  for (const y of [15, 77]) {
    for (const s of [-1, 1]) title.line(80 + s * 6, y, 80 + s * 39, y, ivory[2]);
    for (let j = -3; j <= 3; j++) title.rect(80 - Math.abs(j) + 3, y + j, 1, 1, ivory[3]);
    title.oval(80, y, 2, 2, ivory[4]);
  }
  for (const [x, y] of [[-1, 0], [1, 0], [0, -1], [0, 2], [0, 1]])
    a.stamp(2 + x, y, title.p.map(row => row.map(c => c === '.' ? c : iron[0])));
  a.stamp(2, 0, title.p);
  pack('nightboat', 'Lowbank at dusk', a, () => true);
}

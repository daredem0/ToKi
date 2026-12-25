// The same materials run from the sunlit branches down into the roots.
import {bloom, fern, grain, spray, tuft, vine} from './grove-plants.mjs';
import {pool} from './grove-stream.mjs';
import {paints, roll, shape} from './prologue-brushes.mjs';

export const bark = paints('071c28 142a2d 2e3430 463d30 635037 866440 aa8349 c09758 dac47b');
export const foliage = paints('07212a 0b3436 125046 246445 397d4a 5a974c 84b55a b9ce78 e6e993');
export const limestone = paints('0b202e 14303c 21414a 36555a 48765a 608675 7d9d80 a7ba8a d0d18a');
const shadow = paints('091528 0d2430 10393a 1c5250 295f51 47806c 72966a 96b577 b2c68c');
const glade = paints('22484d 2d6060 427669 629274 81ad7a a1c28a cad899 d7edb5 ebf4cc');

function curl(a, x, y, w, sign, c) {
  const high = Math.round(.6 * w);
  shape(a, c[0], [
    [x, y], [x + w * sign, y - high + 1], [x + .72 * w * sign, y + 1], [x + .4 * w * sign, y + 3]
  ]);
  a.line(x, y, x + w * sign, y - high, c[2]);
  a.line(x, y + 1, x + sign * w * .78, y - high * .67, c[1]);
  a.line(x + sign * w * .7, y - high * .6, x + sign * w * .9, y - high * .82, c[3]);
}

export function crown(a, x, y, r, tone = 0, ink = foliage) {
  const pick = roll(143 * x + y);
  for (let n = 0; n < r * 3; n++) {
    const u = pick(2 * r + 1) - r;
    const h = Math.round(Math.sqrt(r * r - u * u) * .64);
    const v = y + pick(h + 5) - h;
    const level = Math.min(5, Math.max(0, tone + Math.floor((y - v) * 4 / r) + pick(3) - 1));
    const c = ink.slice(level, level + 4);
    if (n % 4 === 0)
      curl(a, x + u, v, 4 + pick(10), pick(2) ? 1 : -1, c);
    else {
      a.oval(x + u, v, 3 + pick(6), 2 + pick(3), c[0]);
      a.oval(x + u + 1, v - 1, 2 + pick(4), 2, c[1]);
      a.rect(x + u, v - 3, 3, 1, c[2]);
      if (pick(3) === 0) a.rect(x + u + 1, v - 3, 2, 1, c[3]);
    }
  }
}

export function branch(a, points, ink = bark) {
  for (let i = 1; i < points.length; i++) {
    const [x, y, r] = points[i - 1], [u, v, w] = points[i];
    const d = Math.round(Math.hypot(u - x, v - y));
    for (let n = 0; n < d; n++) {
      const t = n / d;
      const X = Math.round(x + (u - x) * t), Y = Math.round(y + (v - y) * t);
      const size = Math.max(1, Math.round(r + (w - r) * t));
      for (let j = 0; j < size * 2; j++) {
        const slope = (j - size) / size;
        const tone = Math.floor(
            2.4 - 2.9 * slope + Math.sin(j * .77 + i + n * .22) + Math.sin(X * .1 + Y * .1));
        const color = ink[Math.max(0, Math.min(7, tone))];
        if (Math.abs(x - u) > Math.abs(y - v))
          a.rect(X, Y + j - size, 2, 2, color);
        else
          a.rect(X + j - size, Y, 2, 2, color);
      }
    }
  }
}

export function tree(a, x, y, w, h, lean = 1, ink = foliage) {
  const pick = roll(x + y);
  const twist = lean * Math.floor(w * .7);
  const b = ink === shadow ? shadow : bark;
  a.oval(x, y, Math.round(w * 1.35), 5, shadow[0]);
  branch(
      a,
      [
        [x, y, w], [x + twist, y - h * .28, w * .7], [x - twist, y - h * .66, w * .83],
        [x + twist, y - h, w * .7]
      ],
      b);
  for (const s of [-1, 1]) {
    branch(
        a,
        [
          [x, y - h * .47, w * .61], [x + s * w * 1.5, y - h * .63, w * .41],
          [x + s * w * 3, y - h * .68, w * .28], [x + s * w * 4, y - h * .94, w * .11]
        ],
        b);
    branch(
        a,
        [
          [x + twist, y - 20, w * .5], [x + s * w, y - 5, w * .38], [x + s * w * 2.7, y + 6, 3],
          [x + s * w * 3, y + 1, 1]
        ],
        b);
    for (let i = 0; i < 4; i++) {
      const u = x + s * (w + pick(2 * w)), v = y - h * .65 - pick(Math.round(h * .3));
      crown(a, u, Math.round(v), w + pick(w), i % 2, ink);
      if (i === 2) vine(a, u, v, 27 + pick(23), 5, 'CEFG');
    }
    spray(a, x, y - 5, 16, s, 'EGHI');
  }
  crown(a, x, y - h, w * 2, 1, ink);
}

function lily(a, x, y, k) {
  const pick = roll(x * 71 + y);
  for (let i = 0; i < 4; i++) {
    const u = x + pick(35) - 18, v = y + pick(10);
    a.oval(u, v + 2, 8, 3, 'A');
    a.oval(u, v, 7, 3, 'F');
    a.oval(u, v - 1, 6, 2, 'G');
    a.rect(u - 4, v - 2, 7, 1, 'H');
    a.rect(u + 2, v + 2, 4, 1, 'E');
    a.line(u, v, u + 6, v + 2, 'A');
  }
  a.oval(x, y + 2, 9, 3, 'F');
  a.oval(x, y + 1, 8, 3, 'G');
  a.stamp(
      x - 5, y - 6,
      k ? '...X...X... .X.YX.XY.X. .YXXeyeXXY. ..YzeezzY.. ...XXXXY... .....SG....' :
          '.....e..... ..e.ehe.e.. ..hfhfhhf.. ...fefef... ..hfhhhhh.. .....G.....');
}

function overflow(a) {
  pool(a, 0, 0, a.w, a.h, true);
  const pick = roll(1111);
  for (let j = 0; j < 3100; j++) {
    const x = pick(a.w), y = pick(a.h);
    const shade = Math.sin(x * .021 + y * .005) + Math.cos(y * .051 - x * .003);
    a.rect(x, y, 2 + pick(15), 1, shade < -.55 ? 'r' : shade < .5 ? 'Z' : 'T');
  }
  for (const [x, y] of [
           [87, 151], [370, 211], [550, 237], [113, 335], [538, 335], [631, 392], [752, 427],
           [876, 435], [1025, 332], [1160, 275], [1251, 181], [1306, 270], [1215, 399], [1461, 423],
           [35, 567], [280, 552], [461, 601], [616, 568], [786, 511], [954, 599], [1179, 599],
           [1273, 579], [1420, 594]]) {
    lily(a, x, y, x % 3);
    lily(a, x + 23, y + 8, true);
  }
  for (const [x, y, w, h] of [
           [209, 403, 336, 44], [496, 306, 81, 101], [564, 222, 347, 30], [881, 229, 28, 74],
           [576, 277, 309, 42]])
    pool(a, x, y, w, h);
}

function bankTrees(a) {
  for (const [x, y, w, h] of [
           [43, 177, 22, 131], [371, 291, 22, 132], [466, 334, 32, 158], [878, 164, 18, 129],
           [1092, 309, 23, 126], [1042, 413, 19, 136], [1251, 341, 20, 160], [1476, 139, 28, 156],
           [60, 402, 26, 198], [834, 469, 18, 122], [1301, 589, 21, 143], [1534, 562, 25, 203]]) {
    tree(a, x, y, w, h, -1, shadow);
  }
  for (let x = 0; x < 1536; x += 29) {
    const y = 85 + Math.round(Math.cos(x * .033) * 20);
    crown(a, x, y - 28, 34, 0, shadow);
    crown(a, x, y - 53, 31, 0, shadow);
    if (x % 2) vine(a, x, y - 24, 29, 4, 'CEFG');
    const base = 638 + Math.round(Math.sin(.023 * x) * 15);
    crown(a, x, base, 39, 0, shadow);
    crown(a, x, base + 29, 42, 1, shadow);
  }
}

function stream(a) {
  // A ribbon around the end of the island traces the turn even while the petals pause.
  const pick = roll(911);
  for (let i = 0; i < 65; i++) {
    const x = 586 + pick(275), y = 249 + pick(18);
    a.oval(x, y, 10 + pick(11), 5 + pick(7), shadow[1]);
    a.rect(x - 7, y + 5, pick(13), 1, 'Z');
    tuft(a, x, y - 3, 8 + pick(5), 'CEFG');
  }
  for (const [x, y, dir] of [
           [235, 429, 1], [298, 425, 1], [378, 430, 1], [686, 235, 1], [815, 236, 1],
           [802, 300, -1], [624, 304, -1]]) {
    for (let i = 0; i < 3; i++) {
      const u = x - i * 5 * dir;
      a.line(u - 4 * dir, y - 3, u, y, 'V');
      a.line(u - 4 * dir, y + 3, u, y, 'U');
    }
  }
  for (let j = 0; j < 5; j++) {
    const r = 19 + j * 3;
    for (let i = 0; i < 36; i++) {
      if ((j + 2 * i) % 5 < 2) continue;
      const t = i * Math.PI / 35;
      a.rect(865 + r * Math.sin(t), 266 - r * Math.cos(t), 3, 1, j === 2 ? 'U' : 'V');
    }
  }
  for (const [x, y] of [[264, 424], [376, 424], [856, 296], [664, 296]]) {
    a.oval(x, y + 12, 14, 4, 'Z');
    a.rect(x - 10, y - 10, 20, 22, 'A');
    a.rect(x - 10, y - 11, 20, 2, 'q');
    a.rect(x - 8, y + 8, 16, 6, 'M');
    for (let i = 0; i < 13; i += 3) a.rect(x - 6 + i, y + 9, 2, 5 + i % 4, 'U');
    a.rect(x - 10, y + 15, 20, 1, 'f');
  }
}

function sun(a) {
  const pick = roll(284);
  for (let y = 379; y < 416; y++) {
    const w = Math.min(162, Math.round((y - 374) * 5));
    a.rect(222 - w / 2, y, w, 1, glade[Math.min(8, Math.floor((y - 379) / 4))]);
  }
  for (const [r, ink] of [[16, 'N'], [13, 'f']]) a.oval(242, 402, r, r, ink);
  for (let i = 0; i < 8; i++) a.rect(151 + pick(109), 383 + pick(15), pick(18), 1, glade[5]);
  for (let x = 117; x < 307; x += 5) {
    const v = 419 - Math.round(3 * Math.abs(Math.sin(.076 * x)) + Math.abs(x - 228) * .37);
    tuft(a, x, v, 10, 'COOP');
    a.rect(x - 3, v + 4, 7, Math.max(0, 418 - v), glade[1]);
  }
}

export function woodland(a) {
  overflow(a);
  bankTrees(a);
  sun(a);
}

export function oldFig(a) {
  const x = 465, y = 454;
  tree(a, x, y, 38, 172, 1);
  // Twisted surface roots follow the bright side of the trunk to the water.
  for (const roots
           of [[
             [462, 287, 8], [479, 336, 13], [464, 376, 12], [477, 420, 9], [458, 449, 7],
             [428, 462, 4], [404, 471, 1]
           ],
               [
                 [474, 356, 11], [457, 387, 9], [455, 433, 11], [431, 452, 6], [393, 458, 4],
                 [367, 445, 2]
               ],
               [[445, 422, 13], [471, 456, 12], [507, 462, 7], [527, 474, 3], [545, 470, 1]],
               [[488, 427, 9], [499, 438, 6], [533, 442, 5], [547, 455, 2], [570, 446, 1]]])
    branch(a, roots);
  for (const [x, y, k] of [
           [393, 411, 21], [542, 404, 26], [474, 419, 18], [409, 376, 29], [550, 375, 19],
           [370, 370, 31]]) {
    crown(a, x, y, k, 2);
    vine(a, x, y - 2, 31, 5, 'FGHI');
  }
  for (const [x, y] of [[407, 452], [443, 438], [522, 451], [495, 457]]) {
    tuft(a, x, y, 10, 'FGHI');
    bloom(a, x + 4, y - 8);
    fern(a, x - 7, y + 3, 16, 1, 'EGHI');
  }
}

export function waterway(a) {
  stream(a);
  for (const [x, y, w, h, s] of [
           [37, 447, 17, 139, 1], [401, 89, 20, 111, -1], [656, 136, 18, 117, 1],
           [934, 427, 13, 133, -1], [1270, 486, 22, 147, 1], [1517, 340, 19, 126, -1]])
    tree(a, x, y, w, h, s);
  oldFig(a);
}


// The camera passes beneath the drooping boughs, with a clear strip under them.
export function banyan(a) {
  const pick = roll(515);
  branch(a, [[472, 452, 21], [450, 410, 26], [464, 376, 17], [489, 343, 15]]);
  branch(a, [[456, 429, 13], [430, 410, 11], [363, 396, 8], [327, 362, 3]]);
  branch(a, [[470, 429, 18], [510, 411, 11], [567, 413, 6], [590, 400, 2]]);
  branch(a, [[443, 411, 8], [461, 456, 9], [443, 468, 6], [398, 474, 4], [387, 488, 2]]);
  branch(a, [[462, 434, 8], [488, 452, 6], [520, 466, 5], [529, 481, 1]]);
  branch(a, [[475, 431, 6], [471, 463, 7], [446, 484, 4], [432, 486, 1]]);
  for (let i = 0; i < 25; i++) {
    const x = 387 + pick(144), y = 383 + pick(30);
    crown(a, x, y, 12 + pick(18), 1 + pick(3));
    if (i % 5 === 1) vine(a, x, y, 18 + pick(16), 5, 'FGHI');
  }
  for (const [x, y] of [[410, 446], [425, 457], [479, 461], [508, 453], [535, 466]]) {
    tuft(a, x, y, 12, 'EFGH');
    fern(a, x, y + 1, 10, 1, 'FGHI');
    for (let i = 0; i < 4; i++) a.oval(x + pick(12) - 6, y - pick(6), 2, 2, i % 2 ? 'Y' : 'X');
  }
}

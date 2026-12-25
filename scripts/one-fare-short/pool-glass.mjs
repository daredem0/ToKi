// Look straight into the still pool. The fracture and mullions are the first
// upstairs window seen in Lowbank, three times closer to the camera.
import {Art} from './pixels.mjs';
import {gradient, iron, ivy, oak, paints, ripples, roll, shape, smooth, wall} from './prologue-brushes.mjs';
const water =
    paints('061525 08192a 092032 0d2b3e 143c4e 195363 2b6871 367e80 539997 7cb5a4 a1c5aa');
const oilskin = paints('0b2330 15353b 344742 605536 856339 af7827 e39a27 f7ca54 ffe6a3');
const edge = [
  [109, 58], [133, 67], [154, 52], [163, 79], [196, 70], [202, 118], [181, 145], [151, 127],
  [133, 139], [109, 118], [124, 88]
];
function pane(a) {
  wall(a, 20, 7, 280, 178, 11, water.slice(0, 6));
  gradient(a, 17, 172, water.slice(2, 7).reverse());
  for (const x of [51, 257]) {
    wall(a, x, 14, 13, 160, 20, water.slice(1, 6));
    a.rect(x + 2, 15, 3, 155, water[4]);
  }
  for (const x of [63, 94, 121, 139, 166, 224, 231]) {
    const len = x % 3 === 0 ? 78 : 133;
    for (let j = 0; j < len; j++) {
      const u = x - .21 * j;
      a.rect(u, 18 + j, 2 + j * .051, 1, water[8 - Math.floor(j / 26)]);
    }
  }
  a.rect(80, 16, 160, 164, water[1]);
  a.rect(82, 16, 156, 12, water[4]);
  a.rect(84, 17, 149, 3, water[6]);
  for (let i = 0; i < 3; i++) {
    const x = 88 + i * 48;
    a.rect(x, 31, 45, 138, water[[4, 3, 4][i]]);
    a.rect(x, 31, 2, 138, water[6]);
    a.rect(x + 3, 34, 41, 131, water[[3, 4, 3][i]]);
    for (const h of [61, 67, 140, 147]) a.line(x + 3, h, x + 43, h - 24, water[5]);
    a.rect(x + 1, 36, 43, 3, water[5]);
    a.rect(x + 5, 41, 4, 9, water[6]);
    a.rect(x + 11, 41, 3, 6, water[5]);
  }
  a.rect(88, 76, 145, 5, water[1]);
  a.rect(88, 81, 145, 3, water[5]);
  shape(a, water[1], edge);
  const pick = roll(191);
  for (let i = 0; i < 27; i++) a.rect(132 + pick(44), 77 + pick(42), pick(9), 1, water[2]);
  for (let i = 0; i < edge.length; i++) {
    const [x, y] = edge[i], [u, v] = edge[(i + 1) % edge.length];
    const c = i % 3 === 0 ? 7 : i % 3 === 1 ? 6 : 5;
    a.line(x, y - 2, u, v - 2, water[c - 2]);
    a.line(x, y - 1, u, v - 1, water[c]);
  }
  for (const [x, y, u, v] of [
           [133, 67, 94, 43], [163, 79, 181, 61], [196, 70, 226, 46], [133, 139, 111, 161],
           [181, 145, 198, 168]])
    a.line(x, y, u, v, water[6]);
  // Cold shafts and threads of silt across the outer panes.
  for (const x of [107, 207, 213, 225]) {
    for (let j = 0; j < 93; j++) {
      const u = Math.round(x - j * .14);
      for (let k = 0; k < 4; k++) {
        const ink = water.indexOf(a.p[19 + j][u + k]);
        a.rect(u + k, 19 + j, 1, 1, water[Math.min(10, ink + 1)]);
      }
    }
  }
  for (let i = 0; i < 65; i++)
    a.rect(74 + pick(170), 19 + pick(152), 1 + pick(3), 1, water[4 + pick(3)]);
  a.rect(73, 169, 174, 6, water[1]);
  a.rect(75, 169, 171, 2, water[5]);
  for (const [x, h] of [[73, 87], [83, 35], [223, 33], [239, 78], [247, 89]])
    ivy(a, x, 16, h, water.slice(1, 9));
}

const inPool = (x, y) => (x / 109) ** 2 + (y / 85) ** 2 <= 1;

function rim(a) {
  const ring = new Art(a.w, a.h);
  const pick = roll(285);
  wall(ring, 0, 0, a.w, a.h, 18, iron.slice(0, 5));
  for (const [w, h, c] of [
           [143, 113, iron[0]], [141, 112, oak[6]], [138, 109, oak[3]], [137, 108, iron[4]],
           [135, 106, iron[2]], [131, 103, iron[5]], [130, 102, iron[4]], [119, 92, iron[1]],
           [117, 91, iron[6]], [115, 90, iron[2]], [114, 89, water[0]]])
    ring.oval(160, 96, w, h, c);
  for (let n = 0; n < 36; n++) {
    const t = n * Math.PI / 18;
    const x = 160 + 125 * Math.cos(t), y = 96 + 97 * Math.sin(t);
    const u = t + .084;
    ring.line(
        160 + 131 * Math.cos(u), 96 + 103 * Math.sin(u), 160 + 119 * Math.cos(u),
        96 + 92 * Math.sin(u), iron[1]);
    ring.oval(x, y, 4, 4, iron[1]);
    ring.oval(x, y - 1, 3, 3, oak[4]);
    ring.rect(x - 1, y - 3, 3, 1, oak[6]);
  }
  for (const s of [-1, 1]) {
    for (let i = 0; i < 60; i++) {
      const u = 160 + s * (110 + pick(50)), v = pick(192);
      ring.rect(u, v, pick(8), 1, iron[2]);
      ring.rect(u, v, 1, 1, iron[5]);
    }
    for (let j = 0; j < 7; j++) {
      const u = 160 + s * (108 + 7 * j), v = s < 0 ? 7 * j : 149 + 7 * j;
      ring.oval(u, v, 9, 13, iron[0], false);
      ring.oval(u, v, 8, 12, iron[5], false);
      ring.oval(u, v, 7, 11, iron[3], false);
      ring.oval(u, v, 6, 10, iron[1], false);
    }
  }
  for (let y = 0; y < a.h; y++)
    for (let x = 0; x < a.w; x++) {
      if (!inPool(x - 160, y - 96)) a.p[y][x] = ring.p[y][x];
    }
}
export function casement() {
  const a = new Art(320, 192);
  a.rect(0, 0, 320, 192, iron[0]);
  pane(a);
  rim(a);
  return a;
}
function hood(t) {
  const a = new Art(62, 64);

  const c = i => i === 6 ? 'y' : oilskin[i];
  const curl = Math.round(3 * Math.sin(t * .047));
  for (const [s, k] of [[-1, 1], [1, -1]]) {
    const u = 31 + s * 9, v = 42;
    for (let i = 0; i < 3; i++) {
      a.line(u + i, v, u + i + curl + 4 * k, v + 8, c(6 - i));
      a.line(u + i + curl + 4 * k, v + 8, u + i - 7 * k, v + 14 + curl, c(5 - i));
      a.line(u + i - 7 * k, v + 14 + curl, u + i - 10 * k, v + 13 + curl, c(6 - i));
    }
  }
  shape(a, c(1), [
    [6, 26], [14, 12], [27, 2], [36, 4], [49, 19], [58, 30], [54, 41], [43, 49], [33, 45], [20, 49],
    [8, 43]
  ]);
  shape(
      a, c(5),
      [[8, 28], [16, 12], [28, 4], [36, 6], [51, 23], [56, 32], [50, 41], [19, 47], [10, 42]]);
  shape(a, c(6), [[8, 30], [17, 12], [27, 4], [36, 7], [49, 27], [45, 31], [12, 37]]);
  shape(a, c(7), [[10, 24], [19, 10], [28, 4], [23, 11], [18, 26], [11, 29]]);
  shape(a, c(4), [[34, 5], [42, 13], [54, 28], [53, 33], [47, 34], [41, 22]]);
  shape(a, c(2), [[11, 32], [19, 30], [48, 30], [53, 34], [45, 42], [34, 44], [22, 44], [14, 39]]);
  shape(a, c(0), [[16, 32], [49, 33], [42, 41], [22, 41]]);
  a.line(10, 30, 31, 27, c(8));
  a.line(30, 27, 51, 29, c(7));
  a.line(13, 31, 46, 30, c(6));
  a.line(24, 7, 30, 5, c(8));
  a.line(16, 24, 22, 15, c(8));
  a.line(21, 27, 27, 22, c(7));
  a.line(41, 36, 39, 42, c(3));
  a.line(14, 39, 20, 44, c(6));
  for (const x of [20, 41]) a.oval(x, 43, 1, 1, c(8));
  return a;
}

export function beneath(a, t) {
  const pick = roll(244);
  const rise = smooth((t - 6) / 104);
  const x = 47 + Math.round(2 * Math.sin(t * .022)), y = 61 - Math.round(13 * rise);
  if (t > 6) {
    const lining = hood(t);
    for (let j = 0; j < lining.h; j++) {
      const w = Math.round(1.7 * Math.sin(t * .055 + .113 * j));
      // A slanting shaft of light finds the tip first, then the ties.
      const stripe = lining.p[j].map((ink, i) => {
        if (ink === '.') return '.';
        const power = smooth((t - 25 - j * .61 - i * .31) / 47);
        if (power === 1) return ink;
        const level = ink === 'y' ? 6 : oilskin.indexOf(ink);
        return power < .1 ? water[1 + Math.floor(level * .25)] :
                            oilskin[Math.max(0, level - Math.ceil((1 - power) * 4))];
      });
      a.stamp(x + w, y + j, [stripe]);
    }
  }
  // The last ripples clear the yellow, then stay out of its way.
  ripples(a, t, [7, 4, 145, 145], water.slice(4, 7), 14);
  const waves = 1 - smooth(t / 95);
  for (let i = 0; i < 56; i++) {
    const u = pick(124), v = 9 + pick(132);
    if (waves > 0)
      a.rect(
          u + 7 * Math.sin(t * .042), v, Math.floor(waves * (2 + pick(25))), 1, water[3 + pick(3)]);
  }
  const motes = roll(583);
  for (let i = 0; i < 35; i++) {
    const u = motes(151), v = (motes(157) - t * (.09 + .12 * (i % 3)) + 162) % 161;
    if (u > 50 && u < 103 && v > 53 && v < 96) continue;
    const x = u + 3 * Math.sin(t * .019 + i);
    if (i % 5 === 0) a.oval(x, v, 2, 2, water[6], false);
    a.rect(x, v - 1, 1, 1, water[6 + i % 4]);
  }

  for (let j = 0; j < a.h; j++)
    for (let i = 0; i < a.w; i++)
      if (!inPool(i - 80, j - 80)) a.p[j][i] = '.';
}

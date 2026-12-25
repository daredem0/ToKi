import {Art, objects} from './pixels.mjs';
import {cord, fabric, fire, ice, ink, plank, post, stone, stripe, wood} from './harbour-paint.mjs';

function ladder(down) {
  const a = new Art(48, 64);
  const top = down ? 0 : 52;
  for (const x of [6, 39]) {
    a.rect(x - 1, top, 5, 64 - top, ink);
    a.rect(x, top, 3, 64 - top, wood[5]);
    a.rect(x + 2, top, 1, 64 - top, wood[3]);
  }
  for (let y = top + 1; y < 62; y += down ? 7 : 4) {
    stripe(a, 6, y, 36, [plank[7], wood[4], wood[2], ink]);
    for (const x of [7, 40]) a.rect(x, y, 2, 2, plank[1]);
  }
  for (const x of [4, 44]) {
    post(a, x, 63, 23, true);
    if (!down) cord(a, x - 3, 42, x + 3, 45, 10, 7);
  }
  if (!down) stripe(a, 4, 53, 40, [ink, fire[6], fire[4], ink]);
  return a;
}

function yard(open) {
  const a = new Art(48, 48);
  for (const x of [4, 44]) post(a, x, 37, 34, true);
  if (!open) {
    for (let i = 9; i < 44; i += 6) {
      a.rect(i, 11, 5, 24, ink);
      a.rect(i, 12, 4, 19, wood[3]);
      a.rect(i, 12, 1, 19, wood[5]);
      a.rect(i + 1, 11, 3, 1, wood[6]);
    }
    for (const y of [16, 25]) stripe(a, 3, y, 42, [wood[5], wood[3], ink]);
    stripe(a, 3, 18, 42, [fire[6], fire[5], wood[3], ink]);
    a.rect(22, 16, 4, 9, ink);
    a.rect(23, 18, 2, 4, fire[6]);
  }
  return a;
}

function fold(closed) {
  const a = new Art(48, 16);
  const w = closed ? 18 : 32, x = closed ? 14 : 6;
  for (const y of closed ? [2, 6] : [5]) {
    stripe(a, x, y, w, [ink, 'e', 'c', stone[6], ink]);
    a.rect(x + 2, y + 1, 1, 2, fabric[4]);
    a.rect(x + 5, y + 1, 1, 2, fabric[4]);
  }
  return a;
}

function wayBack() {
  const a = new Art(32, 32);
  post(a, 16, 31, 27, true);
  a.rect(2, 5, 28, 16, ink);
  for (const y of [6, 12]) stripe(a, 3, y, 26, [wood[5], wood[3], wood[3], wood[3], wood[3], wood[2]]);
  for (const x of [10, 16, 22]) {
    a.rect(x - 1, 9, 3, 5, fire[6]);
    a.rect(x - 2, 9, 5, 1, wood[7]);
  }
  for (let i = 0; i <= 4; i++) {
    a.rect(8 + i, 13 + i, 2, 2, ice[7]);
    a.rect(16 + i, 17 - i, 2, 2, ice[7]);
  }
  return a;
}

function mask() {
  const a = new Art(16, 16);
  a.oval(8, 8, 7, 7, ink);
  a.oval(8, 8, 6, 6, stone[6], false);
  a.oval(8, 8, 4, 2, fabric[4]);
  a.rect(6, 8, 5, 1, fire[7]);
  return a;
}

export function washDetails() {
  objects('washworks', {
    streets: wayBack(),
    eye: mask(),
    up: ladder(false),
    down: ladder(true),
    fence: yard(false),
    unbarred: yard(true),
    linen_flat: fold(false),
    linen_folded: fold(true),
  });
}

// Centres of spouts in the old gallery, outer cistern and entrance. Each
// small pool starts below its bronze mouth and stops before the coping.
export const spouts = [
  ...[295, 347, 399, 451, 503, 555, 607].map(x => [x, 256, 12]),
  ...[289, 341, 393, 445].map(x => [x, 429, 17]),
  [67, 292, 25], [119, 292, 25], [67, 413, 25], [119, 413, 25],
  [518, 603, 22], [570, 603, 22],
];
export const ripples = [
  [179, 218], [281, 288], [371, 294], [532, 294], [570, 302],
  [594, 406], [694, 466], [781, 448], [111, 561], [315, 462],
  [279, 619], [422, 504], [584, 542], [770, 502], [768, 174],
  [866, 397], [121, 534], [511, 501], [578, 493], [380, 613],
  [289, 613], [905, 404], [932, 164], [811, 475], [549, 386],
];

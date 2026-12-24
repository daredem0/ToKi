import {cord, dice, fabric, fire, ink, moss, plank, post, print, stone, stripe, wood} from './harbour-paint.mjs';

export function ivy(a, x, y, length, flowers = false) {
  const roll = dice(x * 13 + y);
  for (let i = 0; i < length; i++) {
    x += roll(3) - 1;
    const s = i % 2 ? -1 : 1;
    const left = x + s * (1 + roll(3));
    a.rect(x, y + i, 1, 2, moss[1]);
    a.rect(left - 2, y + i - 1, 5, 4, moss[1]);
    a.rect(left - 1, y + i, 3, 2, moss[2 + roll(3)]);
    a.rect(left - 1, y + i, 2, 1, moss[4 + roll(3)]);
    if (flowers && !roll(9)) {
      print(a, left, y + i - 3, '.77. 7577 .76.', moss);
      a.rect(left, y + i - 2, 1, 1, 'e');
    }
    i += roll(3);
  }
}

export function reeds(a, x, y, h = 16) {
  const roll = dice(x * 19 + y);
  a.oval(x, y, 10, 2, moss[0]);
  for (let i = 0; i < 17; i++) {
    const u = x + roll(10) - 5, v = u + roll(10) - 5, b = y - 4 - roll(h);
    a.line(u, y, v, b, moss[1 + roll(2)]);
    a.line(u - 1, y - 2, v - 1, b, moss[3 + roll(3)]);
    if (!roll(6)) {
      a.rect(v - 1, b - 3, 2, 4, wood[5]);
      a.rect(v - 1, b - 3, 1, 3, wood[7]);
    }
  }
}

export function flowers(a, x, y, radius) {
  const roll = dice(x + y * 8);
  for (let j = 0; j < radius; j++) {
    const u = x + roll(2 * radius) - radius, v = y - roll(radius);
    a.line(u, v, x + Math.floor((u - x) / 2), y, moss[3]);
    a.rect(u - 2, v + 1, 6, 3, moss[2]);
    a.rect(u, v + 1, 3, 1, moss[4]);
    if (j % 4) {
      print(a, u, v, '.67. 7577 .56.', moss);
      a.rect(u + 1, v, 1, 1, 'e');
    }
  }
}

export function barrel(a, x, y) {
  a.oval(x, y, 10, 3, ink);
  for (let j = 0; j < 19; j++) {
    const half = j < 3 || j > 15 ? 7 : 8;
    a.rect(x - half, y - j, 2 * half + 1, 1, wood[0]);
    for (let i = -half + 1; i < half; i++)
      a.rect(x + i, y - j, 1, 1, wood[i % 4 === 2 ? 2 : i === -5 ? 5 : i < 2 ? 4 : 3]);
    if ([3, 7, 14].includes(j))
      stripe(a, x - half + 1, y - j - 1, 2 * half - 1, [plank[1], plank[5], plank[0]]);
  }
  a.oval(x, y - 18, 7, 2, wood[6]);
  a.oval(x, y - 18, 6, 1, wood[2]);
  a.rect(x - 5, y - 18, 7, 1, wood[3]);
}

export function trap(a, x, y) {
  // A bent willow cage with a dark funnel mouth.
  a.oval(x + 11, y, 13, 3, ink);
  for (let j = 0; j < 14; j++) {
    const k = Math.round(Math.sqrt(64 - Math.max(0, j - 5) ** 2));
    a.rect(x + 8 - k, y - j, 8 + 2 * k, 1, wood[0]);
    if (j % 4 === 0) a.rect(x + 8 - k, y - j, 8 + 2 * k, 1, wood[3]);
    for (const i of [8 - k, 16 - k, 20 - k, 23 - k, 15 + k]) {
      a.rect(x + i, y - j, 1, 1, wood[j > 9 ? 6 : 4]);
    }
    if (j % 3 === 1) a.rect(x + 6 - k, y - j, 8 + k, 1, wood[5]);
  }
  a.oval(x + 16, y - 6, 4, 4, wood[5], false);
  a.oval(x + 16, y - 6, 3, 3, wood[0]);
}

export function lantern(a, x, y) {
  print(a, x - 5, y - 10, `
    ....000....
    ...06030...
    ...00000...
    .000545000.
    00344444300
    06000000030
    .045676540.
    .025676520.
    .055777550.
    .045777540.
    .055777550.
    .025676520.
    .045666540.
    .000000000.
    ..0444320..
    ...00000...`, fire);
  a.rect(x - 2, y - 3, 1, 6, wood[3]);
  a.rect(x + 2, y - 3, 1, 6, wood[3]);
}

export function lanternPost(a, x, y, s, h = 42) {
  post(a, x + s * 16, y + h, h + 22, true);
  a.line(x, y - 17, x + s * 15, y - 17, wood[1]);
  a.line(x, y - 18, x + s * 15, y - 18, wood[5]);
  a.line(x + s * 7, y - 17, x + s * 15, y - 8, wood[3]);
  a.rect(x - 1, y - 17, 3, 11, ink);
  a.rect(x, y - 17, 1, 10, wood[6]);
  lantern(a, x, y);
}

export function net(a, x, y, w, h) {
  for (let i = 0; i < w; i++) {
    const t = i / w;
    const g = 4 * t * (1 - t);
    for (let j = Math.round(g * 8); j <= h + g * 14; j++) {
      if ((i + j) % 8 && (i - j) % 8) continue;
      const d = j < h ? 4 : 3;
      a.rect(x + i, y + j + 1, 1, 1, wood[1]);
      a.rect(x + i, y + j, 1, 1, wood[d + (i % 4 ? 0 : 1)]);
    }
  }
  cord(a, x, y, x + w, y, 8, 6);
  cord(a, x, y + h, x + w, y + h, 14, 5);
  for (let i = 0; i <= w; i += 7) {
    const v = y + 32 * (i / w) * (1 - i / w);
    a.rect(x + i - 1, v - 2, 3, 5, fabric[2]);
    a.rect(x + i - 1, v - 2, 2, 3, fabric[6]);
  }
}

export function pot(a, x, y) {
  a.oval(x, y, 8, 2, stone[1]);
  print(a, x - 6, y - 17, `
    .00000000000.
    .06543333220.
    .06000000020.
    .05665444330.
    .00033333000.
    ..045433320..
    .04554333320.
    0456543333220
    0456543333220
    0455543333220
    0455433333220
    0445433333220
    .04443333220.
    .04443333220.
    .03333332220.
    ..033333220..
    ..044443320..
    ..000000000..`, fabric);
}

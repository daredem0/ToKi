import {dice, fabric, fire, ice, ink, moss, plank, print, roof, stone, stripe, wood} from './harbour-paint.mjs';

export function masonry(a, x, y, w, h, tone = stone) {
  const roll = dice(91 * x + y);
  a.rect(x, y, w, h, tone[1]);
  for (let j = 0; j < h; j += 6) {
    for (let i = 0; i < w;) {
      const n = Math.min(w - i, (i ? 7 : 3) + roll(10));
      const d = 2 + roll(3), k = Math.min(h - j, 5);
      if (n > 1) a.rect(i + x, y + j, n - 1, k, tone[d]);
      if (n >= 5) {
        a.rect(i + x + 1, y + j, n - 3, 1, tone[d + 1]);
        a.rect(i + x, y + j + k - 1, 3, 1, tone[d - 1]);
        if (k > 3) a.rect(i + x + n - 4, y + j + 2, 2, 1, tone[d - 1]);
      }
      i += n;
    }
  }
}

export function beam(a, x, y, w, h, colors = wood) {
  const roll = dice(x + y + h);
  a.rect(x, y, w, h, colors[0]);
  a.rect(x + 1, y, w - 2, h, colors[3]);
  a.rect(x + 1, y, 1, h, colors[5]);
  for (let i = 0; i < w; i++)
    a.rect(x + 2 + roll(w - 3), y + roll(h / 2), 1, 2 + roll(h / 3), colors[1 + roll(4)]);
  for (const n of [y + 3, y + h - 5]) {
    a.rect(x, n, w, 2, plank[1]);
    a.rect(x, n, w - 2, 1, plank[4]);
    a.rect(x + 1, n, 1, 1, plank[7]);
  }
}

export function sash(a, x, y, lit = true, cold = false) {
  const roll = dice(x * 91 + y);
  const c = cold ? ice : fire;
  a.rect(x - 10, y - 11, 20, 23, ink);
  a.rect(x - 9, y - 10, 18, 19, wood[5]);
  a.rect(x - 8, y - 10, 16, 20, wood[2]);
  for (let i = -7; i <= 3; i += 5) {
    for (let j = -8; j <= 4; j += 6) {
      const col = lit ? c : ice;
      const base = (lit ? 4 : 0) + roll(2);
      a.rect(x + i, y + j, 4, 5, col[base]);
      a.rect(x + i + 1, y + j + 1, 2 + roll(2), 3, col[base + 1]);
      a.rect(x + i + 2, y + j + 1, 1, 1 + roll(2), col[base + 2]);
      if (!roll(3)) a.rect(x + i, y + j + 3, 1, 2, col[Math.max(0, base - 1)]);
    }
  }
  for (const i of [-3, 2]) a.rect(x + i, y - 9, 1, 18, lit ? wood[3] : ink);
  stripe(a, x - 11, y + 9, 22, [stone[6], stone[4], stone[2], stone[0]]);
  a.rect(x - 8, y + 9, 10, 1, lit ? c[6] : stone[4]);
}

export function threshold(a, x, y) {
  a.rect(x - 14, y - 33, 28, 33, ink);
  a.rect(x - 12, y - 30, 24, 30, fire[4]);
  for (let j = 0; j < 5; j++) a.rect(x - 10 + j, y - 26 + j, 21 - j * 2, 27 - j, fire[4 + Math.floor(j / 2)]);
  for (let i = -9; i <= 9; i += 6) a.rect(x + i, y - 30, 1, 6, wood[2]);
  // The door has been left ajar.
  for (let i = 0; i < 13; i++) {
    const gap = Math.floor(i / 4);
    a.rect(x - 10 + i, y - 23 + gap, 1, 23 - gap, wood[[1, 4, 3, 3][i % 4]]);
    for (const j of [-20, -6]) a.rect(x - 10 + i, y + j + gap, 1, 2, wood[2]);
  }
  a.rect(x + 2, y - 20, 2, 21, wood[6]);
  a.rect(x - 2, y - 12, 3, 3, wood[1]);
  a.rect(x - 2, y - 12, 2, 2, fire[6]);
  for (const u of [x - 15, x + 11]) beam(a, u, y - 32, 5, 33);
  stripe(a, x - 17, y - 34, 34, [wood[5], wood[3], wood[2], wood[0]]);
  stripe(a, x - 16, y, 32, [wood[6], wood[3], wood[1], ink]);
  a.rect(x + 2, y, 8, 1, fire[6]);
  for (const [j, dx, w] of [[4, 4, 9], [6, 2, 5], [7, 9, 3], [11, 7, 5], [15, 2, 4]])
    a.rect(x + dx, y + j, w, 1, wood[5]);
}

export function slate(a, left, bottom, width, rows, lean = 1) {
  const roll = dice(left + bottom);
  for (let j = 0; j < rows; j++) {
    const y = bottom - j * 5, x = left + lean * j * 2;
    a.rect(x, y - 5, width, 6, ink);
    for (let i = 1; i < width - 3;) {
      const w = Math.min(width - i - 1, i < 2 && j % 2 ? 5 : 8 + roll(4));
      const k = 2 + roll(3);
      for (let d = 0; d < 5; d++)
        a.rect(x + i + Math.floor(d / 3) * lean, y - d - 1, w - 1, 1, roof[k]);
      a.rect(x + i + 1, y - 1, w - 2, 1, roof[k + 1]);
      a.rect(x + i + 1, y - 3, 2, 2, roof[k + 1]);
      if (!roll(4)) a.rect(x + i + 2, y - 1, 2, 1, roof[6]);
      if (!roll(5)) {
        a.rect(x + i, y - 2, 3, 2, moss[3]);
        a.rect(x + i, y - 2, 2, 1, moss[5]);
      }
      i += w;
    }
  }
  const ridge = left + lean * (rows - 1) * 2;
  stripe(a, ridge, bottom - rows * 5 - 2, width, [ink, roof[6], roof[4], roof[1]]);
  stripe(a, left, bottom + 1, width, [wood[4], wood[2], wood[0]]);
}

export function gable(a, x, y, half, peak) {
  for (let j = 0; j <= peak; j++) {
    const w = Math.floor(j * half / peak);
    a.rect(x - w, y + j, w * 2 + 1, 1, wood[j % 5 === 0 ? 1 : 3]);
    a.rect(x - w - 1, y + j, 4, 1, wood[1]);
    for (const s of [-1, 1]) {
      const edge = x + s * (w + 2);
      a.rect(edge - 5, y + j, 11, 1, ink);
      a.rect(edge - 4, y + j, 7, 1, roof[j % 6 === 0 ? 2 : 4]);
      a.rect(edge - 2, y + j, 2, 1, roof[j % 6 === 0 ? 4 : 6]);
      a.rect(edge + s * 3, y + j, 1, 1, wood[4]);
    }
  }
  stripe(a, x - half + 3, y + peak, 2 * half - 6, [wood[5], wood[2], wood[1]]);
}

export function chimney(a, x, y, count) {
  const w = count * 8 + 4;
  a.rect(x, y - 17, w + 2, 19, ink);
  masonry(a, x + 1, y - 16, w, 16);
  stripe(a, x - 1, y - 21, w + 4, [ink, stone[6], stone[4], stone[3], stone[1], ink]);
  for (let i = 0; i < count; i++) {
    print(a, x + 3 + i * 8, y - 32 + i % 2, `
        .000000.
        05666430
        03000020
        04555320
        .053320.
        .053320.
        .053320.
        .043320.
        .043320.
        .043320.
        .043320.
        .022220.`, fabric);
  }
}

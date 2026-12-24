import {palette} from './pixels.mjs';

// Reserve a private range so that the wider cinematic palettes cannot overwrite Kit's.
let next = 0xe100;
export function paints(hex) {
  return hex.trim().split(/\s+/).map(color => {
    const key = String.fromCharCode(next++);
    palette[key] = color;
    return key;
  });
}
export const iron = paints('0b1725 122134 1a3043 263c51 344b62 495c72 627488 8897a3 aab5b9');
export const tide = paints('0a1a2a 0f293c 14394d 1b4659 255563 316977 40828a 559698 80b5b4 b5d8c8');
export const oak = paints('101624 211e28 342832 51363a 704744 885a4c a9775e d9a371 f7d29b');
export const leaf = paints('0d222a 163640 205150 337065 59906e 84ac79 bad486');
export const clay = paints('161928 31202e 522c33 79403b 9e5447 c26c51 e6925f ffc08b ffdeac');

export const unit = n => Math.max(0, Math.min(1, n));
export const smooth = n => unit(n) ** 2 * (3 - 2 * unit(n));
export function roll(seed) {
  return n => {
    seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
    return Math.floor(n * seed / 4294967296);
  };
}
export function shape(a, ink, points) {
  const ys = points.map(p => p[1]);
  for (let y = Math.ceil(Math.min(...ys)); y < Math.max(...ys); y++) {
    const edges = [];
    points.forEach(([x, v], i) => {
      const [x2, v2] = points[(i + 1) % points.length];
      if ((v <= y) !== (v2 <= y)) edges.push(x + (x2 - x) * (y - v) / (v2 - v));
    });
    edges.sort((a, b) => a - b);
    for (let i = 0; i < edges.length; i += 2)
      a.rect(Math.round(edges[i]), y, Math.round(edges[i + 1]) - Math.round(edges[i]), 1, ink);
  }
}
export function gradient(a, y, bottom, colors) {
  const pick = roll(595);
  for (let j = y; j < bottom; j++) {
    const u = colors.length * (j - y) / (bottom - y);
    for (let x = 0; x < a.w;) {
      const size = pick(22) + 1;
      const i = Math.floor(u + .01 * pick(45) - .22);
      a.rect(x, j, size, 1, colors[Math.max(0, Math.min(i, colors.length - 1))]);
      x += size;
    }
  }
}

export function wall(a, x, y, w, h, height, colors) {
  const pick = roll(x * 199 + y);
  a.rect(x, y, w, h, colors[0]);
  for (let j = 0; j < h; j += height) {
    for (let i = 0; i < w;) {
      const size = Math.min(w - i, (i ? height : 3) + pick(Math.ceil(height * 1.8)));
      const row = Math.min(height - 1, h - j);
      const tone = 1 + pick(colors.length - 3);
      a.rect(x + i, y + j, size - 1, row, colors[tone]);
      a.rect(x + i + 1, y + j, size - 2, 1, colors[tone + 1]);
      a.rect(x + i, y + j + 1, 1, pick(row - 1), colors[tone + 1]);
      for (let k = 0; k < size / 4; k++)
        a.rect(x + i + pick(size), y + j + pick(row), 1 + pick(3), 1, colors[tone + pick(3) - 1]);
      i += size;
    }
  }
}

export function ivy(a, x, y, length, colors = leaf) {
  const pick = roll(x * 285 + y);
  let u = x;
  for (let j = 0; j < length; j++) {
    u += pick(3) - 1;
    a.rect(u, y + j, 1, 1, colors[2]);
    if (pick(4)) continue;
    const side = pick(2) ? 1 : -1;
    const v = u + side * (1 + pick(4));
    const level = Math.min(colors.length - 2, pick(3) + (j < length / 3 ? 2 : 1));
    a.line(u, y + j, v, y + j - 1, colors[level]);
    a.oval(v, y + j + 1, 1 + pick(2), 1, colors[level - 1]);
    a.rect(v, y + j, 2, 1, colors[level + 1]);
    a.rect(v - 1, y + j + 1, 2, 2, colors[level]);
  }
}

// Broken horizontal strips mirror a vertical slice of the scene into a current.
export function reflect(a, y, bottom, colors, shade, skew = 0) {
  const pick = roll(y * 135);
  for (let j = y; j < bottom; j++) {
    const d = j - y;
    const spread = 1 + Math.floor(d / 9);
    const shift = Math.round(d * skew + Math.sin(d / 3) * spread * .5);
    for (let i = 0; i < a.w;) {
      const len = 1 + pick(8 + spread);
      const from = i + shift + pick(2 * spread + 1) - spread;
      const ink = a.p[Math.max(0, y - 1 - d)]?.[from];
      const mirrored = ink && shade(ink);
      a.rect(i, j, len, 1, mirrored && pick(5) ? mirrored : colors[pick(colors.length)]);
      i += len;
    }
  }
}

export function ripples(a, t, [x, y, width, height], colors, count) {
  const pick = roll(x + 141 * y);
  for (let i = 0; i < count; i++) {
    const u = x + pick(width), v = y + pick(height);
    const stretch = Math.sin(i * 5 + t * (.02 + .01 * (i % 5)));
    const k = Math.round((2 + pick(15)) * stretch);
    if (k > 0) a.rect(u - k / 3, v + stretch, k, 1, colors[i % colors.length]);
  }
}

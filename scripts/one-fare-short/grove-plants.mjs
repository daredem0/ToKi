import {Art, atlas} from './pixels.mjs';

export function grain(x, y) {
  let h = Math.imul(x, 1597334677) ^ Math.imul(y, 3812015801);
  h = Math.imul(h ^ (h >>> 16), 2246822507);
  return ((h ^ (h >>> 13)) >>> 0) / 4294967296;
}
export function tuft(a, x, y, r, colors = 'CEFG') {
  for (let j = 0; j < r * 3; j++) {
    const u = Math.round(grain(x + j, y) * 2 * r - r);
    const v = Math.floor(grain(y + j, x) * r * .9 - Math.sqrt(r * r - u * u) * .58);
    const ink = colors[Math.min(3, Math.max(0, Math.floor(1.7 - v * 4 / r + grain(j, x + y))))];
    const w = 2 + Math.floor(grain(x - j, y) * 4);
    a.rect(x + u, y + v, w, 2, ink);
    a.rect(x + u + 1, y + v - 1, w - 1, 2, ink);
    if (j % 2) a.rect(x + u + 1, y + v + 2, 1, 1, ink);
  }
}
export function spray(a, x, y, length, sign = 1, ink = 'FGHI', lean = 0) {
  const curve = t => [x + sign * t * length + lean * t * t, y - length * (1.9 * t - 1.6 * t * t)];
  const [tip, high] = curve(1);
  for (let i = 1; i <= length; i++) {
    const t = i / length, [u, v] = curve(t);
    const [last, prev] = curve(t - 1 / length);
    a.line(last, prev, u, v, ink[2]);
    if (i < 3 || i % 3) continue;
    const reach = length * .32 * Math.sin(Math.PI * t) + 1;
    for (const s of [-1, 1]) {
      const tx = u + sign * reach * (s < 0 ? .65 : .27), ty = v + reach * (s < 0 ? -.8 : 1);
      a.line(u, v, tx, ty, ink[0]);
      a.line(u, v - 1, tx, ty - 1, ink[s < 0 ? 2 : 1]);
      a.line(u + sign, v - 1, tx, ty - 1, ink[s < 0 ? 3 : 2]);
    }
  }
  a.line(tip, high, tip + sign * 2, high + 1, ink[2]);
}
export function fern(a, x, y, length, lean = 0, ink = 'EFGH') {
  for (const sign of [-1, 1]) {
    spray(a, x, y, length * .68 | 0, sign, ink, lean * .65);
    spray(a, x, y, length, sign, ink, lean);
  }
  a.stamp(x - 2, y - 9, '..I.. .IH.. .H.GI .GHG. .GFG. ..G.. ..E.. ..E.. ..C..');
}
export function bloom(a, x, y) {
  a.stamp(x - 3, y - 5, '....Y.. .X.XX.. .XYX..Y YXzXXY. .YXXY.. ..SY... ..HGI.. ...F...');
}
export function vine(a, x, y, height, drift, ink = 'CGHI') {
  let last = x;
  for (let j = 0; j < height; j++) {
    const t = j / height;
    const u = x + Math.round(1.4 * Math.sin(j / 6) + drift * t * t);
    a.line(last, y + j - 1, u, y + j, ink[0]);
    if (j % 5 === 1) {
      const s = j % 2 ? 1 : -1;
      a.line(u, y + j, u + s * 3, y + j + 4, ink[0]);
      a.line(u + s, y + j, u + s * 3, y + j + 3, ink[1]);
      a.line(u + s * 2, y + j, u + s * 3, y + j + 2, ink[2]);
      a.rect(u + s * 2, y + j, 1, 1, ink[3]);
    }
    last = u;
  }
}
export function buildPlants() {
  const frames = {};
  // The stem and vine attachment stay fixed across all eight poses.
  for (const [i, lean] of [-3, -2, 0, 2, 3, 2, 0, -2].entries()) {
    const a = new Art(64, 64);
    fern(a, 32, 55, 26, lean);
    fern(a, 26, 58, 14, lean * .65, 'CGHI');
    bloom(a, 38 + Math.round(lean / 2), 48);
    frames['fern' + i] = a;
    const b = new Art(64, 64);
    vine(b, 16, 1, 37, lean, 'CFGH');
    vine(b, 25, 0, 58, lean * 2);
    vine(b, 37, 2, 26, lean, 'CGHI');
    vine(b, 50, 0, 43, lean * 1.6, 'CFGH');
    frames['vine' + i] = b;
  }
  atlas('canopy', frames, 64, 4);
}

import {bloom, fern, grain, spray, tuft, vine} from './grove-plants.mjs';
import {pool} from './grove-stream.mjs';
import {Art} from './pixels.mjs';

function distance(a) {
  // The gaps between arches share one horizon of flooded ruins.
  a.rect(0, 0, a.w, 110, 'Q');
  for (let x = 0; x < a.w; x++) {
    const y = 30 + Math.round(7 * Math.sin(x * .044) + 3 * Math.cos(x * .17));
    a.rect(x, 0, 1, y, 'U');
    a.rect(x, y + 14, 1, 62, 'P');
  }
  {
    const x = 117;
    a.oval(x, 48, 17, 17, 'N');
    a.oval(x, 48, 13, 13, 'f');
    for (let i = 0; i < 5; i++)
      a.rect(x - 31 + Math.floor(grain(i, x) * 45), 50 + i * 3, 26, 1, 'Q');
  }
  for (const x of [280, 340, 468, 562, 691]) {
    for (let i = 0; i < 10; i++) {
      const left = x + i * 6 - 30;
      const y = 43 + Math.round(.025 * (left - x) ** 2 + grain(x, i) * 5);
      a.rect(left, y, 9, 38, 'P');
      tuft(a, left, y, 8, 'PPQQ');
    }
  }
  for (let x = 0; x < a.w; x += 8) {
    const y = 65 + Math.round(6 * Math.sin(x * .12) + grain(x, 7) * 7);
    a.rect(x, y, 8, 90 - y, 'O');
    tuft(a, x, y, 10, 'OOPP');
  }
  for (let i = 0; i < 15; i++) {
    const x = i * 54 + 23, y = Math.round(41 + grain(i, 4) * 26);
    a.rect(x, y, 12, 70, 'O');
    for (let k = 0; k < 6; k++) a.rect(x + k, y - k * 2, 12 - k * 2, 12, 'O');
    a.rect(x + 3, y + 1, 2, 17, 'Z');
    a.rect(x + 8, y + 1, 1, 17, 'Z');
    a.rect(x - 2, y + 22, 16, 2, 'O');
  }
  for (let x = 0; x < a.w; x += 14) tuft(a, x, 81, 12, 'ZOOO');
  pool(a, 0, 83, a.w, 64);
}
function pillar(a, x, y, h) {
  a.rect(x - 10, y, 21, h, 'A');
  for (let i = 0; i < h - 8; i += 9) {
    const shift = i % 2;
    a.rect(x - 8 + shift, y + i, 16, 8, 'b');
    a.rect(x - 8 + shift, y + i, 3, 7, 'O');
    a.rect(x - 4 + shift, y + i, 3, 7, 'd');
    a.rect(x + 5, y + i, 3, 8, 's');
  }
  for (const v of [y - 4, y + 1, y + h - 10, y + h - 4]) {
    a.rect(x - 13, v, 27, 6, 'n');
    a.rect(x - 12, v, 25, 4, 'a');
    a.rect(x - 12, v, 21, 1, 'l');
    a.rect(x - 11, v + 1, 6, 2, 'O');
    a.rect(x + 5, v + 1, 5, 3, 'b');
  }
  for (const j of [3, 11, 14]) tuft(a, x - 9 + j, y - 4, 6, 'EFGH');
  vine(a, x + 8, y, Math.round(h * .58), -2, 'CEFG');
}
function arch(a, cx, top, r, ground) {
  const cy = top + r;
  for (let j = 0; j < 21; j++) {
    const t = (j + .5) * Math.PI / 21;
    for (let s = 0; s < 11; s++) {
      const d = r - s, x = cx + Math.cos(t) * d, y = cy - Math.sin(t) * d;
      const w = Math.sin(t) * d * .071, h = Math.cos(t) * d * .071;
      a.line(
          x - w, y - h, x + w, y + h,
          s === 0    ? 'l' :
              s >= 8 ? 's' :
              s < 3  ? 'O' :
              j % 3  ? 'a' :
                       'b');
    }
  }
  pillar(a, cx - r + 5, cy - 1, ground - cy + 1);
  pillar(a, cx + r - 5, cy - 1, ground - cy + 1);
  for (let i = -1; i < 2; i++) tuft(a, cx + i * 16, top + 2 + 4 * Math.abs(i), 12, 'FGHI');
  vine(a, cx - 17, top + 5, 17, 1);
}
function trunk(a, x, end, width, lean) {
  for (let y = 0; y < end; y++) {
    const u = x + Math.sin(y * .048) * 5 + lean * (1 - y / end);
    const half = width * (.9 + .8 * (y / end) ** 6);
    a.rect(u - half, y, half * 2, 1, 'A');
    for (let i = 0; i < 8; i++) {
      const k = i * 1.35 + Math.sin(y * .1 + i) * 1.1;
      a.rect(
          u - half + k * half * .14, y, half * .17, 1, ['E', 'C', 'o', 'S', 'k', 'A', 'n', 'A'][i]);
    }
  }
  for (const sign of [-1, 1]) {
    for (let j = 0; j < 6; j++) {
      a.line(
          x, end - 26 + j, x + sign * width * 1.5, end - 8 + j,
          j === 0     ? 'p' :
              j === 1 ? 'o' :
                        'A');
      a.line(
          x + sign * width * 1.5, end - 8 + j, x + sign * width * 2.7, end + j,
          j === 0 ? 'o' : 'A');
    }
    fern(a, x + sign * width, end, 17, 0, 'CEFG');
  }
}
function sill(a, x, y, w) {
  a.rect(x, y, w, 8, 'A');
  for (let j = 0; j < w; j += 10) {
    a.rect(x + j, y, 9, 5, 'O');
    a.rect(x + j, y, 8, 1, 'h');
    a.rect(x + j + 1, y + 3, 7, 3, 'Z');
  }
}
function brook(a) {
  // Water falls through the first arch, slips behind the fig and doubles back.
  pool(a, 61, 73, 149, 35);
  pool(a, 198, 83, 54, 49);
  pool(a, 250, 69, 147, 23);
  pool(a, 375, 85, 27, 37);
  pool(a, 259, 99, 142, 27);
  sill(a, 68, 104, 140);
  sill(a, 257, 123, 140);
  sill(a, 260, 90, 110);
  for (let i = 0; i < 11; i++) tuft(a, 260 + i * 10, 93, 4, 'CEFG');
  for (const [x, y, dir] of [
           [115, 86, 1], [158, 86, 1], [203, 94, 1], [273, 81, 1], [327, 81, 1], [362, 81, 1],
           [387, 111, -1], [325, 111, -1], [268, 111, -1]]) {
    for (const j of [-3, 2]) {
      a.line(x - 6 * dir, y + j - 2, x - 3 * dir, y + j, 'M');
      a.line(x - 5 * dir, y + j + 2, x - 3 * dir, y + j, 'U');
    }
    a.line(x - 3 * dir, y - 3, x + dir, y, 'h');
    a.line(x - 3 * dir, y + 3, x + dir, y, 'f');
  }
  // White water wraps the far end of the little island.
  for (let i = 0; i < 4; i++) {
    const r = 10 + i * 2;
    for (let j = 0; j < 20; j++) {
      const t = Math.PI * (j / 19 - .5);
      if ((j + 2 * i) % 7 < 2) continue;
      a.rect(374 + r * Math.cos(t), 95 + r * Math.sin(t), 2, 1, i % 2 ? 'M' : 'V');
    }
  }
  a.stamp(383, 91, 'h.....h .h...h. ..h.h.. ...f... ....... h.....h .h...h. ..h.h.. ...f...');
  for (const [x, y] of [[134, 82], [183, 90], [361, 92], [286, 104]]) {
    a.oval(x, y + 12, 14, 3, 'Z');
    a.rect(x - 10, y - 9, 20, 20, 'A');
    a.rect(x - 9, y - 9, 18, 18, 'O');
    a.rect(x - 10, y - 11, 20, 2, 'q');
    a.rect(x - 8, y + 9, 16, 6, 'M');
    for (let i = 0; i < 12; i += 3) a.rect(x - 6 + i, y + 9, 2, 5 + i % 4, 'U');
    a.rect(x - 10, y + 15, 20, 1, 'f');
  }
}
export function courtyard(a) {
  distance(a);
  arch(a, 96, 7, 49, 88);
  arch(a, 312, 4, 60, 78);
  arch(a, 507, 0, 86, 126);
  arch(a, 688, 11, 61, 122);
  for (let x = 0; x < a.w; x += 13) {
    const high = 53 + Math.round(12 * Math.cos(x * .082));
    if (x > 150 && x < 250 || x > 395 && x < 423 || x > 598 && x < 621) {
      a.rect(x, high, 14, 78, 'C');
      tuft(a, x, high, 14, 'EFGH');
    }
  }
  pool(a, 0, 116, a.w, 108, true);
  brook(a);
  for (const [x, y, w, lean] of [
           [23, 128, 24, 16], [224, 133, 19, 23], [412, 119, 10, -8], [609, 125, 17, -22],
           [754, 139, 17, -16]]) {
    trunk(a, x, y, w, lean);
    for (const sign of [-1, 1]) {
      spray(a, x, y - 64, 27, sign, 'EFGH');
      spray(a, x, y - 63, 18, sign, 'FGHI');
    }
  }
  for (const x of [443, 506, 575, 727]) {
    for (let i = 0; i < 4; i++) tuft(a, x - 24 + i * 15, 110, 16, 'CEFG');
  }
  for (let x = 0; x < a.w; x += 7) {
    const v = 17 + Math.round(Math.cos(x * .051) * 7 + grain(x, 1) * 7);
    const shade = x < 65 || Math.abs(x - 226) < 44 || Math.abs(x - 410) < 39 ||
        Math.abs(x - 616) < 45 || x > 720;
    if (shade) tuft(a, x, v + 12, 22, 'ACEF');
    tuft(a, x, v - 18, 23, 'iACE');
    if (shade && x % 3 === 0) vine(a, x, v, 19 + Math.round(grain(x, 2) * 16), 3, 'CEFG');
  }
}
export function path(a, x, y, left, above, below) {
  const u = x * 16, v = y * 16, k = grain(x, y);
  a.rect(u, v, 16, 16, 's');
  for (const j of [0, 8]) {
    const shade = grain(x * 3, y + j);
    a.rect(u, v + j, 16, 7, shade > .6 ? 'a' : 'b');
    a.rect(u, v + j, 13 + Math.floor(k * 3), 1, shade > .72 ? 'l' : 'd');
    const split = j ? 8 : 0;
    a.rect(u + split, v + j, 1, 8, 's');
    if (shade < .25) a.stamp(u + 2, v + j + 2, '....s.... ...s..... .s..b.... .sb......');
    if (shade > .75) a.stamp(u + 10, v + j + 2, '.o..p. ooop.. ooo... .o....');
  }
  if (above) {
    a.rect(u, v, 16, 2, 'o');
    a.rect(u, v, 14, 1, 'q');
    a.rect(u + 1, v + 2, 11, 2, 'p');
    if (k > .3) tuft(a, u + 6, v + 1, 5, 'EFGH');
  }
  if (below) {
    a.rect(u, v + 14, 16, 2, 'n');
    a.rect(u + 1, v + 13, 14, 1, 'l');
    a.rect(u, v + 16, 16, 7, 'A');
    a.rect(u + 1, v + 16, 14, 4, 's');
    if (k < .55) vine(a, u + 2, v + 15, 10, 1, 'CEFG');
  }
  if (left) a.rect(u, v, 2, 16, 'o');
}
function lily(a, x, y, r) {
  a.oval(x, y + 2, r + 1, 3, 'A');
  a.oval(x, y, r, 3, 'F');
  a.rect(x - 4, y - 2, 7, 1, 'H');
  a.rect(x - 1, y - 3, 3, 1, 'G');
  a.stamp(x, y, '...CCCCC ..CCC... .A......');
}
export function verge(a) {
  for (const [x, y] of [
           [13, 156], [79, 191], [201, 188], [438, 206], [651, 127], [676, 188], [714, 210]]) {
    lily(a, x - 9, y + 3, 7);
    lily(a, x + 8, y + 7, 6);
    lily(a, x, y, 10);
    a.stamp(
        x - 5, y - 7,
        '...X.Y.X... Y..X.z.X..Y .XXzzezXXX. .YXXeeeXXY. ..YXzzzXY.. ...YXXXYY.. .....SY....');
  }
  for (const [x, y] of [
           [49, 110], [177, 111], [218, 142], [246, 142], [304, 128], [419, 126], [603, 128],
           [733, 128]]) {
    fern(a, x, y, 13, 0, 'EGHI');
    bloom(a, x + 6, y - 9);
  }
  for (let x = 3; x < a.w; x += 11) {
    const y = 214 + Math.round(Math.sin(x * .042) * 6);
    tuft(a, x, y - 3, 13, 'ACEF');
    tuft(a, x, y + 5, 16, 'iACE');
    if (x % 4 === 0) fern(a, x, y + 2, 17, 1, 'ACEF');
  }
}
function root(a, base, lean, bark) {
  for (let x = 0; x < a.w; x++) {
    const y = base + Math.round(lean * Math.sin(.126 * x + base * .2) + Math.cos(.29 * x));
    for (const [j, color] of [...bark].entries()) a.rect(x, y + j, 1, 1, color);
    if (grain(x, base) > .65) a.rect(x, y + 3, 2, 1, 'K');
    if (grain(x, base + 5) > .74) a.rect(x, y + 1, 2, 1, 'H');
  }
}
export function roots() {
  // Cut the woven bridge into the same four sections as the rising water.
  const a = new Art(64, 32);
  a.rect(0, 4, 64, 23, 'A');
  root(a, 2, 1, 'AGqGpKkA');
  root(a, 8, 2, 'AqJpKKSkA');
  root(a, 17, -4, 'ACoJBKKSkA');
  root(a, 14, 4, 'AoJpJKSkkA');
  root(a, 22, -1, 'AHqGpKoECA');
  for (const [x, y] of [[6, 6], [24, 5], [42, 8], [54, 4], [12, 27], [31, 26], [50, 28]]) {
    tuft(a, x, y, 5, 'EFGH');
    a.stamp(x - 2, y - 4, 'h..G.. .H..H. ..G..I ...FHG ...G..');
  }
  for (const x of [6, 33, 57]) a.stamp(x - 2, 14, '..m.. .hfh. mfefm .hfh. ..m..');
  const pieces = {};
  for (let i = 0; i < 4; i++) {
    const section = new Art(16, 32);
    section.stamp(-16 * i, 0, a.p);
    pieces['root' + i] = section;
  }
  return pieces;
}

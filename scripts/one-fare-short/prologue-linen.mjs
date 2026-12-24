import {clay, gradient, iron, ivy, oak, paints, reflect, ripples, roll, shape, smooth, wall} from './prologue-brushes.mjs';

const sky = paints('334456 43556b 56647a 717483 8a8186 a38d8b c89d8d e8ae8a f8ca98');
const far = paints('34465b 3f5266 526273 676f7c 847f82 998887 b09388');
const slate =
    paints('0b172a 122035 1a2941 263654 334465 425677 526582 65758e 828ea1 adb0b4 d8b79c');
const rock = paints('171b2c 29283a 333349 46475a 57596a 756e78 9a8480 c79987 eeb99a');
const cloth = paints('34334a 5f5d6e 797987 9c949a bfb2ad e4d0b8 f9e6ca fff9e1');
const moss = paints('122133 253842 3c5350 5b715c 849060 b5aa70');
const sea = paints('142b41 1b3851 28455b 335064 456175 5a7786 818b91 a99993 d6aa8e f4ba8a');

function town(a) {
  gradient(a, 0, 76, sky);
  const pick = roll(1675);
  for (const [x, y, w] of [[45, 28, 62], [94, 8, 41], [224, 17, 47], [187, 29, 21]]) {
    a.oval(x, y, w, 2, sky[2]);
    for (let i = 0; i < 17; i++) {
      const u = x - w + pick(2 * w);
      a.oval(u, y - 2, 4 + pick(w / 3), 1 + pick(6), sky[1]);
      a.rect(u, y + 2 + pick(2), 3 + pick(12), 1, sky[4]);
    }
  }
  for (let d = 0; d < 3; d++) {
    for (let x = 0; x < 340;) {
      const w = 7 + pick(16), y = 52 + d * 11 + pick(12) - Math.floor(Math.abs(160 - x) / 8);
      const ink = far[4 - d * 2];
      a.rect(x, y, w, 92 - y, ink);
      shape(a, ink, [[x - 3, y], [x + w / 3, y - w * .6], [x + w + 3, y]]);
      if (pick(4)) a.rect(x + w - 5, y - 8 - pick(10), 3, 17, ink);
      if (d === 2) a.rect(x + 2, y + 2, 2, 3, far[3]);
      x += w;
    }
  }
  a.rect(191, 23, 12, 59, far[2]);
  shape(a, far[2], [[187, 24], [195, 4], [206, 24]]);
  for (const x of [193, 196, 199]) a.rect(x, 26, 2, 6, sky[3]);
  a.rect(195, 0, 1, 8, far[2]);
  a.rect(193, 2, 6, 1, far[2]);
  for (let i = 0; i < 22; i++) a.rect(32 + pick(234), 60 + pick(22), 6 + pick(31), 1, far[pick(3)]);
}

function drowned(a) {
  reflect(a, 85, 170, sea.slice(3, 6), ink => {
    const tone = sky.indexOf(ink);
    return tone >= 0 ? sea[5 + Math.floor(tone / 2)] : sea[Math.max(1, far.indexOf(ink) + 1)];
  });
  const pick = roll(55);
  for (let i = 0; i < 90; i++) {
    const r = pick(72);
    a.rect(181 + pick(r + 8) - r / 2, 85 + r, 1 + pick(13), 1, sea[4 + pick(5)]);
  }
  for (const [x, y, w] of [[88, 98, 24], [197, 92, 26], [121, 119, 18]]) {
    a.rect(x, y - 14, w, 14, slate[2]);
    shape(a, slate[1], [[x - 3, y - 11], [x + w / 2, y - 27], [x + w + 3, y - 11]]);
    a.rect(x + 4, y - 8, 3, 5, sky[5]);
    a.rect(x + 10, y - 8, 3, 5, sky[5]);
    a.rect(x + w - 4, y - 25, 4, 17, rock[2]);
    a.rect(x + w - 5, y - 24, 5, 1, rock[6]);
    for (let i = 0; i < 28; i++)
      a.rect(x + pick(w + 4) - 3, y + pick(13), pick(10), 1, sea[pick(3)]);
    a.rect(x + 2, y + 2, w - 5, 1, sea[6]);
  }
}

// Overlap courses of wet slate. The gutter has torn free on the right roof.
function roof(a, x, y, direction, width, rows) {
  const pick = roll(x + 177);
  const tile = 14, descent = 8;
  const dx = (u, n) => direction * (u + n * 5);
  for (let j = 0; j < rows; j++) {
    for (let i = -10; i < width; i += tile) {
      const u = x + dx(i + 6 * (j % 2), j), v = y + j * descent;
      const tone = 2 + pick(4);
      const broken = direction < 0 && j === 4 && i === 4;
      for (let h = 0; h <= descent; h++) {
        const base = u + direction * Math.floor(h * .65);
        const w = tile - (broken ? h : 0);
        const left = direction > 0 ? base : base - w;
        a.rect(left, v + h, w, 1, slate[0]);
        a.rect(left + 1, v + h, w - 2, 1, slate[h === 0 ? 1 : tone]);
        if (h > 1) a.rect(left + 1, v + h, 1, 1, slate[tone + 1]);
        if (h === descent - 1) a.rect(left + 2, v + h, w - pick(6) - 2, 1, slate[tone + 2]);
        if (pick(5) === 0) a.rect(left + pick(w - 3), v + h, pick(4), 1, slate[tone + pick(4) - 1]);
      }
    }
  }
  for (let j = 0; j < rows * descent; j++) {
    const u = x + direction * (width + Math.floor(j * .625));
    const left = direction > 0 ? u : u - 16;
    a.rect(left, y + j, 17, 1, slate[0]);
    a.rect(left + 4, y + j, 9, 1, slate[4]);
    a.rect(left + 10, y + j, 3, 1, slate[6]);
    if (j % 9 === 1) a.rect(left + 2, y + j, 13, 1, slate[8]);
    if (j % 9 === 0) a.rect(left, y + j, 16, 1, slate[1]);
  }
}

function pot(a, x, y, h) {
  const pick = roll(x);
  for (let j = 0; j < h; j++) {
    const r = j < 5 || j >= h - 4 ? 7 : j < 10 || j === h - 5 ? 6 : 5;
    const level = j === 6 || j === 10 ? -2 : j === 1 || j === h - 4 ? 1 : 0;
    a.rect(x - r, y + j, 2 * r + 1, 1, clay[0]);
    a.rect(x - r + 1, y + j, r * 2 - 1, 1, clay[3 + level]);
    a.rect(x - r + 2, y + j, r + 1, 1, clay[5 + level]);
    a.rect(x - r + 2, y + j, 2, 1, clay[6 + level]);
    a.rect(x - r + 1, y + j, 1, 1, clay[7 + level]);
    if (!pick(4)) a.rect(x - 2, y + j, 1 + pick(2), 1 + pick(2), clay[4 + level]);
  }
  a.oval(x, y + h, 7, 2, clay[2]);
  a.oval(x, y + h - 1, 7, 1, clay[4]);
  a.oval(x, y, 7, 3, clay[0]);
  a.oval(x, y, 7, 2, clay[7]);
  a.oval(x, y, 5, 1, clay[1]);
  a.rect(x - 5, y - 1, 11, 2, clay[1]);
  a.rect(x - 5, y - 2, 6, 1, clay[8]);
}

function stack(a, x, y, pipes) {
  const width = 8 + 16 * pipes.length;
  a.rect(x - 2, y, width + 5, 90, rock[0]);
  wall(a, x, y, width, 87, 8, rock.slice(0, 6));
  a.rect(x + width - 9, y, 9, 84, rock[2]);
  for (let j = 0; j < 9; j++) a.rect(x + width - 9, y + j * 8 + 5, 9, 1, rock[0]);
  a.rect(x - 5, y - 4, width + 9, 13, rock[0]);
  a.rect(x - 4, y - 5, width + 7, 9, rock[4]);
  a.rect(x - 4, y - 5, width + 7, 4, rock[7]);
  a.rect(x - 4, y - 2, width + 7, 1, rock[8]);
  for (let j = 0; j < pipes.length; j++) {
    const left = x + j * 16;
    a.rect(left + 3, y - 3, 12, 2, rock[4]);
    a.rect(left + 1, y - 2, 1, 6, rock[1]);
    a.rect(left + 2, y - 1, 2, 4, rock[6]);
    a.rect(left + 3, y + 8, 1, 41, rock[3]);
    pot(a, left + 10, y - 4 - pipes[j], pipes[j]);
  }
  for (const n of [4, 7, 13, 19]) ivy(a, x + width - n, y + 4, 10 + n, moss);
}

function skyline(a) {
  town(a);
  drowned(a);
  roof(a, -26, 49, 1, 71, 13);
  roof(a, 336, 46, -1, 46, 14);
  stack(a, 25, 81, [25, 28, 23]);
  stack(a, 227, 56, [26, 24, 32, 23]);
  roof(a, -35, 129, 1, 155, 6);
  roof(a, 350, 108, -1, 99, 10);
  const pick = roll(155);
  for (let i = 0; i < 98; i++) {
    const x = pick(320), y = pick(164);
    if (!slate.slice(2, 8).includes(a.p[y][x])) continue;
    const c = pick(2) ? slate : moss;
    a.rect(x - 1, y + 1, pick(5), 1, c[3]);
    a.rect(x, y, 1 + pick(3), 1, c[5]);
    a.rect(x + 2, y - 1, 1, 1, c.at(-1));
  }
  for (const [x, y] of [
           [6, 73], [12, 144], [48, 129], [69, 131], [304, 108], [283, 108], [277, 59]]) {
    for (let i = 0; i < 4; i++) ivy(a, x + pick(12), y, pick(21), moss);
  }
  for (const [x, y] of [[29, 98], [37, 115], [242, 64], [256, 91]]) {
    a.rect(x, y, 10, 1, rock[6]);
    a.rect(x + 2, y + 1, 4, 2, rock[5]);
  }
  // A snapped gutter hangs out from the unlit house.
  a.line(217, 134, 212, 151, iron[2]);
  a.line(221, 130, 216, 152, iron[0]);
  a.line(215, 149, 183, 142, iron[0]);
  a.line(214, 148, 183, 141, iron[6]);
  a.line(186, 144, 189, 154, iron[2]);
  for (const [x, y] of [[70, 64], [237, 36]]) {
    for (let j = 0; j < 3; j++) {
      a.rect(x - 6, y + j * 3 - 3, 15, 3, oak[2]);
      a.rect(x - 6, y + j * 3 - 3, 13, 1, oak[7]);
      for (let i = 0; i < 3; i++)
        a.line(x - 4 + i * 4, y + j * 3 - 3, x - 3 + i * 4, y + j * 3 - 2, oak[5]);
    }
  }
}

function lineAndSheet(a, t) {
  const taut = smooth((t - 95) / 31) * (1 - smooth((t - 126) / 74));
  const sway = Math.sin(t * .038);
  const slack = (1 - taut) * (19 + 3 * sway);
  const left = 76, width = 154;
  for (let i = 0; i <= width; i++) {
    const u = i / width;
    const x = left + i, y = 65 - 28 * u + slack * Math.sin(Math.PI * u);
    a.rect(x, y, 1, 3, oak[2]);
    a.rect(x, y, 1, 1, oak[i % 4 === 1 ? 6 : 8]);
    if (i < 29 || i > 126) continue;
    const v = (i - 29) / 97;
    const flutter = Math.sin(v * 16 - t * .1) + Math.cos(v * 34 - t * .13) * .6;
    const sag = Math.sin(v * Math.PI) * slack;
    const length = Math.round(30 + sag * .82 + flutter * (1 - taut) * 2);
    const pin = Math.min(v, 1 - v);
    for (let j = 0; j < length; j++) {
      const s = j / length;
      const pull = s * (5 + sway * 5 + taut * 14);
      const d = Math.round(x + pull);
      // Two narrow folds fan out from each knot. The centre catches the light.
      const fan = Math.atan2(s + .08, 3 * pin + .01);
      const gathers = (Math.sin(fan * 14 + flutter * .6) + .42 * Math.cos(fan * 23)) *
          smooth(1 - pin * 2.4) * (1.7 - taut);
      const shade =
          Math.sin(6 * s + 3 * v + .45 * flutter) * .65 + Math.sin(v * 18 + s + sway) * .38;
      const tone = Math.max(2, Math.min(7, 5 + Math.round(gathers + shade - .25 * s + .7 * taut)));
      const ink = j === length - 1 ? 2 : j === length - 3 ? 6 : j < 2 ? 7 : tone;
      a.rect(d, y + j, 2, 1, cloth[ink]);
      if (i === 29 || i === 126) a.rect(d, y + j, 1, 1, cloth[2]);
    }
    if (i === 30 || i === 125) {
      const side = i < 90 ? -1 : 1;
      const corner = y + 6 + 4 * Math.sin(sway * 3 + side);
      shape(
          a, cloth[4],
          [[x, y - 1], [x + 8 * side, corner], [x + 5 * side, corner + 3], [x, y + 2]]);
      a.line(x, y - 1, x + 7 * side, corner, cloth[7]);
      a.line(x - 1, y - 1, x + side * 4, y - 5, cloth[7]);
      a.oval(x, y, 4, 3, cloth[4]);
      a.oval(x, y - 1, 3, 2, cloth[7]);
      a.line(x, y, x + 5, y + 8, cloth[3]);
      a.line(x + 1, y, x + 6, y + 8, cloth[6]);
    }
  }
}

// Original seven-pixel lettering, drawn into the set to keep the printed caption
// stable for every window scale. Text equivalent in Cinematics.md.
const letters = {
  L: [24, 8, 8, 8, 8, 9, 31],
  o: [0, 0, 14, 17, 17, 17, 14],
  w: [0, 0, 17, 17, 21, 21, 10],
  b: [24, 8, 14, 9, 9, 9, 30],
  a: [0, 0, 14, 1, 15, 17, 15],
  n: [0, 0, 22, 25, 17, 17, 17],
  k: [16, 16, 18, 20, 24, 20, 18],
  '·': [0, 0, 0, 4, 0, 0, 0],
  A: [4, 10, 10, 17, 31, 17, 17],
  y: [0, 0, 17, 17, 15, 1, 14],
  e: [0, 0, 14, 17, 31, 16, 15],
  r: [0, 0, 22, 25, 16, 16, 16],
  f: [3, 4, 15, 4, 4, 4, 14],
  t: [0, 8, 30, 8, 8, 9, 6],
  h: [16, 16, 22, 25, 17, 17, 17],
  l: [12, 4, 4, 4, 4, 4, 14],
  d: [1, 1, 15, 17, 17, 17, 15]
};

function caption(a) {
  a.rect(0, 165, 320, 27, iron[0]);
  a.rect(0, 166, 320, 1, iron[3]);
  a.rect(152, 166, 16, 1, oak[6]);
  let x = 73;
  for (const letter of 'Lowbank · A year after the flood') {
    if (letter !== ' ') {
      letters[letter].forEach((row, j) => {
        for (let i = 0; i < 5; i++)
          if ((16 >> i) & row) a.rect(x + i, 175 + j, 1, 1, letter === '·' ? oak[7] : cloth[7]);
      });
    }
    x += letter === ' ' || letter === 'l' ? 4 : 6;
  }
}

export function rooftops(a, animate) {
  skyline(a);
  caption(a);
  animate('linen', [64, 8, 176], 3, 3, lineAndSheet);
  animate('foam', [91, 4, 160], 6, 1, (f, t) => {
    ripples(f, t, [133, 95, 74, 62], sea.slice(3, 7), 96);
    ripples(f, t, [166, 88, 18, 70], sea.slice(7, 10), 23);
    ripples(f, t, [113, 120, 25, 10], sea.slice(5, 8), 13);
    for (let y = 85; y < 165; y++)
      for (let x = 106; x < 223; x++)
        if (!sea.includes(a.p[y][x])) f.p[y][x] = '.';
    for (const [v, h] of [[0, 0], [9, 5], [21, 3]]) {
      const x = 95 + t * .36 + v, y = 38 + h - t * .085 + 3 * Math.sin(t * .04 + v);
      const flap = Math.round(2 * Math.sin(.19 * t + h));
      f.line(x - 3, y + flap, x, y, far[0]);
      f.line(x, y, x + 2, y + flap, far[0]);
    }
  });
}

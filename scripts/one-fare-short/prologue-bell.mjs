import {gradient, iron, ivy, leaf, oak, paints, reflect, ripples, roll, shape, smooth, tide, wall} from './prologue-brushes.mjs';

const masonry = paints('0a1121 151b2d 222941 303750 454c61 626978 8c8a8b b2a69a ccac8a');
const bronze = paints('081725 192635 35363e 614741 936049 bb7d52 e3af6a ffd68c fff2bb');
const patina = paints('12242d 213a41 325155 3d6966 56877a 76a283 9eb88c c9c38b');
const mist = paints('47677a 4f7182 587c8a 698b95 89a6a4');
const crossing = paints('143a4b 1a505f 226961 368576 5eaa87 86cca1 a9e8bc d2f9ce ffffd9');

function pillars(a, x, y, w, h, levels, dir) {
  const pick = roll(73 + x);
  a.rect(x, y, w, h, levels[0]);
  for (let j = 0; j < h - 4; j += 12) {
    const row = Math.min(11, h - j - 1);
    const offset = pick(2);
    for (let i = 0; i < w; i++) {
      const u = dir === 1 ? i : w - 1 - i;
      const tone = u === 0 || u === w - 1      ? 0 :
          u === 2                              ? 5 :
          u < 5                                ? 4 :
          u === 6 || (u >= w - 4 && u < w - 1) ? 1 :
          u < 9 + offset                       ? 2 :
          u === 10                             ? 4 :
                                                 3;
      a.rect(x + i, y + j, 1, row, levels[tone]);
    }
    a.rect(x + 2, y + j, w - 5, 1, levels[4]);
    for (let k = 0; k < w / 3; k++) {
      const u = x + 3 + pick(w - 8), v = y + j + pick(row - 2);
      a.rect(u, v, 1 + pick(4), 1 + pick(2), levels[1 + pick(4)]);
    }
  }
  for (const v of [y - 6, y + 1, y + h - 13, y + h - 5]) {
    const overhang = v === y + 1 || v === y + h - 13 ? 3 : 6;
    a.rect(x - overhang, v, w + 2 * overhang, 7, levels[0]);
    a.rect(x - overhang + 1, v + 1, w + 2 * overhang - 2, 4, levels[3]);
    a.rect(x - overhang + 1, v + 1, w + 2 * overhang - 2, 1, levels[5]);
    a.rect(x + (dir === 1 ? 0 : w - 3), v + 1, 4, 4, levels[5]);
    a.rect(x + 8, v + 2, 6, 3, levels[2]);
  }
}

function abbey(a) {
  gradient(a, 0, 98, [...masonry.slice(3, 5), ...mist, 'Q']);
  const pick = roll(150);
  for (let i = 0; i < 115; i++)
    a.rect(41 + pick(229), 26 + pick(57), 1, 1 + pick(2), mist[pick(5)]);
  for (let i = 0; i < 9; i++) {
    const x = 33 + i * 32;
    const y = 52 + pick(14);
    a.oval(x, y, 18, 19, iron[4]);
    a.rect(x - 18, y, 37, 45, iron[4]);
    a.oval(x, y, 12, 14, mist[1]);
    a.rect(x - 12, y, 25, 45, mist[1]);
    a.rect(x - 19, y - 10, 7, 42, iron[3]);
    a.rect(x + 13, y - 13, 7, 47, iron[3]);
    a.rect(x - 9, y - 1, 2, 31, mist[2]);
    a.rect(x + 7, y + 7, 4, 18, mist[2]);
  }
  for (const x of [70, 249]) {
    const height = x === 70 ? 72 : 54;
    wall(a, x - 14, 88 - height, 24, height + 5, 7, masonry.slice(1, 6));
    a.rect(x - 11, 76 - height, 5, 15, iron[3]);
    a.rect(x + 1, 80 - height, 9, 12, iron[4]);
  }
  a.rect(0, 88, 320, 24, iron[3]);
  a.rect(0, 99, 320, 13, tide[2]);
  a.rect(48, 89, 226, 2, iron[4]);
  for (let i = 0; i < 29; i++)
    a.rect(pick(250) + 32, 89 + pick(9), 3 + pick(21), 1, iron[pick(3) + 2]);
}

function lintel(a) {
  for (const [x, dir] of [[85, -1], [215, 1]]) {
    pillars(a, x, 18, 20, 85, masonry, dir);
    for (const k of [1, 4, 9, 17]) ivy(a, x + k, 21, 12 + k * 2);
  }
  a.rect(79, 10, 163, 13, oak[0]);
  a.rect(82, 11, 156, 9, oak[3]);
  a.rect(82, 14, 156, 4, oak[4]);
  for (const x of [97, 122, 147, 173, 198, 219]) {
    a.rect(x - 3, 9, 7, 15, iron[0]);
    a.rect(x - 2, 9, 5, 14, iron[2]);
    a.rect(x - 2, 9, 1, 14, iron[4]);
    a.rect(x, 15, 2, 2, iron[6]);
  }
  wall(a, 81, -2, 158, 12, 8, masonry.slice(0, 5));
  a.rect(142, 20, 36, 7, bronze[1]);
  a.rect(151, 14, 18, 15, bronze[1]);
  a.rect(153, 14, 2, 14, bronze[4]);
  a.rect(156, 14, 6, 14, bronze[3]);
  a.rect(166, 14, 2, 14, bronze[3]);
  for (const x of [146, 174]) {
    a.oval(x, 24, 6, 5, bronze[1]);
    a.oval(x, 24, 4, 4, bronze[3]);
    a.oval(x, 24, 2, 2, bronze[0]);
  }
}

function casting(a) {
  const pick = roll(541);
  for (let j = 0; j < 52; j++) {
    const rim = j > 38;
    const r = j < 11 ? 9 + 14 * Math.sqrt(1 - ((11 - j) / 11) ** 2) :
                       23 + Math.floor(14 * ((j - 11) / 41) ** 2.8);
    for (let i = -Math.ceil(r); i <= r; i++) {
      const u = i / r;
      const y = 26 + j - (1 - u * u) * 3;
      const light = 2.3 + 3 * Math.exp(-((u + .33) ** 2) / .16) + 1.5 * Math.abs(u);
      const ridge = [5, 13, 34, 37, 49].includes(j) ? 2 : [6, 15, 35, 38, 51].includes(j) ? -2 : 0;
      const tint = Math.sin(i * .52 + j * .09) + Math.cos(i * .2 - j * .29) + pick(5) * .23;
      const oxidised = !ridge && tint < (rim ? 0 : 1.28);
      const metal = oxidised ? patina : bronze;
      const tone =
          Math.max(1, Math.min(metal.length - 1, Math.floor(light + ridge + pick(4) * .27)));
      a.rect(160 + i, y, 1, 2, Math.abs(i) >= r - 1 ? bronze[0] : metal[tone]);
    }
  }
  for (let i = -3; i <= 3; i++) {
    const x = 160 + i * 9, y = 69 + Math.round(.28 * i * i);
    a.oval(x, y, 3, 4, bronze[2]);
    a.oval(x, y + 1, 2, 4, patina[3 + ((i + 2) % 3)]);
    a.rect(x - 1, y - 4, 3, 1, bronze[6]);
    a.rect(x - 2, y - 2, 1, 4, bronze[5]);
  }
  a.oval(160, 77, 37, 7, bronze[0]);
  a.oval(160, 77, 36, 6, bronze[5]);
  a.oval(160, 78, 35, 5, bronze[2]);
  a.oval(160, 78, 31, 4, bronze[0]);
  a.rect(141, 72, 22, 1, bronze[7]);
  a.rect(150, 72, 5, 1, bronze[8]);
  const split = [
    [170, 38], [171, 43], [166, 49], [168, 50], [163, 55], [163, 58], [159, 61], [162, 65],
    [160, 69], [160, 76]
  ];
  split.slice(1).forEach(([x, y], i) => {
    const [u, v] = split[i];
    if (i > 3) a.line(u - 1, v, x - 1, y, bronze[0]);
    a.line(u, v, x, y, bronze[0]);
    a.line(u + 1, v, x + 1, y, bronze[6]);
  });
  shape(a, bronze[0], [[156, 77], [161, 67], [163, 79]]);
  a.line(162, 55, 156, 52, bronze[1]);
}

function threshold(a) {
  const pick = roll(450);
  wall(a, 78, 99, 164, 14, 7, masonry);
  for (let x = 76; x < 243; x += 16) {
    a.rect(x, 97, 15, 6, masonry[3 + pick(3)]);
    a.rect(x + 1, 97, 13, 1, masonry[7]);
    a.rect(x + 2, 101, 12, 2, masonry[2]);
    a.rect(x + pick(8), 98, pick(5), 1, masonry[5]);
  }
  for (const x of [82, 88, 98, 104, 119, 122, 209, 211, 217, 231])
    ivy(a, x, 97 - pick(4), pick(14), leaf.slice(0, 5));
  reflect(a, 112, 192, tide.slice(1, 4), ink => {
    if (bronze.includes(ink)) return bronze[Math.min(5, bronze.indexOf(ink))];
    if (mist.includes(ink)) return tide[5];
    if (patina.includes(ink)) return patina[2];
    return tide[Math.max(1, Math.floor(masonry.indexOf(ink) / 2))];
  });
  for (let j = 0; j < 37; j++)
    a.rect(64 + pick(195), 112 + pick(10), 1 + pick(8), 1, tide[2 + pick(3)]);
}

function frame(a) {
  // The lens looks out under a second, much nearer arcade.
  for (const side of [-1, 1]) {
    const x = side === -1 ? 0 : 286;
    wall(a, x, 0, 34, 177, 14, masonry.slice(0, 5));
    const pick = roll(167 + side);
    for (let j = 0; j < 78; j++) {
      const radius = Math.round(Math.sqrt(109 ** 2 - (78 - j) ** 2));
      const edge = 160 + side * radius;
      a.rect(side === 1 ? edge : 0, j, 160 - radius, 1, masonry[0]);
      for (let i = 0; i < 34; i++) {
        const angle = Math.atan((78 - j) / (radius + i));
        const seam = angle * 9 % 1;
        const tone = seam < .09 ? 0 :
            i < 2               ? 6 :
            i < 8               ? 4 :
            i === 9             ? 0 :
            i < 18              ? 2 :
            i === 21            ? 5 :
                                  Math.floor(3 + 2 * Math.sin(3 * Math.floor(angle * 9)));
        a.rect(edge + side * i, j, 1, 1, masonry[tone + (tone > 1 && pick(15) === 0 ? 1 : 0)]);
      }
    }
    pillars(a, side < 0 ? 17 : 266, 71, 37, 99, masonry.slice(0, 6), -side);
    const offset = side === -1 ? 0 : 236;
    wall(a, offset, 171, 86, 21, 12, masonry.slice(0, 6));
    const center = side === -1 ? 35 : 285;
    for (const [r, ink] of [[11, masonry[0]], [10, masonry[4]], [9, masonry[2]], [7, masonry[0]]])
      a.oval(center, 111, r, r + 5, ink);
    shape(a, patina[2], [[center - 5, 110], [center, 99], [center + 5, 110], [center, 122]]);
    a.line(center, 101, center, 119, patina[5]);
    a.line(center, 101, center - 4, 110, patina[6]);
    for (let i = 0; i < 5; i++) {
      a.rect(offset + 17 * i, 166, 16, 8, masonry[3]);
      a.rect(offset + 17 * i, 166, 16, 1, masonry[5]);
      a.rect(offset + 17 * i, 172, 16, 2, masonry[1]);
    }
    for (const v of [3, 15, 26, 34, 45, 54, 60, 67]) {
      const u = side === -1 ? v : 320 - v;
      ivy(a, u, pick(5) - 5, 24 + pick(46), leaf);
      ivy(a, u, 149 + pick(17), 22, leaf);
      if (v < 52) ivy(a, u, 64, 15 + pick(38), leaf.slice(0, 5));
    }
  }
}

function rope(a, t) {
  const angle =
      Math.sin(t * .046 + .18) * 5 + Math.sin((t - 102) * .081) * 3 * smooth((t - 94) / 8);
  const x = 160 + 1.1 * angle;
  a.line(159, 77, x, 86, bronze[1]);
  a.line(161, 77, x + 1, 86, bronze[1]);
  a.oval(x, 86, 5, 5, bronze[0]);
  a.oval(x, 86, 4, 4, bronze[3]);
  a.oval(x - 1, 85, 2, 2, bronze[5]);
  a.rect(x - 2, 84, 2, 1, bronze[7]);
  for (let j = 0; j < 73; j++) {
    const u = 207 + angle * j / 40 + Math.sin(t * .06 - .04 * j) * j / 28;
    a.rect(u - 2, 18 + j, 4, 1, oak[0]);
    a.rect(u - 1, 18 + j, 2, 1, oak[4]);
    a.rect(u - 1 + (j % 4 === 3 ? 1 : 0), 18 + j, 1, 1, oak[7]);
    if (j === 71) {
      a.oval(u, 88, 4, 3, oak[1]);
      a.rect(u - 3, 86, 5, 4, oak[5]);
      a.rect(u - 4, 87, 6, 1, oak[7]);
      for (let i = -1; i < 2; i++) a.line(u + i, 90, u + i * 4 + angle * .42, 94 + i, oak[6]);
    }
  }
}

function slabs(a, t) {
  for (let i = 0; i < 5; i++) {
    const rise = smooth((t - 126 - i * 9) / 20) * (1 - smooth((t - 228 - i * 6) / 23));
    if (rise < .01) continue;
    const width = 25 + i * 9, h = 6 + i;
    const x = Math.round(160 - width / 2);
    const water = 126 + i * (10 + i);
    const y = water - Math.round((h + 3) * rise);
    a.oval(160, water, Math.round(width / 2 + 11 * (1 - rise)), 3, tide[5], false);
    for (let j = 0; j < water - y; j++) {
      const inset = j < h ? Math.floor((h - j) / 3) + (j === 0 ? 2 : 0) : 1;
      a.rect(x + inset, y + j, width - inset * 2, 1, crossing[4]);
      a.rect(x + inset + 1, y + j, width - inset * 2 - 2, 1, crossing[j < h ? 3 : 1]);
      if (j === 0 || j === h - 1) a.rect(x + inset, y + j, width - inset * 2, 1, crossing[7]);
      if (j > 0 && j < h - 1) {
        const gleam = Math.round(Math.sin(t * .075 + i) * 6);
        a.rect(x + 6 + i + gleam + j, y + j, 4, 1, crossing[4]);
      }
    }
    if (rise > .8) {
      const pick = roll(318 + i);
      for (let k = 0; k < 15; k++)
        a.rect(
            x + 4 + pick(width - 10), y + 1 + pick(h - 2), 1 + pick(3), 1, crossing[2 + pick(4)]);
      a.rect(x + 6, y + h, width / 4, 1, crossing[6]);
      a.rect(x + 3, y + 2, 2, h - 4, crossing[6]);
      a.rect(x + width - 5, y + 2, 2, h - 4, crossing[5]);
      a.rect(x + width - 11, y + h - 1, 3, 1, crossing[8]);
    }
    a.rect(x + width / 2 - 3, water, 7, 1, crossing[6]);
    a.rect(x - 3, water + 1, 9, 1, tide[5]);
    a.rect(x + width - 11, water + 1, 14, 1, crossing[4]);
  }
}

function shroud(a, t) {
  const pick = roll(1288);
  const split = smooth((t - 102) / 40) * (1 - smooth((t - 251) / 61));
  for (let i = 0; i < 58; i++) {
    const x = 80 + pick(160);
    const y = 98 + pick(34);
    const u = x + split * Math.sign(x - 160) * 101 + 7 * Math.sin(.024 * t + x);
    const w = Math.round(Math.min(7 + pick(33), 255 - u, u - 65));
    const h = 1 + pick(4);
    if (w < 2) continue;
    const tone = i % 3;
    a.oval(u, y, w, h, mist[tone]);
    a.rect(u - w * .6, y - h + 1, w * .9, 1, mist[tone + 1]);
  }
}

export function belfry(a, animate) {
  abbey(a);
  lintel(a);
  casting(a);
  threshold(a);
  frame(a);
  animate('tether', [136, 8, 96], 3, 2, rope);
  animate('mist', [64, 0, 192], 6, 3, shroud);
  animate('road', [112, 96, 96], 3, 2, slabs);
  animate('echo', [80, 31, 160], 6, 1, (f, t) => {
    ripples(f, t, [89, 116, 131, 68], tide.slice(2, 6), 129);
    if (t > 101 && t < 138) {
      const spark = Math.round(Math.sin((t - 101) * Math.PI / 37) * 11);
      f.rect(152 - spark, 72, spark * 2, 1, bronze[8]);
      f.rect(152, 72 - spark / 4, 1, spark / 2, bronze[8]);
    }
    if (t <= 102 || t > 165) return;
    const r = Math.round(72 * smooth((t - 102) / 63));
    f.oval(160, 115, r, Math.max(1, Math.round(.23 * r)), tide[6], false);
    f.rect(80, 90, 160, 22, '.');
  });
}

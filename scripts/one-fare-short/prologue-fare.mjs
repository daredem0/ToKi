// A hand, three places and no face. The fingers and coin change pose independently.
import {gradient, iron, oak, paints, ripples, roll, shape, smooth, tide} from './prologue-brushes.mjs';

const wood = paints('0c1120 191a29 252231 392932 4f3639 65463f 865a48 986b52 b87f5b dca36d f9c38b');
const skin = paints('201625 422131 65303a 833e3d a65343 c46b4f df865d f3ac74 ffc692 ffdeac');
const nail = paints('80383d bb605a dc8772 f5ac8a fdcba4');
const copper = paints('281c29 653030 8f4434 be6235 e08948 f5af60 ffd582 fff4c3');
const coat = paints('0b1726 172738 23394b 314658 435d68 627a7b 989581 c8bc96');

function reflections(a) {
  gradient(a, 0, 112, [tide[2], tide[3], tide[4], tide[5], tide[4], tide[3]]);
  const pick = roll(4242);
  for (let i = 0; i < 447; i++) {
    const x = pick(337) - 13, y = pick(118);
    const ink = tide[2 + pick(4)];
    a.rect(x, y, 4 + pick(24), 1 + pick(3), ink);
  }
  for (const [x, y] of [[65, 27], [187, 39], [271, 11]]) {
    for (let i = 0; i < 37; i++) {
      const t = pick(106 - y);
      const n = Math.round(7 + Math.sin(.07 * t) * 5 + t * .1);
      const bright = i % 4 === 1;
      a.rect(x - n + pick(n), y + t, 3 + pick(n), 1 + pick(2), bright ? oak[6] : tide[6]);
    }
  }
}

function hook(a, x, y) {
  a.rect(x - 5, y, 11, 20, iron[0]);
  a.rect(x - 3, y, 6, 18, iron[2]);
  a.rect(x - 4, y, 1, 16, iron[5]);
  a.oval(x, y + 10, 3, 3, iron[0]);
  a.rect(x - 1, y + 8, 3, 3, iron[3]);
  a.rect(x - 2, y + 8, 2, 1, iron[6]);
  a.oval(x, y + 21, 7, 7, iron[0]);
  a.oval(x, y + 21, 4, 4, iron[3]);
  a.oval(x, y + 21, 3, 3, iron[0]);
  // The unlit hooks curve into the open water behind the fares.
  const path = [
    [0, 22], [-2, 27], [-1, 34], [4, 39], [7, 46], [6, 51], [2, 55], [-4, 56], [-9, 53], [-11, 49],
    [-10, 46]
  ];
  for (const [r, ink] of [[3, iron[0]], [2, iron[1]], [1, iron[2]]]) {
    path.slice(1).forEach(([u, v], i) => {
      const [x0, y0] = path[i];
      for (let j = 0; j <= 8; j++)
        a.oval(x + x0 + (u - x0) * j / 8, y + y0 + (v - y0) * j / 8, r, r, ink);
    });
  }
  a.line(x - 4, y + 29, x - 3, y + 34, iron[5]);
  a.line(x - 9, y + 51, x - 4, y + 54, iron[4]);
  a.rect(x - 12, y + 45, 4, 1, iron[5]);
  a.rect(x + 4, y + 43, 1, 4, iron[3]);
}

function planks(a) {
  const pick = roll(88);
  a.rect(0, 103, 320, 90, wood[1]);
  gradient(a, 106, 155, [wood[7], wood[6], wood[5], wood[4], wood[4], wood[3]]);
  for (let i = 0; i < 387; i++) {
    const x = pick(335) - 18, y = 110 + pick(84);
    const ink = y > 155 ? 1 + pick(3) : 3 + pick(4);
    a.rect(x, y, 2 + pick(25), 1 + pick(2), wood[ink]);
  }
  for (const [x, y] of [[64, 139], [243, 163], [186, 114], [138, 179], [301, 127]]) {
    for (let i = 5; i > 0; i--) {
      a.oval(x + i, y, i * 4, i, wood[i % 2 + (y < 146 ? 4 : 2)]);
      a.line(x + i * 4, y - i, x + i * 9, y - i + 1, wood[i % 3 + 2]);
    }
    a.oval(x, y, 5, 1, wood[1]);
  }
  for (const [x, y, w] of [[0, 108, 320], [0, 151, 320], [71, 116, 95], [176, 142, 148]]) {
    a.rect(x, y, w, 2, wood[2]);
    a.rect(x, y - 1, w, 1, wood[y <= 108 ? 9 : 6]);
  }
  for (let i = 0; i < 95; i++) {
    const x = pick(320), y = pick(2) ? 106 : 149;
    a.rect(x, y + pick(2), pick(14), 1, wood[6 + pick(4)]);
  }
  a.rect(0, 0, 320, 21, wood[0]);
  a.rect(0, 0, 320, 18, wood[2]);
  for (let i = 0; i < 63; i++) a.rect(pick(320), pick(17), pick(39), 1, wood[1 + pick(4)]);
  for (const x of [108, 161, 218]) hook(a, x, 8);
}

function post(a) {
  a.rect(0, 0, 41, 192, wood[0]);
  a.rect(0, 0, 38, 192, wood[2]);
  const pick = roll(71);
  for (let i = 0; i < 100; i++)
    a.rect(pick(38), pick(195) - 16, pick(4), pick(43), wood[1 + pick(4)]);
  for (let i = 0; i < 5; i++) {
    const y = 78 + i * 8;
    a.rect(0, y, 48, 10, wood[0]);
    a.rect(0, y + 1, 46, 7, wood[5]);
    for (let x = 1 - i; x < 42; x += 8) {
      for (let j = 0; j < 5; j++) {
        a.line(x, y + j + 1, x + 5, y + j + 3, wood[8 - j]);
      }
    }
  }
  a.rect(0, 37, 46, 22, iron[0]);
  a.rect(0, 39, 43, 17, iron[2]);
  a.rect(0, 39, 43, 1, iron[4]);
  a.oval(18, 48, 6, 5, iron[1]);
  a.oval(18, 47, 5, 4, iron[3]);
  a.rect(15, 44, 5, 2, iron[5]);
  a.rect(0, 141, 45, 14, iron[0]);
  a.rect(0, 142, 43, 9, iron[2]);
  for (const x of [73, 79, 85]) {
    // The last tally slips out of line.
    a.line(x, 163, x - (x === 85 ? 5 : 2), 175, wood[0]);
    a.line(x + 1, 163, x + 1 - (x === 85 ? 5 : 2), 175, wood[5]);
  }
}

function money(a, x, y, tilt) {
  const h = Math.round(7 + tilt * 6);
  a.oval(x, y + 3, 15, h, copper[0]);
  a.oval(x, y + 2, 14, h, copper[1]);
  for (let i = -10; i <= 10; i += 3)
    a.rect(x + i, y + Math.round(h * Math.sqrt(1 - i * i / 196)), 1, 2, copper[i < 2 ? 4 : 3]);
  for (const [r, ink] of [[15, 0], [14, 5], [12, 2], [11, 3]])
    a.oval(x, y - 1, r, h + r - 15, copper[ink]);
  a.rect(x - 6, y - h - 1, 11, 1, copper[7]);
  a.rect(x - 11, y - h + 1, 7, 1, copper[6]);
  a.rect(x + 10, y + h - 5, 3, 1, copper[6]);
  const s = h / 8;
  a.line(x - 6, y - s, x + 6, y - s, copper[1]);
  a.line(x - 5, y + s, x + 4, y + s, copper[5]);
  for (let i = -1; i < 2; i++) {
    a.rect(x + i * 3, y - s * 3, 1, Math.round(2 * s), copper[5]);
    a.rect(x + i * 3 - 1, y + s, 2, 1, copper[6]);
  }
  a.line(x - 6, y - s, x - 3, y + 2 * s, copper[5]);
  a.line(x + 6, y - s, x + 3, y + 2 * s, copper[6]);
}

function palm(a, x, y) {
  const draw = (ink, points) => shape(a, skin[ink], points.map(([u, v]) => [x + u, y + v]));
  draw(0, [
    [-19, -11], [-16, -24], [8, -44], [27, -50], [64, -52], [94, -43], [124, -38], [126, -5],
    [92, 0], [58, 2], [39, -5], [10, -13], [-11, -1], [-17, -4]
  ]);
  draw(3, [
    [1, -32], [27, -48], [64, -49], [119, -35], [117, -8], [86, -2], [46, 0], [15, -16], [-7, -13]
  ]);
  draw(5, [
    [-12, -20], [28, -48], [56, -50], [89, -43], [96, -20], [64, -9], [36, -22], [18, -23], [0, -11]
  ]);
  draw(7, [
    [-15, -22], [8, -41], [30, -49], [62, -50], [73, -45], [44, -45], [31, -42], [9, -35],
    [-16, -14]
  ]);
  // The tip of the hooked index finger curves round the back of the coin.
  draw(4, [[-16, -19], [-8, -23], [3, -21], [-6, -8], [-15, -4], [-17, -11]]);
  draw(6, [[-17, -19], [-1, -31], [20, -40], [0, -23], [-11, -15], [-16, -12]]);
  draw(2, [[-4, -26], [13, -35], [22, -33], [8, -32]]);
  draw(4, [[16, -34], [26, -42], [42, -42], [33, -38]]);
  draw(6, [[39, -41], [58, -45], [72, -43], [47, -38]]);
  draw(4, [[25, -24], [36, -33], [51, -36], [44, -31]]);
  draw(2, [[-6, -14], [6, -24], [18, -25], [0, -13]]);
  for (const [u, v, w] of [
           [-8, -22, 4], [-6, -23, 3], [12, -39, 5], [15, -40, 4], [43, -36, 8], [56, -39, 4],
           [62, -37, 7]]) {
    a.line(x + u, y + v, x + u + w, y + v + 3, skin[4]);
    a.rect(x + u, y + v - 1, 2, 1, skin[7]);
  }
}

function thumb(a, x, y) {
  const draw = (ink, points) => shape(a, skin[ink], points.map(([u, v]) => [x + u, y + v]));
  draw(0, [
    [-7, 0], [-4, -8], [7, -13], [22, -15], [37, -23], [62, -28], [85, -25], [91, -6], [69, 3],
    [42, 4], [24, 5], [13, 9], [1, 8], [-5, 5]
  ]);
  draw(3, [
    [-4, 1], [1, -7], [24, -12], [38, -20], [77, -23], [83, -7], [67, 1], [31, 1], [13, 7], [0, 5]
  ]);
  draw(5, [
    [-5, -2], [2, -10], [25, -14], [40, -22], [61, -26], [79, -24], [76, -9], [56, -4], [28, -3],
    [15, 3], [0, 5]
  ]);
  draw(6, [
    [-4, -4], [8, -12], [22, -13], [36, -21], [62, -28], [74, -25], [50, -19], [34, -11], [18, -8],
    [11, -2], [-3, 2]
  ]);
  draw(7, [[0, -7], [9, -12], [22, -14], [38, -22], [49, -24], [34, -17], [23, -10], [15, -9]]);
  for (const [u, v] of [[23, -11], [26, -11], [30, -12], [47, -17], [51, -18]]) {
    a.line(x + u, y + v, x + u + 2, y + v + 5, skin[3]);
    a.line(x + u + 2, y + v, x + u + 3, y + v + 4, skin[6]);
  }
  // The pale half-moon and a nick in the working nail catch the lantern.
  for (const [u, v, w, h, tone] of [[7, -4, 10, 6, 0], [7, -5, 9, 5, 2], [4, -5, 6, 4, 3]])
    a.oval(x + u, y + v, w, h, nail[tone]);
  a.rect(x, y - 8, 7, 2, nail[4]);
  a.rect(x - 2, y - 4, 2, 1, nail[1]);
  a.rect(x + 12, y - 7, 2, 5, nail[3]);
}

function cuff(a, x, y) {
  const draw = (ink, points) => shape(a, coat[ink], points.map(([u, v]) => [x + u, y + v]));
  draw(0, [[71, -47], [75, -57], [103, -64], [164, -81], [153, 28], [88, 14], [76, 8], [82, -8]]);
  draw(2, [[75, -46], [78, -55], [116, -62], [155, -74], [155, 22], [92, 11], [79, 6], [86, -8]]);
  draw(3, [[78, -51], [82, -53], [145, -69], [128, -35], [90, -13]]);
  draw(1, [[84, -50], [93, -49], [137, -29], [98, -36], [91, -9], [84, 6], [88, -18]]);
  draw(4, [[79, -53], [87, -57], [145, -71], [133, -64], [86, -49]]);
  for (let i = 0; i < 10; i++) {
    const u = x + 78 + Math.round(9 * Math.sin(.31 * i));
    a.line(u, y - 53 + i * 6, u + 1, y - 51 + i * 6, coat[5]);
  }
}

function apron(a) {
  const panel = (tone, points) => shape(a, coat[tone], points);
  panel(0, [[320, 88], [320, 192], [269, 192], [278, 172], [280, 149], [289, 114], [300, 112]]);
  panel(2, [[320, 91], [320, 192], [272, 192], [281, 171], [284, 147], [292, 116], [300, 115]]);
  panel(4, [[291, 133], [300, 115], [320, 98], [320, 122], [314, 140], [291, 142]]);
  panel(1, [[279, 188], [289, 140], [297, 134], [288, 187]]);
  panel(1, [[302, 162], [306, 122], [320, 111], [320, 171]]);
  panel(0, [[287, 143], [308, 136], [320, 124], [320, 181], [290, 190]]);
  panel(3, [[290, 145], [309, 139], [320, 127], [320, 179], [292, 186]]);
  panel(2, [[292, 151], [311, 145], [320, 135], [320, 165]]);
  panel(5, [[290, 145], [309, 139], [320, 127], [320, 132], [311, 142], [290, 149]]);
  for (let i = 0; i < 6; i++) {
    a.rect(290 + i * 4, 146 - i * 1.4, 2, 1, coat[7]);
    a.rect(291 + i * .36, 152 + i * 5, 1, 2, coat[6]);
  }
  a.line(292, 114, 295, 101, coat[5]);
  a.line(295, 101, 301, 114, coat[5]);
}

function payment(a, t, set) {
  const reach = smooth((t - 17) / 97);
  const lower = smooth((t - 88) / 44);
  const lift = smooth((t - 153) / 32);
  const home = smooth((t - 167) / 54);
  const x = Math.round(334 - 118 * reach);
  const y = Math.round(155 - 74 * smooth((t - 17) / 61) + 54 * lower);
  const rub = Math.round(5 * Math.sin(smooth((t - 131) / 30) * Math.PI));
  const u = x + Math.round(home * 146), v = y - Math.round(lift * 29 + home * 40);
  if (t > 39 && t < 199) {
    const shadow = Math.round(13 * smooth((t - 42) / 85) * (1 - smooth((t - 154) / 45)));
    if (shadow > 0) {
      a.oval(u + 32, 137, 59, shadow, wood[2]);
      for (let j = 123; j <= 151; j++)
        for (let i = u - 28; i < 320; i++) {
          const tone = wood.indexOf(set.p[j][i]);
          if (a.p[j][i] === wood[2]) a.p[j][i] = tone > 0 ? wood[Math.max(1, tone - 3)] : '.';
        }
    }
  }
  if (t >= 132) a.oval(x + 3, y + 4, 20, 9, wood[1]);
  palm(a, u, v);
  money(a, x, y, 1 - lower);
  thumb(a, u + 4 - rub, v - 7 + rub);
  cuff(a, u, v);
  if (t < 52)
    for (let i = 290; i < 320; i++) a.rect(i, 143 - Math.max(0, i - 306), 1, 61, '.');
}

function spark(a, x, y, phase) {
  if (Math.abs(phase) >= 14) return;
  const r = Math.round(8 * (1 - Math.abs(phase) / 14));
  a.rect(x - r, y, 2 * r + 1, 1, 'e');
  a.rect(x, y - r, 1, 2 * r + 1, 'e');
  if (r > 4) {
    a.rect(x - 1, y - 1, 3, 3, 'e');
    a.rect(x - 3, y - 3, 1, 1, 'e');
    a.rect(x + 3, y + 3, 1, 1, 'e');
  }
}

export function rail(a, animate) {
  reflections(a);
  planks(a);
  post(a);
  apron(a);
  for (const [x, y] of [[125, 130], [160, 128]]) {
    a.oval(x + 3, y + 4, 20, 9, wood[1]);
    money(a, x, y, 0);
  }
  animate('backwater', [60, 0, 192], 6, 1, (f, t) => {
    ripples(f, t, [69, 27, 159, 72], tide.slice(3, 7), 78);
    ripples(f, t, [176, 40, 20, 62], oak.slice(5, 8), 27);
    for (let j = 20; j < 103; j++)
      for (let i = 54; i < 252; i++)
        if (iron.includes(a.p[j][i])) f.p[j][i] = '.';
  });
  animate('payment', [128, 0, 192], 3, 2, (f, t) => payment(f, t, a));
  animate('glint', [104, 52, 128], 3, 3, (f, t) => {
    spark(f, 119, 123, t);
    spark(f, 154, 121, t - 15);
    spark(f, 209, 128, t - 234);
  });
}

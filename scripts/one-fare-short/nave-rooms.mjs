import {dice, fire, moss, wood} from './harbour-paint.mjs';
import {arch, glint, ivy, pew, pier, rose, stone, tide, wall} from './nave-stone.mjs';
import {northSteps} from './stairs.mjs';

// The same interrupted wheel is repeated on the porch underfoot and above Pip.
function wheel(a, cx, cy, radius, floor = false) {
  const scale = floor ? .57 : 1;
  for (let j = -radius - 2; j <= radius + 2; j++) {
    for (let i = -radius - 2; i <= radius + 2; i++) {
      const r = Math.hypot(i, j / scale);
      if (r > radius) continue;
      const phase = Math.atan2(j / scale, i) * 6;
      const spoke = Math.abs(Math.sin(phase));
      const d = r / radius;
      const gap = phase > -3.1 && phase < -.1 && d > .36;
      const glass = floor ? stone : rose;
      let c = glass[6 + Math.floor((i + j + 120) / 8) % 3];
      if (spoke * r < 5 || d < .24 || (d > .62 && d < .66)) c = stone[1];
      if (spoke < .33 && d > .65) c = stone[2];
      if (spoke > .75 && d > .36 && d < .59) c = glass[9];
      if (spoke > .9 && d > .74) c = glass[5];
      if (d < .14) c = glass[9];
      if (gap) c = stone[1 + Math.round(spoke)];
      if (d > .84) c = stone[1];
      if (d > .88 && d < .96) c = stone[3 + Math.floor((phase + 19) * .9) % 3];
      if (d > .968) c = stone[1];
      a.rect(cx + i, cy + j, 1, 1, c);
    }
  }
}

function candles(a, x, y, count) {
  const rand = dice(x + y);
  a.oval(x + 12, y + 1, 15, 3, stone[1]);
  a.rect(x - 1, y - 2, 27, 3, wood[3]);
  a.rect(x, y - 2, 25, 1, wood[6]);
  for (let j = 0; j < count; j++) {
    const bx = x + rand(23), by = y - 2, h = 3 + rand(8);
    a.rect(bx, by - h, 3, h, 'k');
    a.rect(bx, by - h, 2, h, rose[6]);
    a.rect(bx, by - h, 1, h - 1, rose[8]);
    a.stamp(bx - 1, by - h - 4, '.B. .z. BeB .B.');
  }
}

function chapelWall(a, cx, edge) {
  wall(a, cx - 180, edge - 156, 360, 144, -1);
  for (const sign of [-1, 1]) {
    const wing = cx + 101 * sign;
    for (let i = 0; i < 2; i++) {
      const x = wing + i * 42 * sign;
      arch(a, x, edge - 113, 30, 17, 70, true);
      for (let k = 0; k < 4; k++) a.rect(x - 12 + 7 * k, edge - 81, 1, 68, stone[4]);
      for (let k = 0; k < 4; k++) a.rect(x - 13, edge - 80 + 18 * k, 27, 1, stone[4]);
    }
    pier(a, cx + 170 * sign, edge + 8, 137);
    ivy(a, wing - 22, edge - 125, 67, 40, true);
    ivy(a, wing - 23, edge - 20, 58, 14);
  }
  for (const u of [-42, 0, 42]) arch(a, cx + u, edge - 48, 20, 20, 26, true);
  for (const u of [-76, 76]) pier(a, cx + u, edge + 1, 144);
}

function altar(a) {
  chapelWall(a, 488, 197);
  wheel(a, 488, 167, 34);
  ivy(a, 419, 99, 29, 34);
  ivy(a, 524, 109, 24, 46, true);
  for (const x of [386, 590]) {
    arch(a, x, 147, 19, 15, 23);
    candles(a, x - 11, 190, 6);
    glint(a, x, 193, 11, 15);
  }
  for (const x of [446, 488, 530]) glint(a, x, 194, 15, 14, x === 488 ? rose : tide);
  for (const [x, y] of [[388, 230], [554, 230], [376, 263], [579, 263]]) candles(a, x, y, 6);
  // A vacant bench, sized for the child who sat here.
  pew(a, 436, 212, 40);
  pew(a, 504, 212, 38);
  // Rose light pooling on the shallow slabs. Keep the two seats readable.
  const rand = dice(196);
  for (let i = 0; i < 226; i++) {
    const u = rand(49) + rand(72) - 61, v = rand(107) + 204;
    if (v < 237 && Math.abs(u) > 12) continue;
    const c = rand(4) ? tide : rose;
    a.rect(488 + u, v, rand(6) + 1, 1, c[3 + rand(3)]);
    if (!rand(11)) a.rect(491 + u, v, 2, 1, c[7]);
  }
  for (const x of [416, 528]) pew(a, x, 272, 32, x > 450);
}

function stack(a, x, y, w, h) {
  const rand = dice(103 * x + y);
  a.rect(x, y, w, h, wood[1]);
  a.rect(x + 2, y + 2, w - 4, h - 4, wood[2]);
  for (let j = y + 2; j < y + h - 10; j += 13) {
    for (let i = x + 3; i < x + w - 4;) {
      const len = 2 + rand(3), height = 6 + rand(5);
      const c = [rose, wood, tide, moss, stone][rand(5)];
      if (rand(4)) {
        a.rect(i, j + 10 - height, len, height, c[2 + rand(3)]);
        a.rect(i, j + 11 - height, len - 1, 1, c[6]);
        if (rand(2)) a.rect(i + 1, j + 8, 1, 1, fire[6]);
      }
      i += len + rand(2);
    }
    a.rect(x, j + 10, w, 3, wood[3]);
    a.rect(x + 2, j + 10, w - 4, 1, wood[5]);
  }
  for (const u of [x, x + w - 4]) {
    a.rect(u, y, 4, h, wood[3]);
    a.rect(u + 1, y, 1, h, wood[5]);
  }
  a.rect(x - 2, y - 2, w + 4, 3, wood[4]);
  a.rect(x - 2, y - 2, w + 4, 1, wood[6]);
}

function library(a) {
  wall(a, 75, 650, 62, 114);
  wall(a, 210, 708, 80, 56);
  for (const x of [102, 258]) {
    arch(a, x, 710, 22, 17, 32, true);
    stack(a, x - 22, 705, 44, 61);
  }
  stack(a, 208, 712, 31, 54);
  for (const x of [123, 135]) a.line(x, 782, x - 14, 688, wood[5]);
  for (let j = 0; j < 12; j++) a.line(123 - j, 780 - 8 * j, 135 - j, 780 - 8 * j, wood[6]);
  for (const x of [84, 281]) pier(a, x, 790, x < 100 ? 119 : 84);
  for (const x of [109, 250]) ivy(a, x - 22, 705, 41, 25);
  // The main desk and working copy of the parish register.
  a.rect(176, 781, 48, 31, wood[1]);
  for (let j = 0; j < 5; j++) {
    a.rect(177, 781 + 4 * j, 46, 3, wood[4]);
    a.rect(180 + 3 * j, 781 + 4 * j, 17, 1, wood[5]);
  }
  for (let i = 0; i < 4; i++) a.rect(179 + 11 * i, 802, 7, 8, wood[3]);
  a.rect(186, 784, 28, 16, rose[2]);
  for (const sign of [-1, 1]) {
    const x = sign < 0 ? 187 : 201;
    a.rect(x, 782, 12, 14, rose[7]);
    a.rect(x + 1, 782, 11, 12, rose[9]);
    for (let i = 0; i < 5; i++) a.rect(x + 2, 784 + i * 2, i === 3 ? 4 : 8, 1, wood[4]);
  }
  a.stamp(206, 779, '......g ....gc. ..gcc.. .gcc... gc..... c......');
  a.rect(220, 789, 26, 22, wood[1]);
  a.rect(221, 795, 24, 16, wood[3]);
  a.rect(223, 799, 19, 10, wood[2]);
  candles(a, 217, 795, 4);
  const rand = dice(9864);
  for (let i = 0; i < 24; i++) {
    const x = 102 + rand(150), y = 846 + rand(35);
    const c = [tide, wood, rose, stone][i % 4];
    a.rect(x, y, 10, 7, c[1]);
    a.rect(x + 1, y, 9, 6, c[4]);
    a.rect(x + 2, y + 1, 6, 1, c[6]);
    a.rect(x + 2, y + 5, 6, 1, c[7]);
  }
  stack(a, 224, 832, 44, 42);
  pew(a, 113, 848, 30, true);
  for (const x of [129, 237]) glint(a, x, 898, 17, 25);
}

function effigy(a, x, y, broken) {
  a.rect(x, y, 37, 23, stone[1]);
  a.rect(x + 1, y + 1, 35, 18, stone[4]);
  a.rect(x + 1, y + 2, 35, 1, stone[7]);
  a.rect(x + 1, y + 7, 35, 2, stone[3]);
  for (let i = 0; i < 4; i++) a.rect(x + 5 + i * 8, y + 12, 4, 4, stone[2]);
  a.oval(x + 11, y, 6, 6, stone[1]);
  a.oval(x + 12, y - 2, 5, 4, stone[7]);
  a.oval(x + 23, y + 1, 10, 4, stone[6]);
  a.rect(x + 13, y, 2, 1, stone[3]);
  a.rect(x + 20, y - 3, 3, 5, stone[8]);
  if (broken) ivy(a, x + 8, y - 7, 29, 18);
}

function crypt(a) {
  wall(a, 73, 239, 210, 151, -1);
  for (const [x, span] of [[109, 22], [184, 36], [255, 22]]) {
    arch(a, x, 261, 40, span, 89);
    arch(a, x, 294, 19, span - 8, 26);
    arch(a, x, 348, 17, span - 8, 25);
  }
  for (const x of [72, 140, 231, 283]) pier(a, x, 418, 137, x === 140);
  for (const x of [90, 161, 236]) {
    effigy(a, x, 319, x === 90);
    effigy(a, x, 365, x === 236);
    candles(a, x + 6, 343, 4);
  }
  for (const x of [95, 227]) effigy(a, x, 451, x === 227);
  // Memorial stone with a split handbell carved into its lintel.
  a.rect(169, 379, 45, 46, stone[1]);
  a.rect(171, 380, 41, 40, stone[4]);
  a.rect(174, 382, 35, 34, stone[2]);
  a.rect(168, 378, 46, 2, stone[6]);
  a.stamp(
      184, 384,
      '......c...... ....ggggg.... ...gcllllg... ..g..ll.llg.. ..g..ll..lg.. ..g..ll..lg.. .gl..ll..llg. ggggg.ddggggg ....llgll....');
  for (let i = 0; i < 5; i++) a.rect(180 + i % 2, 399 + 3 * i, 22 - i % 3 * 3, 1, stone[6]);
  candles(a, 153, 420, 4);
  candles(a, 205, 420, 5);
  for (const x of [84, 228]) glint(a, x, 495, 13, 39, tide);
}

function vestry(a) {
  wall(a, 799, 533, 90, 121);
  for (const x of [814, 849, 881]) arch(a, x, 548, 28, 15, 77);
  ivy(a, 800, 540, 53, 30);
  for (const x of [800, 836]) {
    a.rect(x, 577, 36, 103, wood[1]);
    for (let j = 0; j < 6; j++) {
      a.rect(x + 2 + 5 * j, 580, 4, 96, wood[3]);
      a.rect(x + 3 + 5 * j, 580, 1, 94, wood[4]);
    }
    arch(a, x + 17, 589, 21, 12, 26);
    for (let y = 607; y < 636; y++) {
      for (let i = -10; i <= 10; i++) {
        if ((i + y) % 6 === 0 || (i - y) % 6 === 0) a.rect(x + 17 + i, y, 1, 1, wood[5]);
      }
    }
    a.rect(x + 2, 665, 31, 6, wood[2]);
    a.rect(x + 2, 665, 31, 1, wood[6]);
    a.rect(x, 577, 34, 2, wood[5]);
  }
  // The chalky tide mark on the confessional lies above both seats.
  for (let x = 799; x < 874; x++) a.rect(x, 654 + Math.round(Math.sin(x * .31)), 1, 2, tide[8]);
  for (const [x, h] of [[717, 122], [875, 95]]) pier(a, x, 668, h, x === 717);
  candles(a, 859, 676, 5);
  glint(a, 878, 678, 12, 79);
  ivy(a, 848, 629, 12, 34, true);
}

function distantTrees(a, rand) {
  // Beyond the east door, distant trees are half lost in the mist.
  for (const drift of [8, 0]) {
    for (let i = 0; i < 37; i++) {
      const x = 640 + rand(225), y = 125 + rand(43) + drift;
      const c = drift ? moss[4] : moss[2];
      a.oval(x, y, rand(13) + 4, rand(9) + 6, c);
      a.rect(x - 1, y, 2, 189 - y, moss[2]);
    }
  }
  for (const x of [672, 727, 851]) {
    a.rect(x - 2, 113, 6, 75, moss[1]);
    for (const sign of [-1, 1]) {
      a.line(x, 149, x + sign * 18, 123, moss[1]);
      a.line(x, 152, x + sign * 18, 124, moss[1]);
    }
  }
  for (let j = 0; j < 65; j++) {
    const cx = 639 + rand(222), cy = 67 + rand(88);
    if (cx > 758 && cx < 820 && cy > 88) continue;
    const c = rand(3);
    a.oval(cx, cy, rand(10) + 8, rand(8) + 6, moss[c + 1]);
    for (let i = 0; i < 38; i++) {
      const x = cx + rand(25) - 12, y = cy + rand(18) - 11;
      a.rect(x, y, 5, 3, moss[c + 2]);
      a.rect(x, y, 3, 1, moss[c + 3]);
      if (!rand(14)) a.rect(x + 1, y + 1, 2, 2, rose[6]);
    }
  }
  for (let j = 0; j < 350; j++) {
    const x = 647 + rand(219), y = 170 + rand(17);
    a.rect(x, y, rand(9) + 2, 2, moss[2 + rand(4)]);
    if (!rand(7)) a.rect(x, y - 2, 1, 1, moss[7]);
  }
  for (const x of [636, 688, 754, 830, 871]) {
    pier(a, x, 188, 128, x === 688);
    ivy(a, x - 16, 64, 35, 63, true);
  }
}

function sunbeam(a, rand) {
  const shade = [tide[7], moss[7], rose[9], moss[7], moss[6]];
  // A shaft of morning sun between the distant trunks.
  for (let y = 116; y < 176; y++) {
    const u = (y - 116) / 60, r = Math.round(15 + 9 * u);
    for (let i = -r; i <= r; i++) {
      const n = Math.max(0, Math.min(4, Math.floor(4 * u + rand(2))));
      if (Math.abs(i) < r - 4 || !rand(2)) a.rect(792 + i, y, 1, 1, shade[n]);
    }
  }
  for (const side of [-1, 1]) {
    const x = 792 + side * 22;
    a.rect(x - 1, 104, 4, 70, moss[1]);
    a.line(x, 141, x - 14 * side, 120, moss[1]);
    for (let k = 0; k < 36; k++) {
      const px = x - 13 + rand(25), y = 98 + rand(29);
      a.rect(px, y, 7, 5, moss[1 + rand(3)]);
      a.rect(px, y, 4, 2, moss[4]);
      if (!rand(5)) a.rect(px, y, 2, 2, rose[6]);
    }
  }
  for (let k = 0; k < 28; k++) {
    const x = 768 + rand(46), y = 154 + rand(21);
    a.rect(x, y, rand(6) + 1, 1, moss[6]);
  }
}

function orchard(a) {
  // A glimpse of the Grove beyond the flight.
  const rand = dice(630);
  wall(a, 622, 44, 257, 142, -1);
  for (const x of [661, 716, 792, 850]) arch(a, x, 62, 35, x === 792 ? 29 : 19, 86, true);
  distantTrees(a, rand);
  sunbeam(a, rand);
  a.stamp(768, 176, northSteps().p);
  for (const [x, y, w] of [[710, 185, 47], [818, 159, 44], [756, 112, 26]])
    ivy(a, x, y, w, 29, true);
  for (let i = 0; i < 74; i++) {
    const x = 669 + rand(153), y = 202 + rand(97);
    if (y < 215 && x > 760) continue;
    if (x > 770 && x < 818 && rand(3)) continue;
    a.stamp(x, y, rand(3) ? '.o. opq po.' : '.B. Jye .J.');
  }
  for (const x of [721, 823]) glint(a, x, 191, 12, 15, tide);
}

function cradle(a) {
  // A carved cradle with three tally marks underneath the toy.
  a.rect(688, 349, 48, 19, wood[1]);
  a.rect(689, 351, 46, 13, wood[3]);
  a.rect(688, 351, 48, 2, wood[6]);
  a.rect(688, 363, 47, 1, wood[5]);
  for (const x of [703, 709, 715]) a.line(x, 356, x + (x === 715 ? 4 : 0), 362, wood[6]);
  candles(a, 662, 361, 6);
  ivy(a, 728, 347, 15, 18);
  for (const x of [652, 835]) {
    pier(a, x, 389, 110, x < 700);
    ivy(a, x - 15, 283, 34, 47, true);
    glint(a, x, 395, 19, 38, tide);
  }
}

export function paintRooms(a) {
  altar(a);
  orchard(a);
  cradle(a);
  crypt(a);
  library(a);
  vestry(a);
}

export function aisle(a) {
  for (const sign of [-1, 1]) {
    for (const [y, left, right, w] of [
             [22, 24, 33, 4], [25, 23, 34, 4], [29, 23, 34, 4], [32, 25, 33, 3], [47, 24, 34, 3],
             [54, 24, 34, 3]]) {
      const x = sign < 0 ? left : right;
      pew(a, x * 16, y * 16, w * 16, (y + sign) % 3 === 0);
    }
    for (const [offset, y, h] of [
             [134, 327, 76], [155, 454, 100], [146, 550, 60], [154, 645, 86], [141, 766, 58],
             [127, 1031, 58]]) {
      pier(a, 488 + sign * offset, y, h, (y + sign) % 4 === 0);
    }
    for (const y of [318, 414, 516, 772, 915, 1067]) {
      const x = 488 + sign * (y > 870 ? 126 : 161);
      glint(a, x, y, 9, 40, y > 880 ? rose : tide);
    }
    for (let i = 0; i < 3; i++) {
      const x = 488 + sign * (126 + i * 42);
      arch(a, x, 1006, 25, 20, 70);
      ivy(a, x - 16, 1015, 35, 34, true);
      glint(a, x, 1102, 11, 36, tide);
    }
    pier(a, 488 + sign * 95, 1109, 105);
    candles(a, 488 + sign * 72 - 13, 1091, 7);
    pier(a, 488 + sign * 48, 1117, 45, true);
    ivy(a, 488 + sign * 46 - 9, 1089, 21, 26);
    for (const y of [491, 540, 805, 953]) {
      const x = 488 + sign * 201;
      pier(a, x, y, 41 + (x + y) % 39, true);
      glint(a, x, y + 5, 9, 25);
    }
  }
  const drain = northSteps();
  a.stamp(464, 1088, drain.p.reverse());
  wheel(a, 488, 884, 51, true);
  for (const x of [424, 488, 552]) glint(a, x, 563, 12, 48, x === 488 ? rose : tide);
  for (const x of [365, 588]) candles(a, x, 667, 7);
  for (const x of [406, 544]) candles(a, x, 943, 6);
  for (const x of [382, 594]) ivy(a, x, 982, 24, 32, true);
}

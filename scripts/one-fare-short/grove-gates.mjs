import {bloom, fern, tuft, vine} from './grove-plants.mjs';
import {bark, branch, crown, foliage, limestone as stone} from './grove-wood.mjs';
import {Art, atlas} from './pixels.mjs';
import {clay, iron, ivy, oak, roll, shape, wall} from './prologue-brushes.mjs';
import {eastSteps} from './stairs.mjs';

function column(a, x, y, h) {
  wall(a, x - 9, y, 18, h, 10, stone.slice(0, 6));
  a.rect(x - 6, y, 2, h, stone[4]);
  a.rect(x + 4, y, 3, h, stone[2]);
  for (const yy of [y - 4, y + 2, y + h - 9, y + h - 4]) {
    a.rect(x - 12, yy, 24, 7, stone[0]);
    a.rect(x - 11, yy + 1, 22, 4, stone[3]);
    a.rect(x - 10, yy + 1, 19, 1, stone[6]);
    a.rect(x - 9, yy + 2, 4, 3, stone[5]);
  }
  tuft(a, x + 1, y, 10, 'EFGH');
  ivy(a, x - 8, y, h * .7, foliage);
  ivy(a, x + 5, y, h * .4, foliage);
  fern(a, x - 2, y + h, 12);
}

// Broken voussoirs, stepped capitals and a dark second opening behind each gate.
function arch(a, x, y, r, h, shadow = true) {
  const cy = y - h;
  if (shadow) {
    for (let j = -r; j < h; j++) {
      const w = Math.round(Math.sqrt(r * r - Math.min(0, j) ** 2));
      a.rect(x - w, cy + j, 2 * w, 1, stone[0]);
      if (w > 6) a.rect(x - w + 5, cy + j, 2 * w - 10, 1, stone[1]);
    }
  }
  for (let j = 0; j < 20; j++) {
    const t = j * Math.PI / 20;
    for (let i = 0; i < 18; i++) {
      const u = t + i * Math.PI / 360;
      const ink = i === 0 ? 0 : i === 1 ? 4 : 2 + (j % 3 === 0 ? 1 : 0);
      for (let d = -9; d < 9; d++) {
        const w = r + d;
        const tone = i === 0 ? 0 :
            d === -9         ? 0 :
            d < -6           ? 1 :
            d === -5         ? 6 :
            d === 7          ? 4 :
            d === 8          ? 1 :
                               ink;
        a.rect(x + w * Math.cos(u), cy - w * Math.sin(u), 2, 2, stone[tone]);
      }
    }
  }
  for (const s of [-1, 1]) column(a, x + s * r, cy, h);
  const pick = roll(x);
  for (let i = 0; i < 11; i++) {
    const u = pick(2 * r) - r, v = cy - Math.round(Math.sqrt(r * r - u * u));
    tuft(a, x + u, v - 4, 10, 'CEFG');
    if (i % 3 === 0) vine(a, x + u, v, 15 + pick(18), 3);
  }
  a.rect(x - 5, cy - r - 8, 12, 17, stone[0]);
  a.rect(x - 4, cy - r - 7, 10, 14, stone[4]);
  a.rect(x - 3, cy - r - 6, 8, 2, stone[7]);
  a.stamp(x - 2, cy - r - 3, '..q.. .qIq. qIfIq .qIq. ..q..');
}

function flame(a, x, y) {
  a.rect(x - 4, y, 9, 13, iron[0]);
  a.rect(x - 3, y + 1, 7, 10, clay[5]);
  a.rect(x - 2, y + 2, 5, 8, clay[7]);
  a.rect(x - 1, y + 4, 3, 6, 'e');
  a.rect(x - 5, y + 11, 11, 3, oak[2]);
  a.rect(x - 5, y, 11, 1, oak[6]);
  a.rect(x - 2, y - 2, 5, 2, oak[5]);
}

function sprayCave(a) {
  const pick = roll(7442);
  for (let i = 0; i < 66; i++) {
    const x = 171 + pick(215), y = 30 + pick(94);
    a.oval(x, y, 16, 15, stone[0]);
    a.oval(x, y - 4, 13, 12, stone[pick(3) + 1]);
    for (let n = 0; n < 6; n++) {
      const u = x + pick(18) - 8, v = y + pick(18) - 14;
      a.rect(u, v, pick(8) + 1, pick(3) + 1, stone[2 + pick(3)]);
    }
    a.rect(x - 6, y - 16, 13, 2, stone[4]);
    if (i % 5 === 0) tuft(a, x, y - 14, 12, 'CEFG');
  }
  arch(a, 276, 138, 52, 29);
  for (let i = 0; i < 68; i++) {
    const x = 236 + pick(80), y = 74 + pick(57);
    a.rect(x, y, 1, 2 + pick(9), stone[pick(4)]);
  }
  for (const x of [239, 248, 255, 260, 276, 284, 305]) {
    const h = 7 + pick(19);
    shape(a, 'Z', [[x - 5, 124], [x, 124 - h], [x + 5, 124]]);
    a.line(x - 4, 124, x, 124 - h, 'V');
    a.line(x - 1, 114, x, 124 - h, 'U');
  }
  for (let i = 0; i < 23; i++) a.rect(233 + pick(80), 126 + pick(6), pick(9), 1, 'M');
  for (const x of [243, 261, 288, 306]) {
    const h = 14 + pick(12);
    shape(a, stone[0], [[x - 9, 88], [x + 2, 88 + h], [x + 7, 83]]);
    a.line(x + 3, 88, x + 2, 86 + h, stone[2]);
    a.line(x - 1, 86, x + 1, 84 + h, stone[3]);
  }
  for (const x of [241, 308]) {
    const t = x === 241 ? 128 : 132;
    for (let i = 0; i < 5; i++) {
      const u = x + pick(16) - 8, v = t - 3;
      shape(a, 'M', [[u - 3, v], [u - 2, v - 5], [u + 2, v - 11], [u + 4, v - 3], [u + 2, v + 2]]);
      a.line(u - 2, v - 5, u + 2, v - 11, 'h');
      a.line(u + 2, v - 9, u + 1, v - 1, 'V');
    }
  }
  for (const x of [203, 212, 345, 351]) vine(a, x, 81, 35 + pick(18), 5);
  for (let i = 0; i < 18; i++) {
    const x = 141 + pick(72), y = 180 + pick(75);
    a.oval(x, y, 8, 6, stone[1]);
    a.rect(x - 4, y - 6, 7, 1, stone[4]);
    tuft(a, x - 2, y, 9, 'CEFG');
  }
}

function threshold(a) {
  arch(a, 200, 432, 50, 22, false);
  column(a, 66, 396, 58);
  const steps = eastSteps();
  for (const row of steps.p) row.reverse();
  a.stamp(48, 472, steps.p);
  flame(a, 66, 439);
  a.rect(60, 454, 16, 3, stone[0]);
  a.rect(62, 455, 14, 1, stone[6]);
  // The cut-water above the two first glyphs is visible from both paths.
  for (const x of [273, 298, 323, 348]) {
    a.rect(x - 3, 393, 7, 16, bark[0]);
    a.rect(x - 2, 394, 4, 13, bark[4]);
    a.rect(x - 2, 394, 4, 2, bark[7]);
  }
  a.rect(270, 398, 81, 5, bark[1]);
  a.rect(272, 398, 78, 1, bark[6]);
  for (const x of [274, 276, 322, 346]) ivy(a, x, 401, 12, foliage);
}

function shrine(a) {
  arch(a, 760, 126, 37, 35);
  for (let i = 0; i < 4; i++) {
    a.rect(723 + i * 7, 122 - i * 5, 74 - i * 14, 6, stone[0]);
    a.rect(724 + i * 7, 122 - i * 5, 72 - i * 14, 3, stone[4]);
    a.rect(725 + i * 7, 122 - i * 5, 70 - i * 14, 1, stone[7]);
  }
  for (const x of [747, 760, 773]) {
    a.oval(x, 82, 6, 6, oak[0]);
    a.oval(x, 82, 5, 5, clay[4]);
    a.oval(x, 82, 4, 4, clay[6]);
    a.oval(x, 82, 2, 2, clay[5]);
    a.rect(x - 2, 79, 3, 1, clay[8]);
  }
  // A ferryman's little brass oar laid across the ledge.
  a.line(743, 103, 781, 93, oak[2]);
  a.line(743, 102, 781, 92, clay[6]);
  a.line(743, 101, 781, 91, clay[8]);
  a.rect(781, 90, 3, 5, oak[5]);
  shape(a, clay[6], [[735, 106], [733, 100], [745, 97], [752, 98], [748, 103]]);
  a.line(734, 100, 745, 97, clay[8]);
  a.line(736, 103, 748, 99, clay[5]);
  for (const x of [730, 789]) flame(a, x, 105);
  for (const x of [714, 735, 777, 808]) {
    fern(a, x, 120, 14);
    bloom(a, x + 1, 111);
  }
  for (let i = 0; i < 6; i++) {
    const x = 733 + i * 9, y = 130 + (i % 2) * 2;
    a.oval(x, y, 3, 2, oak[2]);
    a.oval(x, y - 1, 3, 1, clay[6]);
    a.rect(x - 1, y - 2, 2, 1, clay[8]);
  }
}

function camp(a) {
  // Cord, double-walled lean-to and a missing corner in the canvas.
  const linen = ['s', 'a', 'l', 'g', 'c', 'e'];
  for (const [x, y] of [[968, 149], [1103, 132], [1078, 89]]) a.line(1005, 85, x, y, bark[5]);
  shape(a, 'n', [[964, 145], [1003, 77], [1038, 72], [1074, 133], [1022, 145]]);
  shape(a, linen[2], [[994, 89], [1038, 74], [1071, 132], [1026, 143]]);
  shape(a, linen[3], [[1005, 80], [1037, 76], [1050, 124], [1029, 137]]);
  shape(a, linen[4], [[966, 143], [1004, 79], [986, 133]]);
  shape(a, linen[3], [[970, 143], [1003, 84], [980, 139]]);
  shape(a, linen[4], [[1005, 81], [1032, 137], [1010, 118]]);
  a.line(1005, 80, 1037, 76, 'e');
  a.line(1005, 81, 1031, 136, 'c');
  for (let j = 0; j < 4; j++) a.rect(984, 131 + j * 3, 21, 3, ['o', 'g', 'o', 'a'][j]);
  a.rect(998, 131, 3, 12, 'K');
  a.rect(1053, 87, 6, 65, bark[1]);
  a.rect(1054, 88, 2, 61, bark[5]);
  a.rect(1033, 100, 41, 4, bark[1]);
  a.rect(1033, 100, 39, 1, bark[6]);
  // The dry coat is too small for Mother.
  shape(a, 'n', [
    [1037, 108], [1048, 101], [1058, 104], [1067, 124], [1061, 130], [1057, 124], [1061, 144],
    [1036, 144], [1039, 123], [1034, 130], [1029, 127]
  ]);
  shape(a, clay[4], [
    [1039, 108], [1048, 103], [1057, 105], [1064, 124], [1059, 125], [1053, 114], [1058, 142],
    [1038, 142], [1040, 115], [1034, 128], [1030, 126]
  ]);
  for (const x of [1041, 1049, 1054]) a.line(x, 111, x - 2, 140, clay[5]);
  a.line(1047, 114, 1047, 141, oak[2]);
  a.line(1038, 141, 1055, 140, clay[7]);
  a.line(1037, 119, 1035, 124, clay[7]);
  a.oval(1048, 105, 7, 6, clay[5]);
  a.oval(1047, 107, 6, 5, oak[2]);
  a.rect(1045, 103, 7, 1, clay[7]);
  for (let i = 0; i < 4; i++) a.rect(1046, 114 + i * 6, 2, 2, 'z');
  a.oval(1013, 156, 15, 4, 'n');
  for (const x of [1002, 1008, 1015, 1021]) a.oval(x, 156, 4, 2, stone[3]);
  a.rect(1006, 154, 14, 1, 'X');
  a.rect(1008, 153, 3, 2, 'z');
  a.rect(1014, 153, 4, 1, 'z');
  a.line(1006, 154, 1019, 149, 'k');
  a.line(1006, 149, 1019, 155, 'K');
}

function court(a) {
  for (const x of [1016, 1080, 1144]) {
    arch(a, x, 479, 31, 43);
    for (const k of [-12, 0, 12]) {
      a.rect(x + k - 4, 438, 9, 37, stone[2]);
      a.oval(x + k, 438, 4, 6, stone[2]);
      a.rect(x + k - 2, 441, 3, 29, 'Z');
    }
    a.rect(x - 15, 473, 31, 6, stone[0]);
  }
  for (const x of [987, 1048, 1112, 1176]) {
    column(a, x, 438, 52);
    fern(a, x, 490, 15, 0, 'FGHI');
  }
  for (const x of [1046, 1113]) {
    a.rect(x, 417, 3, 38, 'A');
    a.rect(x, 419, 1, 32, 'p');
  }
  a.rect(1036, 439, 88, 24, 'A');
  a.rect(1037, 440, 86, 21, 'o');
  a.rect(1035, 438, 90, 3, 'p');
  a.rect(1036, 438, 88, 1, 'q');
  a.rect(1037, 460, 86, 1, 'p');
  for (let i = 0; i < 4; i++) {
    const x = 1042 + i * 20;
    a.rect(x, 443, 16, 16, 'A');
    a.rect(x, 443, 16, 1, 'n');
    a.rect(x, 459, 16, 1, 'q');
    for (const sign of [-1, 1]) {
      a.line(x + 8, 446, x + 8 + sign * 4, 451, 'p');
      a.line(x + 8, 455, x + 8 + sign * 4, 451, 'p');
    }
  }
  tuft(a, 1037, 440, 7);
  tuft(a, 1122, 440, 8);
}

function drownedRoof(a) {
  // A piece of bakehouse slate and the surviving hook echo the rooftops in C0.
  for (let j = 0; j < 7; j++) {
    const y = 390 + j * 8;
    for (let i = 0; i < 6; i++) {
      const x = 1336 + i * 13 - j * 5;
      for (let n = 0; n < 8; n++) {
        const u = x - Math.floor(n * .61);
        a.rect(u, y + n, 13, 1, 'r');
        a.rect(u + 1, y + n, 11, 1, n === 6 ? 'T' : (i + j) % 3 ? 'W' : 'w');
      }
    }
  }
  a.rect(1321, 441, 69, 3, 'w');
  for (const x of [1304, 1345, 1370, 1383]) {
    a.rect(x, 440, 8, 4, 'r');
    a.rect(x + 1, 441, 6, 1, 'T');
  }
  const pick = roll(87);
  for (let i = 0; i < 63; i++)
    a.rect(1308 + pick(77), 397 + pick(55), 2 + pick(14), 1, pick(2) ? 't' : 'M');
  branch(a, [[1282, 438, 7], [1297, 456, 8], [1325, 472, 7], [1368, 479, 3], [1386, 474, 1]]);
  branch(a, [[1310, 451, 4], [1339, 470, 5], [1362, 474, 2], [1378, 488, 1]]);
  for (const [x, y] of [[1310, 458], [1328, 473], [1380, 474]]) fern(a, x, y, 14, 0, 'CEFG');
  for (let i = 0; i < 63; i++) {
    const x = 1325 + i, y = 460 + Math.round(.19 * i) + (i < 16 ? -3 : 0);
    a.rect(x, y, 1, 8, iron[0]);
    a.rect(x, y + 1, 1, 5, iron[4]);
    a.rect(x, y + 1, 1, 2, iron[7]);
    a.rect(x, y + 6, 1, 1, iron[2]);
    if (i === 17 || i === 41 || i === 55) {
      a.rect(x, y, 2, 11, iron[2]);
      a.rect(x + 1, y + 1, 1, 5, iron[5]);
    }
  }
  a.line(1366, 469, 1367, 458, iron[1]);
  a.line(1367, 468, 1368, 458, iron[6]);
  a.line(1368, 458, 1372, 459, iron[7]);
}

export function rings() {
  const frames = {};
  for (let t = 0; t <= 30; t++) {
    const f = new Art(64, 64);
    for (let i = 0; i < 3; i++) {
      const age = t - i * 4;
      if (age <= 0 || age >= 22) continue;
      const r = 1 + Math.round(28 * Math.sin(age * Math.PI / 45));
      const h = Math.round(r * .36);
      const ink = age < 6 ? 'f' : age < 13 ? 'U' : age < 19 ? 'V' : 'T';
      for (let j = 0; j < 136; j++) {
        const theta = j * Math.PI / 68;
        if (age > 14 && Math.sin(theta * 5 + i) > .5) continue;
        f.rect(32 + r * Math.cos(theta), 32 + h * Math.sin(theta), 1, 1, ink);
      }
    }
    frames['ring' + t] = f;
  }
  atlas('grove_pool', frames, 64, 6);
}

function gate(a) {
  arch(a, 1448, 208, 42, 55);
  for (let i = -2; i <= 2; i++) {
    const x = 1448 + i * 12;
    a.rect(x - 3, 136, 6, 72, iron[1]);
    a.rect(x - 3, 136, 2, 69, iron[4]);
    a.rect(x - 3, 151, 6, 3, iron[2]);
    a.rect(x - 2, 186, 3, 1, iron[6]);
  }
  a.rect(1418, 169, 61, 7, iron[0]);
  a.rect(1421, 170, 54, 1, iron[5]);
  for (const x of [1406, 1490]) flame(a, x, 178);
  a.stamp(1440, 216, eastSteps().p);
}

export function landmarks(a) {
  sprayCave(a);
  threshold(a);
  shrine(a);
  camp(a);
  court(a);
  drownedRoof(a);
  gate(a);
}

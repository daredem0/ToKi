// The stone procession route, the galleries that used to overlook it,
// and the last traces of the funeral custom described in the register.
import {dice, moss, wood} from './harbour-paint.mjs';
import {arch, glint, ivy, pier, rose, stone, tide, wall} from './nave-stone.mjs';

function banner(a, x, y, h, symbol) {
  const rand = dice(x + y);
  for (let j = -12; j <= 12; j++) {
    const dx = Math.abs(j);
    const fold = Math.round(Math.sin(.51 * j) + 1);
    const len = h - Math.round(.2 * dx * dx) - rand(6);
    a.rect(x + j, y, 1, len + 2, stone[1]);
    a.rect(x + j, y, 1, len, rose[2 + fold]);
    a.rect(x + j, y + len - 3, 1, 1, rose[5 + fold]);
    if (dx === 10) a.rect(x + j, y + 2, 1, len - 5, rose[6]);
  }
  a.rect(x - 17, y - 2, 35, 3, wood[1]);
  a.rect(x - 16, y - 2, 33, 1, wood[6]);
  for (const sign of [-1, 1]) {
    const bx = x + sign * 16;
    a.stamp(bx - 2, y - 4, '..J.. .JyJ. JyezJ .JyJ. ..J..');
  }
  const glyph = symbol === 'bell' ?
      '......z...... .....yyy..... ...yzzzzzy... ..JyJJJJJyJ.. ..J.J...J.J.. ..J.J...J.J.. .J..J...J..J. yzzzzzzzzzzzy .....JyJ..... ......y......' :
      '...y.....y... ..JyJ...JyJ.. .yyyyyyyyyyy. ..J.J...J.J.. ..J.J...J.J.. ..J.J...J.J.. ..yyyyyyyyy.. .yyyyyyyyyyy. ..J.......J.. ..J.......J..';
  a.stamp(x - 6, y + 9, glyph);
  a.stamp(x - 3, y + 25, '...y... ..JyJ.. .JJyJJ. ...y... ...J...');
}

function vaultedWalk(a) {
  // The funeral banners in the flooded western aisle pair the empty seat
  // with the bell. Break one bay open below the water line.
  wall(a, 20, 434, 62, 264, -1);
  for (const [x, y] of [[48, 465], [48, 565], [48, 662]]) {
    arch(a, x, y, 28, 21, 59);
    glint(a, x, y + 88, 16, 24, tide);
  }
  for (const [x, y, h] of [[106, 531, 59], [111, 642, 103], [253, 631, 80]]) {
    pier(a, x, y, h, x === 253);
    glint(a, x, y + 6, 10, 26, tide);
  }
  for (const [x, y, mark] of [[63, 533, 'seat'], [238, 565, 'bell']]) {
    banner(a, x, y, 62, mark);
    ivy(a, x - 18, y - 5, 13, 16);
  }
  for (const [x, y] of [[125, 530], [95, 624], [220, 609]]) {
    a.oval(x, y, 11, 3, tide[6], false);
    a.rect(x - 5, y - 1, 11, 2, wood[2]);
    a.rect(x - 4, y - 2, 9, 1, wood[5]);
    a.stamp(x - 2, y - 10, '..y.. .yey. .yzy. ..z.. .gcg. .gcg. .gcg. .gcg.');
    glint(a, x, y + 3, 4, 12, rose);
  }
  for (const x of [154, 198]) {
    for (let y = 536; y < 683; y++) {
      a.rect(x, y, 1, 1, y % 11 === 1 ? wood[5] : stone[3]);
      a.rect(x + 1, y, 1, 1, stone[1]);
    }
    for (const y of [546, 601, 660]) a.stamp(x - 2, y, '..J.. .JgJ. JgzgJ .JgJ. ..J..');
  }
}

function choirScreen(a) {
  // The screen has fixed jambs. Only its centre two doors pivot.
  for (const sign of [-1, 1]) {
    const left = 776 + sign * 43;
    pier(a, left, 561, 94, sign < 0);
    ivy(a, left - 15, 484, 22, 44, true);
    glint(a, left, 567, 8, 32);
    a.rect(left - 9, 540, 19, 3, stone[2]);
    a.rect(left - 9, 539, 19, 1, stone[6]);
    for (const n of [-4, 0, 4]) {
      a.rect(left + n, 532, 2, 7, rose[7]);
      a.stamp(left + n - 1, 528, '.y. yeJ .z.');
    }
  }
  wall(a, 829, 364, 81, 101, -1);
  arch(a, 870, 377, 33, 30, 57, true);
  for (const k of [860, 880]) a.rect(k, 389, 3, 77, stone[2]);
  for (const k of [425, 452]) a.rect(840, k, 58, 2, stone[2]);
  for (const x of [834, 907]) pier(a, x, 478, 116, x === 907);
  ivy(a, 845, 382, 52, 61, true);
  glint(a, 868, 466, 33, 54, tide);
}

function porch(a) {
  // Pair the intact choir banner with its torn counterpart at the door.
  for (const sign of [-1, 1]) {
    banner(a, 488 + sign * 143, 1011, 56, 'seat');
    const x = 488 + sign * 104;
    pier(a, x, 938, 74, sign > 0);
    ivy(a, x - 13, 858, 27, 42);
    banner(a, x, 880, 56, 'bell');
    glint(a, x, 942, 13, 44, rose);
    const u = 488 + sign * 126;
    pier(a, u, 549, 56);
    banner(a, u, 517, 44, 'seat');
    glint(a, u, 562, 20, 45, rose);
    for (const [y, w] of [[734, 19], [796, 27], [980, 15]]) {
      const px = 488 + sign * 114;
      for (let j = 0; j < w; j++) {
        const d = Math.round(3 * Math.sin(j / 11));
        a.rect(px + j - 9, y + d, 2, 3, moss[2]);
        a.rect(px + j - 8, y + d, 1, 1, moss[5]);
      }
    }
  }
}

function trim(a) {
  const rand = dice(82);
  for (const sign of [-1, 1]) {
    const x = 488 + sign * 35;
    for (const [top, bottom] of [[307, 538], [645, 848], [933, 1073]]) {
      for (let y = top; y < bottom; y++) {
        if (rand(9) === 0) continue;
        a.rect(x, y, 1, 1, stone[1]);
        a.rect(x + sign, y, 1, 1, wood[5]);
        a.rect(x + sign * 4, y, 1, 1, wood[3]);
        if (y % 9 === 1) a.rect(x + sign * 2, y, 1, 3, wood[6]);
        if (y % 28 === 15) a.stamp(x - 1, y, '..g.. .gJg. gJzJg .gJg. ..g..');
      }
    }
  }
  for (const y of [329, 402, 497, 749, 810, 971, 1040]) {
    const x = 488;
    a.stamp(
        x - 6, y - 5,
        '......a...... .....ada..... ....adlda.... ...adlalda... ..adla.alda.. .adla...alda. adla.....alda .adla...alda. ..adla.alda.. ...adlalda... ....adlda.... .....ada..... ......a......');
    a.stamp(x - 1, y, '.J. JlJ .J.');
  }
}
export function galleries(a) {
  vaultedWalk(a);
  choirScreen(a);
  porch(a);
  trim(a);
}

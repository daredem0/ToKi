import {cord, dice, fabric, fire, ice, ink, moss, plank, post, print, roof, stone, stripe, wood} from './harbour-paint.mjs';
import {barrel, flowers, ivy, lantern, pot, reeds} from './harbour-props.mjs';
import {beam, chimney, masonry, sash, slate} from './harbour-walls.mjs';

// White thread is the trail from the basket to the end of the loft.
function spool(a, x, y, colour) {
  stripe(a, x - 5, y - 10, 11, [wood[5], wood[2]]);
  stripe(a, x - 5, y, 11, [wood[5], wood[3], ink]);
  for (let j = 0; j < 8; j++) {
    a.rect(x - 4, y - 8 + j, 9, 1, colour[j % 2 ? 3 : 4]);
    a.rect(x - 2, y - 8 + j, 3, 1, colour[j % 2 ? 5 : 6]);
  }
  a.rect(x - 1, y - 12, 3, 2, wood[5]);
}

function bench(a, x, y, w) {
  for (const i of [x + 2, x + w - 7]) beam(a, i, y - 7, 6, 12);
  for (let j = 0; j < 4; j++)
    stripe(a, x, y + j * 4 - 20, w, [wood[5], wood[4], wood[3], wood[2]]);
  stripe(a, x - 1, y - 5, w + 2, [wood[6], wood[4], wood[3], wood[2], ink]);
}

function basket(a) {
  masonry(a, 65, 53, 188, 74);
  slate(a, 54, 72, 196, 8);
  chimney(a, 186, 63, 2);
  for (const x of [70, 156, 240]) beam(a, x, 72, 8, 55);
  sash(a, 90, 93, true, true);
  sash(a, 223, 101, true, true);
  ivy(a, 62, 65, 46, true);
  ivy(a, 187, 72, 28);
  masonry(a, 64, 127, 192, 17);
  barrel(a, 85, 140);
  pot(a, 199, 143);
  flowers(a, 199, 124, 10);
  // A damaged screen leaves a sightline to the yellow cuff.
  post(a, 86, 206, 49, true);
  post(a, 88, 247, 59, true);
  for (let y = 172; y < 237; y += 7) stripe(a, 86, y, 9, [wood[4], wood[2], wood[1]]);
  cord(a, 83, 169, 97, 227, 2);
  reeds(a, 100, 236, 19);
  flowers(a, 138, 220, 8);
  ivy(a, 147, 204, 23);
}

function loft(a) {
  // Uneven joists behind the loft. Light and dark gaps frame the paper.
  for (let x = 259; x < 691; x += 44) {
    const top = 38 + (x % 19);
    masonry(a, x, top, 44, 131 - top, plank);
    sash(a, x + 23, 91, x % 3 !== 0, true);
    beam(a, x - 2, 45, 7, 87);
    a.line(x, 58, x + 42, 84, wood[4]);
    a.line(x + 1, 58, x + 43, 84, wood[2]);
    for (let j = 0; j < 6; j++) {
      a.rect(x + j * 7, 114, 7, 18, wood[1]);
      a.rect(x + j * 7, 115, 6, 15, wood[3]);
    }
  }
  masonry(a, 256, 127, 446, 17, plank);
  stripe(a, 256, 127, 446, [wood[5], wood[3], wood[2], ink]);
  for (const x of [272, 383, 485, 637]) {
    const gap = x === 383 ? 43 : 82;
    for (let j = 0; j < 5; j++) a.line(x, 44 + j, x + gap, 64 + j, wood[5 - j]);
    ivy(a, x + 47, 42, 30, true);
  }
  // Thread and three corner knots hang beside the last instructions.
  bench(a, 511, 138, 56);
  spool(a, 519, 132, fabric);
  spool(a, 557, 130, ice);
  a.rect(527, 117, 18, 15, ink);
  a.rect(528, 118, 16, 13, fabric[7]);
  for (let j = 0; j < 4; j++) a.rect(530, 120 + 3 * j, 12 - (j * 7 % 6), 1, wood[3]);
  a.rect(540, 128, 3, 3, fabric[3]);
  for (const x of [269, 399, 478, 642, 694]) post(a, x, 195, 13, true);
  cord(a, 401, 186, 479, 186, 11);
  cord(a, 642, 187, 696, 185, 13);
  ivy(a, 473, 209, 23);
  barrel(a, 689, 136);
}

function table(a) {
  bench(a, 715, 328, 69);
  spool(a, 724, 322, fabric);
  spool(a, 772, 319, ice);
  // The needle remains in the linen after Mara leaves.
  a.line(763, 322, 755, 306, stone[6]);
  a.line(764, 322, 756, 306, 'e');
  cord(a, 755, 307, 773, 311, 7, 7);
  a.rect(733, 319, 20, 1, stone[1]);
  post(a, 706, 322, 41, true);
  post(a, 798, 324, 44, true);
  cord(a, 706, 284, 798, 284, 8);
  for (const x of [710, 746, 786]) {
    const y = x === 746 ? 291 : 286;
    a.oval(x, y, 4, 3, fabric[6], false);
    a.rect(x, y, 2, 11, 'c');
    a.rect(x - 1, y, 1, 7, 'e');
  }
  barrel(a, 819, 278);
  ivy(a, 823, 220, 28);
  pot(a, 815, 312);
  flowers(a, 815, 295, 15);
}

function island(a) {
  table(a);
  for (const x of [655, 702, 798]) {
    const end = x === 655 ? 407 : 414;
    post(a, x, end, 19, true);
    ivy(a, x + 11, end, 24);
  }
  reeds(a, 693, 475, 15);
  reeds(a, 760, 462, 21);
  post(a, 937, 331, 54);
  cord(a, 912, 250, 936, 281, 13);
  for (const [x, y] of [[918, 235], [926, 333], [786, 256], [764, 417], [621, 365]]) {
    reeds(a, x, y);
    reeds(a, x + 10, y + 3, 9);
  }
}

function hedge(a, x, y, w) {
  const roll = dice(x + 11 * y);
  for (let i = 0; i < w; i++) {
    const u = x + roll(w), v = y + roll(15) - 9;
    a.oval(u, v, 4 + roll(7), 3 + roll(5), moss[1]);
    a.oval(u, v - 4, 4 + roll(4), 2 + roll(3), moss[2]);
    a.rect(u, v - 6, 3 + roll(3), 2, moss[3 + roll(2)]);
  }
  for (let i = 0; i < w; i += 13) flowers(a, x + i, y, 8);
}

function yard(a) {
  // Three planted beds enclose the wash yard. The north gate is the only
  // shortcut back to the linen table.
  hedge(a, 610, 545, 59);
  hedge(a, 776, 529, 84);
  hedge(a, 755, 633, 89);
  for (const x of [675, 804]) {
    pot(a, x, 567);
    flowers(a, x, 547, 12);
  }
  for (const x of [618, 788]) {
    post(a, x, 634, 31, true);
    ivy(a, x - 3, 628, 20, true);
  }
  cord(a, 622, 611, 783, 613, 24);
  lantern(a, 808, 543);
  reeds(a, 820, 597);
  reeds(a, 667, 675);
}

function galleryEdges(a) {
  for (const [x, y] of [
    [268, 605], [493, 591], [153, 508], [102, 233], [153, 396], [622, 307], [511, 422]
  ]) {
    reeds(a, x, y, 16);
    reeds(a, x - 11, y + 3);
  }
  for (const x of [246, 334, 396]) {
    post(a, x, 600, 20, true);
    ivy(a, x + 15, 589, 23, true);
  }
  cord(a, 246, 587, 334, 588, 13);
  cord(a, 334, 588, 396, 586, 5);
  for (const x of [168, 249, 262, 313]) {
    ivy(a, x, 390, 14, true);
    flowers(a, x, 399, 8);
  }
  post(a, 160, 327, 28, true);
}

export function fittings(a) {
  basket(a);
  loft(a);
  island(a);
  yard(a);
  galleryEdges(a);
}

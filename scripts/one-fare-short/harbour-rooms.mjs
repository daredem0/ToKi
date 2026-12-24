import {Art} from './pixels.mjs';
import {cord, dice, fabric, fire, ink, plank, print, stone, stripe, wood} from './harbour-paint.mjs';
import {barrel, flowers, ivy, lantern, net, pot} from './harbour-props.mjs';
import {decking} from './harbour-river.mjs';
import {beam, masonry, sash} from './harbour-walls.mjs';

// The 320×192 framing keeps small rooms centred on a fixed integer viewport.
// Only the 12×8 house and 14×9 loft are built inside the shadows.
function room(x, y, colors) {
  const a = new Art(320, 192);
  a.rect(0, 0, a.w, a.h, ink);
  const w = 320 - x * 2;
  const floor = new Art(w, 70);
  decking(floor, dice(x + y), colors);
  a.stamp(x, 90, floor.p);
  masonry(a, x, y, w, 62, colors);
  stripe(a, x, y, w, [colors[5], colors[1], colors[3], ink]);
  stripe(a, x, 90, w, [colors[3], colors[2], colors[1], ink]);
  for (const left of [x, 304 - x]) {
    beam(a, left, y, 16, 160 - y);
    beam(a, left - 2, 91, 20, 15);
  }
  for (const left of [x, 176]) {
    const front = 144 - x;
    a.rect(left, 144, front, 16, wood[1]);
    stripe(a, left, 144, front, [colors[6], colors[4], colors[2], colors[1], ink]);
  }
  stripe(a, 143, 156, 34, [wood[5], wood[3], wood[2], wood[1]]);
  // The door opens onto cool light.
  print(a, 155, 151, '6.........6 .66.....66. ...66.66... .....7.....', stone);
  return a;
}

function rafters(a, x, y) {
  // Corner brackets throw the lintel into relief, echoing the roof pitch outside.
  for (const sign of [-1, 1]) {
    const u = sign === 1 ? x + 12 : 307 - x;
    for (let j = 0; j < 5; j++) a.line(u, y + 22 + j, u + sign * 24, y + 1 + j, wood[5 - j]);
    a.rect(u, y + 21, 2, 2, stone[6]);
  }
}

function stove(a) {
  masonry(a, 105, 36, 27, 38);
  a.rect(101, 69, 37, 27, ink);
  a.rect(104, 71, 31, 21, stone[1]);
  stripe(a, 99, 67, 41, [stone[7], stone[5], stone[3], stone[2], ink]);
  a.rect(109, 76, 22, 16, ink);
  print(a, 110, 75, `
    ...........4........
    ......4....4........
    ......4...44....3...
    .....44..4443...3...
    ...3.443.4543..34...
    ...4.454455533.34...
    ..34.4544566443443..
    .34445564666434543..
    .34545565667445543..
    ..45567676776555443.
    ..4456667777666644..
    ..3354567777765444..
    ..3444456666665433..
    .222344354334332222.`, fire);
  for (let x = 112; x < 130; x += 5) a.rect(x, 85, 1, 7, wood[2]);
  stripe(a, 100, 92, 40, [stone[5], stone[4], stone[2], ink]);
  for (const x of [107, 121]) {
    print(a, x, 61, '3333333333 7666666667 .67777776. .56666665. ..555555.. ...5555...', stone);
    a.rect(x + 2, 62, 6, 1, fire[4]);
  }
  for (const [x, y, w] of [[109, 97, 8], [112, 99, 13], [120, 101, 4], [124, 97, 6]])
    a.rect(x, y, w, 1, wood[6]);
}

function bed(a) {
  a.rect(209, 94, 31, 33, ink);
  a.rect(210, 94, 29, 30, fabric[5]);
  stripe(a, 213, 95, 22, [fabric[6], fabric[7], fabric[7], fabric[7], fabric[5]]);
  for (let i = 0; i < 4; i++) {
    stripe(a, 210, 101 + i * 5, 29, [fabric[4], fabric[3], fabric[2], fabric[3], fabric[3]]);
    a.rect(215 + i * 6, 102, 2, 20, fabric[4]);
  }
  stripe(a, 209, 119, 31, [wood[5], wood[4], wood[3], wood[1]]);
  for (const x of [208, 235]) beam(a, x, 115, 5, 12);
}

export function cottage() {
  const a = room(64, 32, wood);
  rafters(a, 64, 32);
  stove(a);
  for (const x of [83, 91]) {
    a.rect(x + 2, 52, 1, 14, wood[5]);
    a.oval(x + 2, 68, 4, 5, wood[1]);
    a.oval(x + 2, 68, 3, 4, wood[5]);
    a.oval(x + 1, 67, 2, 3, wood[4]);
    a.rect(x + 1, 66, 1, 2, wood[7]);
  }
  for (const x of [148, 153, 158]) ivy(a, x, 38, 9 + x % 6);
  // Height marks on the frame, ending at the bottom of the window.
  for (const v of [91, 87, 81, 76, 72]) a.rect(77, v, v % 2 + 3, 1, wood[6]);
  sash(a, 170, 61, true, true);
  pot(a, 185, 90);
  flowers(a, 185, 72, 10);
  lantern(a, 211, 68);
  cord(a, 201, 49, 233, 47, 8);
  stripe(a, 209, 77, 29, [wood[5], wood[3], wood[1]]);
  bed(a);
  // One adult pair at the left of the mat, empty space beside them.
  a.rect(141, 132, 38, 13, fabric[1]);
  for (let y = 133; y < 144; y += 2) a.rect(142, y, 36, 1, fabric[5]);
  a.rect(144, 134, 32, 9, fabric[4]);
  for (let i = 0; i < 5; i++)
    print(a, 147 + i * 6, 136, '..5.. .5.5. 5...5 .5.5. ..5..', fabric);
  for (const x of [144, 151])
    print(a, x, 132, '055550. 000000. 034320. 034320. 0343300 0343330 0333330 0000000', wood);
  return a;
}

function table(a) {
  a.rect(178, 73, 52, 23, ink);
  for (let j = 0; j < 5; j++) stripe(a, 179, 74 + j * 4, 50, [wood[4], wood[3], wood[3], wood[2]]);
  print(a, 187, 75, `
    ....66666666.66666666....
    .66677777777377777777666.
    0677777777773777777777760
    0677555544773774444777760
    0677777777773777777777760
    0677333333773773333337760
    0677777777773777777777760
    0677333377773773333337760
    0677777777773777777777760
    0677433333773777773377760
    0677777777773777777777760
    0677777777773777777777760
    0555555555564655555555550
    .00000000002220000000000.`, fabric);
  a.rect(217, 78, 6, 7, ink);
  a.line(221, 80, 227, 66, wood[4]);
  a.line(222, 75, 228, 66, 'c');
}

function skiff(a) {
  // A tarred skiff turned keel-up for caulking.
  for (let j = 0; j < 47; j++) {
    const w = Math.round(20 * Math.sin((j + 4) * .056));
    a.rect(87 - w, j + 80, 2 * w + 1, 1, wood[0]);
    for (let k = -w + 2; k < w; k++)
      a.rect(87 + k, j + 80, 1, 1, wood[Math.floor((k + 21) / 4) % 2 + (k < 0 ? 3 : 2)]);
  }
  beam(a, 85, 79, 5, 49);
  for (const y of [92, 113]) stripe(a, 69, y, 37, [wood[7], wood[4], wood[1]]);
}

export function boathouse() {
  const a = room(48, 16, plank);
  for (let x = 64; x < 254; x += 8) beam(a, x, 21, 8, 70, wood);
  rafters(a, 48, 16);
  stripe(a, 63, 24, 194, [wood[5], wood[3], wood[3], wood[2], ink]);
  for (const x of [71, 204, 242]) a.rect(x, 26, 2, 1, stone[6]);
  a.rect(182, 28, 2, 30, wood[5]);
  sash(a, 88, 59, true, true);
  net(a, 213, 25, 38, 17);
  stripe(a, 116, 46, 54, [wood[6], wood[4], wood[4], wood[3], wood[1]]);
  for (const x of [125, 143, 161]) {
    a.oval(x - 3, 63, 6, 10, wood[1]);
    a.rect(x - 10, 70, 14, 3, wood[1]);
    a.rect(x - 9, 60, 12, 1, wood[0]);
    a.line(x, 50, x - 4, 56, wood[0]);
    a.oval(x, 48, 3, 3, ink);
    a.rect(x - 2, 46, 4, 4, wood[5]);
    a.rect(x - 2, 46, 3, 1, wood[7]);
  }
  lantern(a, 183, 65);
  barrel(a, 241, 95);
  skiff(a);
  // The boathouse has the same block-and-tackle as the ferry, waiting for a hook.
  cord(a, 207, 27, 249, 30, 18);
  a.rect(245, 34, 2, 23, wood[6]);
  a.oval(245, 57, 4, 5, wood[1]);
  a.oval(245, 57, 3, 4, wood[5], false);
  table(a);
  return a;
}

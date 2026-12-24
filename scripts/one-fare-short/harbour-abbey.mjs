import {dice, fire, ice, ink, moss, print, river, roof, stone, stripe, wood} from './harbour-paint.mjs';
import {ivy, lantern, reeds, flowers} from './harbour-props.mjs';
import {shimmer} from './harbour-river.mjs';
import {chimney, masonry, sash, slate} from './harbour-walls.mjs';

// Radial mortar joints continue across the crown. The wedge at noon is lighter.
function arch(a, x, y, radius, thick, depth) {
  const size = radius + thick;
  for (let j = -size; j < depth; j++) {
    for (let i = -size; i <= size; i++) {
      const d = Math.hypot(i, Math.min(j, 0));
      if (d > size) continue;
      const seam = j < 0 ? Math.sin(Math.atan2(j, i) * 13) : Math.sin(j * Math.PI / 8);
      let color = ink;
      if (d >= radius && Math.abs(seam) > .12) {
        const k = seam > 0 ? 3 : 4;
        color = stone[d >= size - 1 ? 6 : d < radius + 1 ? 2 : d < radius + 2 ? 5 : k];
      }
      a.rect(x + i, y + j, 1, 1, color);
    }
  }
}

function buttress(a, x, y, h, w) {
  masonry(a, x - Math.floor(w / 2), y - h, w, h);
  for (const j of [y - h, y - 25, y - 5]) {
    const u = x - Math.floor(w / 2) - 2;
    stripe(a, u, j, w + 4, [stone[1], stone[6], stone[4], stone[3], ink]);
    a.rect(u + 1, j + 1, 4, 1, stone[7]);
  }
}

function gate(a) {
  masonry(a, 293, 21, 166, 75);
  for (const x of [324, 427]) {
    arch(a, x, 73, 12, 6, 24);
    for (let i = -10; i <= 10; i += 5) {
      a.rect(x + i, 65, 2, 31, stone[1]);
      a.rect(x + i, 67, 1, 19, stone[2]);
    }
    stripe(a, x - 12, 85, 24, [stone[3], stone[2], stone[1]]);
    ivy(a, x + 7, 47, 21);
  }
  arch(a, 376, 62, 28, 12, 34);
  // A receding passage above the stair treads.
  for (let j = 0; j < 4; j++) arch(a, 376, 60, 24 - j * 4, 2, 4);
  for (const x of [346, 406]) {
    buttress(a, x, 98, 47, 13);
    ivy(a, x - 5, 48, 23);
  }
  for (const x of [300, 451]) {
    buttress(a, x, 97, 82, 18);
    ivy(a, x, 22, 38, true);
    for (const i of [-4, 4]) a.rect(x + i, 45, 1, 24, stone[2]);
    a.line(x, 65, x, 81, wood[1]);
    lantern(a, x, 80);
  }
  // An old toll carved into the keystone, a moon sinking to the left.
  a.oval(376, 25, 11, 11, ink);
  a.oval(376, 25, 10, 10, stone[5], false);
  a.oval(376, 25, 7, 7, stone[7]);
  a.oval(379, 22, 7, 7, ink);
}

function skyline(a) {
  // Thin, rain-dark roof silhouettes beyond the toll gate.
  const roll = dice(801);
  for (let y = 0; y < 81; y++) a.rect(0, y, a.w, 1, ice[Math.floor(2 + y / 30)]);
  for (let i = 0; i < 145; i++) {
    const x = roll(800), y = roll(62);
    a.rect(x, y, 4 + roll(27), 1 + roll(3), ice[Math.floor(3 + y / 30)]);
  }
  for (let x = 0; x < 820; x += 16 + roll(18)) {
    const y = 10 + roll(42);
    const roof = 9 + roll(18);
    const color = ice[roll(2)];
    a.rect(x, y, 34, 81 - y, color);
    a.rect(x + 24, y - 15, 5, 21, color);
    for (let i = 0; i < roof; i++)
      a.rect(x + 17 - i, y - roof + i, i * 2 + 1, 1, color);
    if (!roll(3)) a.rect(x + 13, y + 3, 5, 8, fire[4 + roll(2)]);
  }
  for (const [x, y] of [[169, 80], [210, 89], [457, 92], [538, 72]]) {
    masonry(a, x, y - 47, 83, 47);
    slate(a, x - 8, y - 38, 99, 7);
    chimney(a, x + 46, y - 47, 2);
    sash(a, x + 27, y - 20, x === 210 || x === 538);
    sash(a, x + 60, y - 20, false);
    ivy(a, x + 75, y - 50, 39);
    if (x === 210 || x === 538) shimmer(a, x + 27, y, 48, .7);
  }
}

function spire(a) {
  // The missing roof exposes the belfry and two snapped timbers. Its reflection
  // is deliberately broken in the strip of still water before the graves.
  masonry(a, 61, 164, 57, 48);
  for (const x of [62, 116]) buttress(a, x, 212, 56, 10);
  arch(a, 89, 190, 13, 6, 22);
  for (const x of [65, 73, 82, 92, 102]) {
    const h = Math.round((103 - x) / 2 + x % 9);
    a.rect(x, 165 - h, 9, h + 1, ink);
    masonry(a, x, 165 - h, 9, h);
  }
  for (let i = 0; i < 4; i++) {
    a.line(62 + i, 136, 88 + i, 160, roof[i + 1]);
    a.line(110 + i, 163, 128 + i, 133, wood[i + 1]);
  }
  a.rect(77, 188, 25, 3, wood[3]);
  a.rect(91, 189, 1, 21, wood[6]);
  lantern(a, 90, 201);
  ivy(a, 108, 157, 41);
  ivy(a, 66, 169, 24);
  shimmer(a, 91, 212, 25, .6);
}

function grave(a, x, y, h) {
  a.oval(x, y, 12, 3, moss[1]);
  a.rect(x - 9, y - h, 18, h, ink);
  a.oval(x, y - h, 9, 6, ink);
  a.oval(x - 1, y - h, 8, 5, stone[5]);
  a.oval(x - 1, y - h + 1, 7, 4, stone[3]);
  a.rect(x - 8, y - h, 15, h - 1, stone[3]);
  a.rect(x - 8, y - h, 1, h - 3, stone[5]);
  for (let i = 0; i < h - 7; i += 4) a.rect(x - 5, y - h + i + 2, 10 - (i % 3), 1, stone[1]);
  stripe(a, x - 11, y - 4, 22, [stone[5], stone[4], stone[2], stone[1]]);
}

function yard(a) {
  for (const [x, y, h] of [[52, 248, 13], [78, 238, 17], [162, 240, 16], [171, 235, 13]]) {
    grave(a, x, y, h);
    ivy(a, x + 7, y - h + 3, 6);
  }
  grave(a, 120, 239, 27);
  a.rect(113, 212, 13, 22, stone[4]);
  print(a, 116, 213, `
    00....00
    00...00.
    00..00..
    00.00...
    0000....
    00.00...
    00..00..
    00...00.
    00....00`, stone);
  // One chipped arm. An untouched space below, where a date would go.
  a.rect(122, 213, 3, 2, stone[2]);
  a.rect(118, 228, 5, 1, stone[6]);
  flowers(a, 106, 239, 10);
  flowers(a, 62, 255, 7);
  flowers(a, 83, 319, 11);
  flowers(a, 91, 332, 8);
  flowers(a, 148, 331, 7);
  flowers(a, 42, 283, 10);
  for (let i = 0; i < 7; i++) ivy(a, 87 + i * 10, 331, 8 + i % 4);
  ivy(a, 164, 261, 19);
  flowers(a, 148, 237, 9);
  reeds(a, 47, 278);
  reeds(a, 69, 323);
}

export function abbey(a) {
  skyline(a);
  roofline(a);
  windbreak(a, 9, 312, 1);
  windbreak(a, 756, 345, -1);
  windbreak(a, 1, 460, 1);
  gate(a);
  spire(a);
  yard(a);
  floodwall(a);
}

// Tall parapets at the seaward corners keep the centre of the old causeway clear.
function viaduct(a, x, y, w) {
  masonry(a, x, y + 1, w, 18);
  const mid = x + w / 2;
  for (const i of [x, x + w - 6]) {
    a.rect(i, y, 6, 20, stone[1]);
    a.rect(i + 1, y + 1, 2, 15, stone[3]);
  }
  arch(a, mid, y + 17, 10, 5, 3);
  stripe(a, x - 1, y - 1, w + 2, [stone[6], stone[4], stone[3], ink]);
  for (const i of [x + 5, x + w - 11]) ivy(a, i, y + 1, 7);
}

function floodwall(a) {
  for (const x of [287, 407]) viaduct(a, x, 175, 58);
  viaduct(a, 105, 497, 66);
  for (const x of [286, 463]) {
    buttress(a, x, 186, 28, 12);
    ivy(a, x + 3, 154, 17, true);
    reeds(a, x + (x < 400 ? -9 : 9), 193);
  }
  for (const [x, y] of [[271, 131], [486, 141], [241, 262], [506, 258]]) {
    reeds(a, x, y, 23);
    reeds(a, x + 9, y + 6, 12);
  }
}

function windbreak(a, x, y, side) {
  const roll = dice(x + y + side);
  // A wind-pruned alder echoes the curve of the mooring rope.
  for (let i = 0; i < 10; i++) {
    const u = x + i, v = u + side * 4, color = wood[i === 1 ? 5 : i < 4 ? 3 : 1];
    a.line(u, y, v, y - 43, color);
    a.line(v, y - 43, u + side * 27, y - 84, color);
    a.line(v, y - 41, u - side * 19, y - 64, color);
  }
  for (let i = 0; i < 13; i++) {
    const u = x + side * (roll(72) - 30), v = y - 57 - roll(51);
    a.line(x + 7, y - 46, u, v, wood[1]);
    a.line(x + 6, y - 46, u, v, wood[3]);
  }
  for (let i = 0; i < 63; i++) {
    const u = x + side * (roll(77) - 32), v = y - 62 - roll(52);
    a.oval(u, v, 6 + roll(7), 3 + roll(6), moss[roll(2)]);
    a.oval(u - 2, v - 4, 6, 3, moss[1 + roll(2)]);
    for (let j = 0; j < 5; j++) {
      const px = u - roll(10), py = v - 4 - roll(4);
      a.rect(px, py, 1 + roll(4), 2, moss[2 + roll(2)]);
      if (!roll(7)) a.rect(px, py, 2, 1, moss[5]);
    }
    if (!roll(9)) ivy(a, u, v, 18 + roll(17));
  }
  reeds(a, x + 5, y);
}

function roofline(a) {
  // Submerged cottages, the upper rooms just under the surface. Their chimney
  // pots remain unlit, making the few rooms left above the tide feel inhabited.
  for (const [x, y, w] of [[169, 186, 57], [512, 183, 77], [686, 209, 99]]) {
    slate(a, x, y, w, 3);
    chimney(a, x + 21, y - 4, x < 200 ? 1 : 2);
    const roll = dice(x + y);
    for (let i = 0; i < w; i++) {
      const u = x + i, v = y - 7 + Math.floor(2.4 * Math.sin(i / 11) + roll(2));
      a.rect(u, v, 1, y - v + 5, river[1 + roll(2)]);
      if (!roll(6)) a.rect(u - 3, v - 1, 5, 1, river[6]);
    }
  }
}

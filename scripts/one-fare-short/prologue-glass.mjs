// Look through the submerged shop fronts. Only the reflected steeple is upside down.
import {Art} from './pixels.mjs';
import {gradient, ivy, paints, ripples, roll, shape, smooth, tide, wall} from './prologue-brushes.mjs';

const stone = paints('081627 0e2535 133044 1c4051 29505d 386770 508487 7fb5ad');
const glass = paints('081826 0c2333 143043 16364a 204a5a 2c6875 488d8d 70aca8');
const brass = paints('091b28 182e36 395255 616d60 918d70 b9b38a cccfa6');
const silver = paints('0e3146 26526b 367a90 64a4b2 a6ccd0 d6eee2 fff9d9');
const flood = paints(
    '78b2b3 6ba8ab 5a9da4 498c97 39808d 327586 2d687d 255e75 235870 1a4c63 143f57 12374f 112e44 0e263a 0e2437 0b2132');

function spire(a) {
  const x = 185;
  const silhouette = new Art(a.w, a.h);
  shape(silhouette, glass[4], [[91, 0], [284, 0], [241, 11], [210, 14], [136, 8]]);
  silhouette.rect(x - 15, 0, 31, 31, glass[4]);
  for (const dx of [-11, -4, 4, 11]) {
    silhouette.rect(x + dx - 2, 12, 5, 14, tide[6]);
    silhouette.oval(x + dx, 25, 2, 2, tide[6]);
  }
  silhouette.rect(x - 18, 30, 37, 4, glass[3]);
  shape(silhouette, glass[3], [[x - 18, 34], [x, 93], [x + 19, 34]]);
  shape(silhouette, tide[5], [[x + 7, 34], [x, 88], [x + 17, 34]]);
  for (const dx of [-16, 16]) {
    silhouette.rect(x + dx - 1, 23, 3, 21, glass[3]);
    silhouette.rect(x + dx, 43, 1, 7, glass[3]);
  }
  silhouette.oval(x, 89, 2, 2, glass[3]);
  silhouette.rect(x - 1, 90, 2, 17, glass[3]);
  silhouette.rect(x - 8, 97, 16, 2, glass[3]);
  const pick = roll(500);
  for (let j = 0; j < 108; j++) {
    const shift = Math.round(1.7 * Math.sin(j * .17)) + (pick(4) ? 0 : pick(6) - 3);
    if (j === 46 || j === 71 || j === 6) continue;
    a.stamp(shift, j, [silhouette.p[j]]);
  }
}

function lane(a) {
  gradient(a, 0, 192, flood);
  for (const x of [142, 175, 198, 226, 238]) {
    for (let j = 0; j < (x === 226 ? 167 : 97); j++) {
      const len = 2 + x % 9 + j / 18;
      const v = Math.max(0, Math.floor(j / 12) - (x % 3 === 1 ? 2 : 1));
      a.rect(x - j * .39, j, len, 1, flood[v]);
    }
  }
  const pick = roll(190);
  for (let x = 92; x < 280; x += 23) {
    const y = 116 + pick(37);
    shape(a, glass[3], [[x - 10, y + 11], [x + 6, y - 10], [x + 28, y + 11]]);
    a.rect(x, y, 23, 80, glass[3]);
    a.rect(x + 13, y - 16, 5, 14, glass[3]);
    for (let j = 0; j < 2; j++) a.rect(x + 3 + j * 9, y + 14, 4, 6, glass[2]);
  }
  shape(a, glass[2], [[80, 68], [159, 119], [159, 192], [76, 192]]);
  shape(a, glass[2], [[313, 59], [206, 132], [206, 192], [315, 192]]);
  for (const x of [136, 220, 232]) {
    const y = x === 136 ? 80 : 102;
    a.rect(x, y, 6, 51, glass[2]);
    a.rect(x - 1, y + 1, 8, 2, glass[1]);
  }
  for (const [x, y] of [[145, 153], [211, 125], [224, 120]]) {
    a.rect(x, y, 7, 42, glass[1]);
    a.rect(x + 1, y + 1, 4, 17, glass[3]);
  }
  for (let i = 0; i < 13; i++) {
    const x = 170 + pick(37), y = 154 + pick(27);
    a.rect(x, y, pick(8), 1, glass[4]);
  }
  shape(a, glass[1], [[116, 167], [180, 191], [228, 163], [244, 192], [105, 192]]);
  a.line(124, 166, 177, 190, glass[4]);
  a.line(195, 183, 234, 162, glass[4]);
  a.rect(212, 160, 4, 25, glass[1]);
  a.rect(211, 161, 6, 2, glass[3]);
  spire(a);
  for (let j = 0; j < 165; j++) {
    const y = pick(85);
    a.rect(106 + pick(147), y, pick(12), 1, flood[Math.max(0, Math.floor(y / 12) + pick(4) - 2)]);
  }
}

function casement(a, x, y, w, h, gap) {
  const top = y + 5;
  a.rect(x - 3, y, w + 6, h, stone[0]);
  a.rect(x - 2, y + 1, w + 4, 3, stone[3]);
  a.rect(x - 1, y + 2, w + 1, 1, stone[5]);
  a.rect(x, top, w, h - 6, glass[3]);
  const pane = Math.round(w / 3);
  for (let i = 0; i < 3; i++) {
    const u = x + i * pane;
    a.rect(u + 1, top, pane - 2, h - 6, glass[(i + 2) % 3]);
    a.rect(u, top, 1, h - 6, glass[5]);
    a.line(u, top + 12, u + pane - 1, top + 3, glass[3]);
    a.line(u, top + 15, u + pane - 1, top + 6, glass[3]);
    a.rect(u, top + 2, pane, 1, glass[4]);
    a.rect(u, top + 5, 3, 3, glass[4]);
  }
  a.rect(x, top + 15, w, 2, stone[0]);
  a.rect(x, top + 17, w, 1, stone[4]);
  if (gap) {
    shape(a, glass[0], [
      [x + 7, top + 9], [x + 15, top + 12], [x + 22, top + 7], [x + 25, top + 16],
      [x + 36, top + 13], [x + 38, top + 29], [x + 31, top + 38], [x + 21, top + 32],
      [x + 15, top + 36], [x + 7, top + 29], [x + 12, top + 19]
    ]);
    a.line(x + 15, top + 12, x + 7, top + 9, glass[6]);
    a.line(x + 13, top + 13, x + 2, top + 4, glass[5]);
    a.line(x + 22, top + 7, x + 25, top + 16, glass[5]);
    a.line(x + 26, top + 16, x + 32, top + 10, glass[4]);
    a.line(x + 36, top + 14, x + w - 1, top + 5, glass[6]);
  }
  a.rect(x - 4, y + h, w + 8, 6, stone[0]);
  a.rect(x - 5, y + h - 1, w + 10, 4, stone[3]);
  a.rect(x - 4, y + h - 1, w + 8, 1, stone[6]);
  a.rect(x + 6, y + h + 1, w - 6, 1, stone[4]);
  a.rect(x - 1, y + h + 3, 5, 5, stone[2]);
  a.rect(x + w - 3, y + h + 3, 5, 5, stone[2]);
}

function shops(a) {
  for (const [x, y, w] of [[-8, -8, 132], [235, 8, 108]]) {
    wall(a, x, y, w, 206, 8, stone.slice(0, 5));
    const u = x < 0 ? 116 : 235;
    a.rect(u, y, 8, 192, stone[1]);
    a.rect(u + 2, y + 1, 3, 192, stone[3]);
    a.rect(u + 3, y + 1, 1, 192, stone[4]);
    for (const j of [16, 112]) {
      const v = j + (x < 0 ? 0 : -14);
      a.rect(x - 8, v - 4, w + 16, 13, stone[0]);
      a.rect(x - 7, v - 2, w + 14, 6, stone[1]);
      a.rect(x - 8, v - 5, w + 16, 1, stone[4]);
      a.rect(x - 3, v + 3, w + 7, 1, stone[3]);
      for (let k = 0; k < w; k += 18) {
        a.rect(x + k, v + 1, 7, 12, stone[0]);
        a.rect(x + k + 1, v + 1, 4, 9, stone[2]);
        a.rect(x + k + 2, v + 2, 1, 4, stone[4]);
      }
    }
    const offset = x > 0 ? -8 : 0;
    for (let i = x + 2; i < x + w - 5; i += 29) {
      a.rect(i, 130 + offset, 26, 64, glass[0]);
      a.oval(i + 13, 135 + offset, 13, 11, glass[0]);
      a.rect(i + 2, 137 + offset, 21, 54, glass[2]);
      a.rect(i + 5, 138 + offset, 17, 52, glass[1]);
      for (let j = 0; j < 3; j++) {
        a.rect(i + 3 + j * 7, 138 + offset, 1, 50, glass[3]);
        a.rect(i + 1, 139 + j * 16 + offset, 22, 2, glass[0]);
      }
      a.rect(i + 24, 131 + offset, 2, 62, stone[3]);
      a.rect(i + 1, 176 + offset, 24, 4, stone[0]);
    }
  }
  casement(a, -20, 40, 54, 53, false);
  casement(a, 55, 40, 48, 53, true);
  casement(a, 252, 29, 42, 49, true);
  casement(a, 310, 29, 42, 49, false);
  for (const [x, y, w] of [[42, 23, 6], [109, 21, 5], [300, 10, 5]]) {
    a.rect(x, y, w, 86, stone[0]);
    a.rect(x + 1, y + 5, 2, 80, stone[2]);
    a.rect(x + 2, y + 5, 1, 67, stone[4]);
  }
  for (const x of [0, 18, 119, 124, 129, 234, 239, 251, 271, 311])
    ivy(a, x, 12 + x % 15, 22 + x % 31, stone);
  for (const x of [37, 72, 81, 87, 118, 235, 241, 250, 294, 312])
    ivy(a, x, (x > 212 ? 88 : 105) + x % 9, 18 + x % 36, stone);
}

function fishmonger(a) {
  a.rect(113, 109, 58, 4, brass[0]);
  a.rect(116, 109, 52, 1, brass[3]);
  a.oval(170, 110, 4, 4, brass[0], false);
  a.oval(170, 110, 3, 3, brass[2], false);
  a.line(119, 126, 140, 110, brass[0]);
  for (const x of [133, 159]) {
    for (let i = 0; i < 4; i++) {
      a.oval(x, 114 + i * 4, 1, 2, brass[0], false);
      a.rect(x, 113 + i * 4, 1, 1, brass[4]);
    }
  }
  a.oval(146, 139, 23, 14, brass[0]);
  a.oval(146, 138, 22, 13, brass[3], false);
  a.oval(146, 138, 19, 11, brass[2], false);
  shape(a, brass[3], [[133, 132], [141, 138], [133, 144]]);
  a.oval(149, 138, 11, 5, brass[3]);
  a.oval(149, 138, 9, 4, brass[4]);
  a.rect(154, 136, 2, 2, brass[0]);
  a.line(147, 133, 142, 130, brass[4]);
  a.rect(142, 142, 10, 1, brass[5]);
}

function trout(a, t) {
  if (t < 120 || t >= 294) return;
  const u = (t - 120) / 174;
  const x = Math.round(76 + 209 * u - 18 * Math.sin(Math.PI * u) + 2 * Math.sin(u * 18));
  const y = Math.round(78 - 17 * u + 4 * Math.sin(u * 8));
  const flick = Math.round(Math.sin(u * 39) * 2);
  const tail = Math.round(9 - 3 * Math.cos(u * 39));
  const ink = silver;
  const width = Math.min(13, 5 + t - 120, 294 - t);
  shape(a, ink[3], [
    [x - width - tail, y - 6 + flick], [x - width + 4, y], [x - width - tail, y + 6 + flick],
    [x - width - tail + 2, y + flick]
  ]);
  a.line(x - width - tail, y - 6 + flick, x - width + 3, y, ink[1]);
  a.line(x - width - tail, y + 6 + flick, x - width + 3, y, ink[5]);
  shape(a, ink[3], [[x - 6, y - 3], [x - 6 + flick, y - 9], [x + 4, y - 3]]);
  a.oval(x, y, width, width < 9 ? 3 : 5, ink[0]);
  a.oval(x, y, width - 1, width < 9 ? 2 : 4, ink[3]);
  a.oval(x + 1, y + 1, width - 2, width < 9 ? 1 : 3, ink[5]);
  a.rect(x - width + 4, y - 2, width, 2, ink[4]);
  a.line(x - width + 1, y - 2, x - 1, y - 5, ink[1]);
  a.rect(x - 7, y, 4, 1, ink[4]);
  a.line(x + 4, y - 2, x + 3, y + 2, ink[3]);
  a.rect(x + width - 6, y - 2, 5, 3, ink[6]);
  a.rect(x + width - 4, y - 2, 2, 2, ink[0]);
  a.line(x - 3, y + 1, x - 7, y + 5 + flick, ink[0]);
  a.line(x - 1, y + 1, x - 5, y + 4 + flick, ink[4]);
  a.rect(x - 1, y - 3, 3 + flick, 1, ink[6]);
  a.rect(x + 4, y + 2, 2, 1, ink[6]);
  if (t > 130) {
    for (let i = 0; i < 13; i++) {
      const life = (t + 13 * i) % 61;
      if (life > t - 128) continue;
      const j = y - life * life / 110 + 2 * (i % 5);
      const k = x - life - 16 + 4 * Math.sin(i + t * .1);
      if (k < 70) continue;
      a.rect(k, j, 1 + i % 2, 1, tide[7 + i % 3]);
      if (i % 4 === 2) a.rect(k + 1, j + 1, 1, 1, tide[4]);
    }
  }
}

function wake(a, t, background) {
  const travel = (t - 190) * .85;
  if (travel <= 0) return;
  for (let y = 10; y <= 107; y++) {
    const radius = travel - Math.abs(y - 69);
    if (radius < 0) continue;
    const strength = smooth(radius / 10) * (1 - smooth((radius - 23) / 56));
    const shift = Math.round((Math.sin(radius * .33) * 11 + Math.sin(radius * .7) * 4) * strength);
    for (let x = 148; x <= 227; x++) {
      const amount = Math.round(shift * smooth((38 - Math.abs(x - 185)) / 22));
      if (amount) a.rect(x, y, 1, 1, background.p[y][x + amount]);
    }
  }
  const reach = 47 * smooth(travel / 74);
  if (travel < 74) {
    const radius = Math.max(1, Math.round(reach * .32));
    a.oval(188, 69, Math.round(reach), radius, tide[6], false);
    if (travel < 56)
      a.line(188 - .23 * reach, 69 + radius, 188 + .16 * reach, 69 + radius, tide[8]);
  }
}

export function submerged(a, animate) {
  lane(a);
  shops(a);
  behindGlass(a);
  fishmonger(a);
  shafts(a);
  animate('silt', [76, 0, 176], 6, 1, (f, t) => {
    const pick = roll(882);
    for (let i = 0; i < 66; i++) {
      const x = 83 + pick(152) + Math.sin(t * .015 + i) * 5;
      const y = (pick(180) + 180 - t * (.02 + .04 * (i % 4))) % 180;
      f.rect(x, y, 1 + +(i % 6 === 0), 1, tide[3 + i % 5]);
    }
    ripples(f, t, [131, 0, 92, 63], tide.slice(5, 8), 33);
  });
  animate('wake', [124, 0, 128], 3, 2, (f, t) => wake(f, t, a));
  animate('silver', [62, 0, 192], 3, 3, trout);
  animate('vanish', [254, 24, 64], 3, 3, (f, t) => {
    trout(f, t);
    if (t > 251) {
      // The fish slips behind the jagged right edge of the second opening.
      for (let j = 36; j < 81; j++) f.rect(278 - Math.abs(60 - j), j, 32, 1, '.');
    }
  });
}

function behindGlass(a) {
  // A dim heap of wares in the last intact compartments, lit from above.
  const pick = roll(198);
  for (const [x, y] of [[1, 150], [31, 166], [65, 169], [87, 152], [245, 142], [303, 142]]) {
    for (let i = 0; i < 3; i++) {
      const j = y - pick(4);
      const u = x + i * 5;
      a.rect(u, j, 2, y + 4 - j, glass[4]);
      a.rect(u - 1, j + 2, 4, 3, glass[3]);
      a.rect(u - 1, j + 2, 1, 2, glass[5]);
      a.rect(u, j - 1, 2, 1, brass[3]);
    }
    a.rect(x - 3, y + 5, 20, 1, glass[4]);
  }
  for (const [x, y] of [
           [11, 76], [29, 54], [71, 58], [14, 146], [48, 147], [92, 175], [108, 143], [258, 135],
           [287, 155], [305, 139]]) {
    const n = Math.min(7, pick(5) + 2);
    a.line(x, y, x - n, y + 8, glass[4]);
    a.line(x - 5, y + 9, x, y + 2, glass[3]);
    a.rect(x, y, 1, 2, glass[6]);
  }
  // Crooked shutters and slack cords break up the two shop fronts.
  shape(a, stone[0], [[281, 33], [297, 34], [301, 77], [284, 78]]);
  for (let j = 0; j < 10; j++) {
    const u = 283 + Math.floor(j * .31), y = 35 + j * 4;
    a.rect(u, y, 13, 3, stone[2]);
    a.rect(u, y, 13, 1, stone[4]);
    a.rect(u + 1, y, 1, 1, brass[4]);
  }
  for (const x of [261, 270, 284, 296, 313]) {
    const h = 2 * (x % 9) + 2;
    a.line(x, 101, x - 3, 101 + h, stone[0]);
    a.line(x + 1, 101, x - 2, 101 + h, brass[2]);
    a.rect(x - 4, 100 + h, 5, 3, stone[1]);
  }
  // Weed on the near parapets.
  for (const x of [0, 21, 64, 101, 240, 278, 316]) {
    for (let i = 0; i < 18; i++) {
      const u = x + pick(15) - 7;
      const h = 6 + pick(29);
      for (let j = 0; j < h; j++) {
        const d = 3 * Math.sin(j * .18 + i) + .11 * j * (i % 5 - 2);
        a.rect(u + d, 191 - j, 1 + (j < h * .8 ? 2 : 0), 1, stone[i % 3]);
        if (j > h * .33 && i % 4 === 1) a.rect(u + d, 191 - j, 1, 1, stone[4]);
      }
    }
  }
}

// Grazing light picks out the cracked glass and the leading edges of stone sills.
function shafts(a) {
  const pick = roll(155);
  for (const [u, w, h] of [
           [53, 5, 136], [79, 14, 108], [91, 4, 107], [129, 25, 173], [304, 21, 182],
           [313, 12, 144], [264, 9, 119], [349, 22, 111]]) {
    for (let y = 0; y < h; y++) {
      const start = Math.round(u - y * .42 + Math.sin(.08 * y));
      for (let x = start; x < start + w; x++) {
        const color = a.p[y][x];
        const tones = stone.includes(color) ? stone : glass;
        const level = tones.indexOf(color);
        if (level < 1 || level > 4 || (x > 132 && x < 232)) continue;
        a.rect(x, y, 1, 1, tones[level + 1]);
      }
    }
  }
  for (const [x, y] of [
           [56, 92], [259, 77], [4, 92], [79, 42], [276, 84], [28, 107], [59, 107], [230, 93],
           [251, 93], [131, 109]]) {
    const w = 3 + pick(7);
    a.rect(x, y, w, 1, glass[6]);
    a.rect(x, y, 2, 1, glass[7]);
  }
}

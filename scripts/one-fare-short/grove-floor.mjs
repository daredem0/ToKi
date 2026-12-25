// Lay out the two banks of the stream around the fig. The row below the
// shrine doubles back. The root bridge is the only opening in the east bank.
import {bloom, fern, grain, tuft, vine} from './grove-plants.mjs';
import {paints, roll} from './prologue-brushes.mjs';

export const width = 96, height = 48;
const stones = paints('152b34 1e3741 29434e 355260 44616a 54737b 668889 83a39a a9c298');
const grass = paints('123a36 21453d 305343 3e6047 527949 6a8b57 8eaa6a bbbf7c');
const boards = paints('1f242a 342e2d 493a34 5f4b3b 725c44 867251 9f865f c1a774');
const floor = Array.from({length: height}, () => Array(width).fill(''));
function pavement(x, y, w, h, material = 'stone') {
  for (let j = y; j < y + h; j++) floor[j].fill(material, x, x + w);
}
function landing(x, y, w, h, material) {
  pavement(x + 1, y, w - 2, h, material);
  pavement(x, y + 1, w, h - 2, material);
}

// The old water stair, fig and lower arcade.
landing(3, 28, 17, 6);
pavement(9, 28, 1, 1, '');
pavement(12, 29, 25, 4, 'loam');
landing(24, 28, 12, 8, 'loam');
pavement(34, 30, 7, 3, 'deck');
landing(38, 28, 9, 6);
pavement(43, 22, 3, 10);
landing(42, 20, 19, 5);
pavement(57, 21, 3, 7, 'loam');
pavement(58, 25, 5, 4, 'loam');
pavement(60, 26, 3, 7, 'loam');
// The spray cave, the high road and the shrine.
pavement(6, 21, 3, 10, 'loam');
landing(5, 20, 18, 4);
pavement(17, 23, 5, 2, 'deck');
pavement(16, 12, 3, 11, 'deck');
landing(13, 8, 11, 7);
pavement(22, 9, 6, 3, 'loam');
pavement(27, 9, 7, 3, 'deck');
landing(33, 8, 10, 5, 'loam');
pavement(41, 9, 6, 3);
landing(43, 7, 9, 6);
pavement(47, 7, 1, 2, '');
pavement(46, 12, 3, 9, 'deck');
// A handful of boards leads over the north arm to the camp.
pavement(57, 12, 3, 10, 'deck');
pavement(58, 12, 9, 3, 'loam');
landing(61, 9, 10, 6, 'loam');
pavement(66, 10, 8, 3, 'loam');
pavement(72, 10, 3, 20, 'deck');
landing(69, 18, 6, 6);
pavement(72, 26, 3, 8);
landing(59, 31, 16, 5);
pavement(61, 32, 14, 2);
pavement(75, 32, 4, 2, 'roots');
// Broken gutter and the last surviving gate.
landing(79, 30, 12, 6);
pavement(87, 14, 3, 18);
landing(86, 21, 6, 5, 'loam');
landing(84, 12, 9, 6);
pavement(90, 13, 3, 3);
export const ground = (x, y) => floor[y]?.[x] ?? '';
export const bank = (x, y) => ground(x, y) && ground(x, y) !== 'roots';

function paving(a, x, y, pick, earth) {
  const u = x * 16, v = y * 16;
  const warm = 1 + Math.sin(.28 * x + .54 * y) + Math.cos(.55 * x - .62 * y);
  const c = earth ? grass : stones;
  const shade = Math.round(Math.max(0, Math.min(2, warm)));
  a.rect(u, v, 16, 16, c[1 + shade]);
  if (earth)
    for (let i = 0; i < 36; i++) {
      const ink = c[1 + shade + pick(3)];
      a.rect(u + pick(14), v + pick(15), 1 + pick(3), 1 + pick(2), ink);
    }
  const h = 7 + pick(3);
  for (const [dy, d] of [[0, h], [h, 16 - h]]) {
    const split = pick(10) + 3;
    const pattern = pick(3) === 0 ? [[0, 16]] : [[0, split], [split, 16 - split]];
    for (const [dx, w] of pattern) {
      if (earth && pick(5) < 2) continue;
      const material = earth && pick(3) ? grass : stones;
      const mid = 2 + pick(2) + shade;
      const edge = material[mid + 1];
      const left = u + dx, top = v + dy;
      a.rect(left, top, w, d, material[1]);
      a.rect(left, top, w - 1, d - 1, material[mid]);
      a.rect(left + 1, top, w - 3, 1, edge);
      a.rect(left, top + 1, 1, d - 3, edge);
      a.rect(left + 1, top + d - 2, w - 2, 1, material[mid - 1]);
      if (pick(2) === 0) a.rect(left + 1, top + 1, pick(w - 2), 1, edge);
      if (pick(3) === 0) a.rect(left + 2, top + 2, 1, 1, material[mid + 2]);
      if (pick(4) === 1) a.rect(left, top, 2, 2, material[1]);
    }
  }
  const m = earth ? 8 : 3;
  for (let i = 0; i < m; i++) {
    const j = pick(14), k = pick(15);
    a.rect(u + j, v + k, 1 + pick(3), 1, grass[2 + pick(3)]);
    if (pick(4) === 0) a.rect(u + j + 1, v + k - 1, 1, 1, grass[5 + pick(2)]);
  }
}

function deck(a, x, y, pick) {
  const north = ground(x, y + 1) === 'deck' || ground(x, y - 1) === 'deck';
  const u = 16 * x, v = 16 * y;
  a.rect(u, v, 16, 16, boards[0]);
  for (let i = 0; i < 16; i += 8) {
    const mid = 2 + pick(3);
    const board = (x, y, w, h, t) =>
        north ? a.rect(u + x, v + y, w, h, boards[t]) : a.rect(u + y, v + x, h, w, boards[t]);
    board(0, i, 16, 7, mid);
    board(1, i + 1, 14, 1, mid + 1);
    board(2, i + 3, pick(10), 1, mid - 1);
    board(3, i + 5, pick(11), 1, mid + 1);
    board(1, i + 1, 1, 1, 7);
    board(14, i + 3, 1, 1, 0);
    if (pick(3) === 1) board(5, i, 4, 1, mid + 2);
  }
}

function trim(a, x, y, pick) {
  const u = x * 16, v = y * 16;
  const wood = ground(x, y) === 'deck';
  if (!ground(x, y - 1)) {
    a.rect(u, v, 16, 2, wood ? 'K' : 'G');
    a.rect(u, v, 15, 1, wood ? 'B' : 'q');
    if (!wood && pick(5)) tuft(a, u + 6, v, 6, 'EFGH');
    if (!wood && !pick(4)) bloom(a, u + 8, v - 1);
  }
  if (!ground(x, y + 1)) {
    a.rect(u, v + 15, 16, 8, 'A');
    a.rect(u + 1, v + 16, 14, 5, wood ? 'S' : 's');
    a.rect(u + 1, v + 16, 13, 1, wood ? 'K' : 'a');
    a.rect(u + 1, v + 13, 14, 1, wood ? 'J' : 'd');
    if (!pick(3)) vine(a, u + 6, v + 14, 11, 1, 'CEFG');
    if (!wood && pick(3) === 1) fern(a, u + 9, v + 18, 10, 0, 'EFGH');
  }
  for (const sign of [-1, 1]) {
    if (ground(x + sign, y)) continue;
    const edge = u + (sign < 0 ? 0 : 14);
    a.rect(edge, v, 2, 16, wood ? 'k' : 'A');
    a.rect(edge + (sign < 0 ? 2 : -1), v, 1, 15, wood ? 'B' : 'p');
    if (wood && (y % 2 === 0)) {
      a.rect(edge - 2, v, 6, 9, 'n');
      a.rect(edge - 1, v + 1, 4, 6, 'K');
      a.rect(edge - 1, v + 1, 4, 2, 'J');
    } else if (!wood && pick(3) === 1)
      tuft(a, edge, v + 7, 6, 'EFGH');
  }
}

export function banks(a) {
  for (let y = 0; y < height; y++)
    for (let x = 0; x < width; x++) {
      if (!bank(x, y)) continue;
      const pick = roll(grain(x * 3, y + 1) * 1e9);
      const soil = ground(x, y);
      if (soil === 'deck')
        deck(a, x, y, pick);
      else
        paving(a, x, y, pick, soil === 'loam');
    }
  for (let y = 0; y < height; y++)
    for (let x = 0; x < width; x++)
      if (bank(x, y)) trim(a, x, y, roll(grain(x, y) * 1e9));
}

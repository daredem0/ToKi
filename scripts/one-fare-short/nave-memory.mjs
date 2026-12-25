// Pip's memory is a vignette in the playfield, never a scene switch.
// Keep the two outlines independent. Pip's sleeve rises. Kit's grip slips.
import {Art, atlas} from './pixels.mjs';
import {iron, oak, roll, smooth} from './prologue-brushes.mjs';
import {rooftops} from './prologue-linen.mjs';

function gutter(a) {
  const rand = roll(345);
  for (let x = 0; x < 176; x++) {
    const y = 44 + Math.round((80 - x) * .06);
    const broken = x > 136 && x < 144;
    a.rect(x, y, 1, 80 - y, iron[0]);
    if (broken) continue;
    for (let h = 0; h < 19; h++) {
      const c = [0, 5, 7, 5, 4, 0, 2, 2, 2, 3, 3, 3, 1, 1, 1, 1, 0, 2, 1][h];
      a.rect(x, y + h, 1, 1, iron[c + (!rand(11) ? 1 : 0)]);
    }
    if (!rand(5)) a.rect(x, y + 7, 1, rand(6), iron[4]);
    if (x % 37 < 5) {
      a.rect(x, y - 1, 1, 18, iron[[0, 6, 5, 3, 1][x % 37]]);
      if (x % 37 === 1) a.rect(x, y + 10, 1, 1, oak[8]);
    }
  }
}

function grip(a, x, y, pip, lift) {
  const sign = pip ? -1 : 1;
  const sleeve = pip ? 'imhhmtuuw' : 'iJyzzJBBk';
  // Wet cuff and gathered folds, seen below the lip of the gutter.
  for (let j = 0; j < 42; j++) {
    for (let i = 0; i < 18; i++) {
      const left = x + sign * Math.round(j * .21);
      const v = 1 + Math.floor((i + j * .25) / 2) % 8;
      const c = i === 0 || i === 17 ? 'i' : j % 15 === 0 ? sleeve[8] : sleeve[v];
      a.rect(left + i, y + 9 + j, 1, 1, c);
    }
  }
  a.rect(x - 1, y + 10, 20, 7, 'i');
  a.rect(x, y + 10, 18, 5, sleeve[5]);
  a.rect(x, y + 11, 16, 2, sleeve[3]);
  // Four fingers curl around the metal. The right edge of the palm
  // disappears behind the coat when the child is pulled upwards.
  a.rect(x, y, 18, 11, oak[0]);
  a.rect(x + 1, y + 1, 16, 9, oak[5]);
  for (let i = 0; i < 4; i++) {
    const u = x + 1 + 4 * i;
    const top = y - 5 + [3, 0, 1, 4][i] + (!pip && lift > 26 ? i : 0);
    a.rect(u, top, 5, y + 5 - top, oak[1]);
    a.rect(u + 1, top, 3, y + 4 - top, oak[6]);
    a.rect(u + 1, top, 2, 2, oak[8]);
    a.rect(u + 1, y + 1, 3, 1, oak[4]);
    a.rect(u + 2, top + 2, 2, 2, oak[7]);
  }
  a.rect(x + (pip ? 0 : 15), y + 5, 4, 4, oak[6]);
  a.rect(x + (pip ? 1 : 16), y + 5, 2, 2, oak[8]);
}

function flashback(sky, i) {
  const a = new Art(176, 176);
  a.stamp(0, 0, sky.p.slice(5, 79).map(row => row.slice(144, 320)));
  gutter(a);
  const lift = smooth((i - 12) / 12);
  grip(a, 47, 45 + Math.round(smooth((i - 24) / 7) * 6), false, i);
  if (i < 24) grip(a, 109 + Math.round(9 * lift), 41 - Math.round(93 * lift), true, i);
  const rand = roll(4373);
  for (let j = 0; j < 93; j++) {
    const x = (rand(173) + 517 - i * 2) % 173;
    const y = (rand(77) + i * (7 + rand(4))) % 77;
    const len = 2 + rand(5);
    a.line(x, y, x - 2, y + len, iron[4 + rand(4)]);
    if (y > 39 && y < 45) a.rect(x - 2, y, 3, 1, 'c');
  }
  // Cropped to a letterbox; the lower transparent rows preserve Kit and
  // keep every combat icon in view. Tile atlases use square cells.
  a.rect(0, 76, 176, 100, '.');
  const edge = Math.round(32 * (1 - smooth(i / 3)));
  for (const [y, h] of [[0, 3 + edge], [73 - edge, 3 + edge]]) a.rect(0, y, 176, h, iron[0]);
  for (const x of [0, 173]) a.rect(x, 0, 3, 76, iron[0]);
  for (const y of [2, 73]) a.rect(7, y, 162, 1, iron[5]);
  for (const x of [2, 173]) {
    a.rect(x, 6, 1, 64, iron[5]);
    for (const y of [2, 73]) a.stamp(x - 2, y - 2, '..J.. .JyJ. JyezJ .JyJ. ..J..');
  }
  return a;
}

export function buildMemory() {
  const sky = new Art(320, 192);
  rooftops(sky, () => {});
  const frames = {};
  for (let i = 0; i < 32; i++) frames['roof' + i] = flashback(sky, i);
  atlas('nave_memory', frames, 176, 8);
}

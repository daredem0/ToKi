import {archSteps} from './stairs.mjs';
import {water} from './river.mjs';
import {Art, atlas, json} from './pixels.mjs';

function moss(a, x, y, length) {
  a.rect(x - 2, y, 6, 2, 'o');
  a.rect(x, y, 3, 1, 'p');
  for (let i = 1; i < length; i++) {
    a.rect(x + i % 2, y + i, 2, 1, 'o');
    if (i % 3 === 0) a.rect(x + (i % 2 ? 2 : -1), y + i, 2, 1, 'p');
  }
}
function pillar(a, x, y) {
  a.rect(x - 7, 0, 15, y, 'n');
  for (let j = 0; j < y; j += 9) {
    a.rect(x - 5, j, 11, 8, 'b');
    a.rect(x - 5, j, 2, 7, 'a');
    a.rect(x + 3, j, 3, 8, 's');
    a.rect(x - 2, j + 1, 1, 6, 's');
    a.rect(x, j, 1, 8, 'a');
  }
  for (const j of [y - 23, y - 20, y - 5, y]) {
    a.rect(x - 8, j, 17, 5, 'n');
    a.rect(x - 7, j, 15, 3, 'b');
    a.rect(x - 7, j, 10, 1, 'd');
    a.rect(x - 5, j, 3, 1, 'l');
    a.rect(x - 5, j + 1, 2, 2, 'a');
    a.rect(x + 5, j + 1, 3, 2, 's');
  }
  moss(a, x - 6, y - 23, 9);
}
export function arcade(stairs) {
  const w = stairs ? 80 : 64, x = w / 2, y = 26, r = stairs ? 21 : 15;
  const a = new Art(w, 48);
  a.rect(0, 0, w, 48, 'v');
  for (let j = 0; j < 6; j++)
    for (let k = -1; k <= 5; k++) {
      const left = k * 15 + 7 * (j % 2);
      a.rect(left, j * 8, 14, 7, (j * 3 + k) % 4 ? 's' : 'b');
      a.rect(left, j * 8, 8, 1, 'b');
      a.rect(left + 2, j * 8 + 5, 4, 2, 'v');
    }
  for (let i = -r - 10; i <= r + 10; i++)
    for (let j = -y; j <= 0; j++) {
      const d = Math.hypot(i, j), t = Math.atan2(j, i) * 13;
      if (d > r + 10) continue;
      const seam = Math.abs(Math.sin(t)) < 0.24;
      let c = d < r - 6 ? 'i' :
          d < r - 5     ? 'b' :
          d < r - 1     ? 'v' :
          d < r         ? 'i' :
          d < r + 1     ? 'd' :
          d < r + 2     ? 'b' :
          seam          ? 'v' :
          d < r + 6     ? (Math.cos(t) > 0 ? 'b' : 'a') :
          d < r + 7     ? 's' :
          d < r + 8     ? 'd' :
          d < r + 9     ? 'a' :
                          'v';
      a.rect(x + i, y + j, 1, 1, c);
    }
  a.rect(x - r + 1, y, r * 2 - 1, 20, 'v');
  a.rect(x - r + 6, y, r * 2 - 11, 19, 'i');
  for (const s of [-1, 1]) {
    const cx = x + s * (r + 3);
    a.rect(cx - 3, y, 7, 18, 'b');
    a.rect(cx - 1, y, 2, 18, 'a');
    a.rect(cx + 2, y, 1, 18, 's');
    for (const z of [y - 2, y + 2, 39, 42]) {
      a.rect(cx - 5, z, 11, 3, 's');
      a.rect(cx - 5, z, 10, 1, z === 42 ? 'l' : 'd');
      a.rect(cx - 2, z + 1, 4, 1, 'a');
    }
    pillar(a, x + s * w / 2, 41);
  }
  a.stamp(x - 4, y - r - 7, 'bbbbbbbbb .aaaddda. .aaaddaab ..aaadab. ..baaaa.. ...bbb...');
  if (stairs) {
    a.stamp(x - 15, 10, archSteps().p);
    a.rect(x - 15, 34, 31, 14, 'a');
    a.rect(x - 15, 34, 31, 1, 'l');
    a.rect(x - 15, 38, 31, 1, 's');
    a.rect(x - 15, 39, 31, 7, 'd');
    a.rect(x - 8, 39, 1, 7, 'b');
    a.rect(x + 7, 39, 1, 7, 'b');
    for (const dx of [-17, 17]) {
      a.rect(x + dx - 1, 19, 3, 20, 's');
      a.stamp(x + dx - 3, 19, '...h... ..hfh.. ..hfh.. .mhfhm. ..mmm.. iaaaaai .isdsi. ..iai..');
      a.rect(x + dx, 27, 1, 9, 'l');
    }
  } else {
    for (const dx of [-6, 0, 6]) {
      a.rect(x + dx - 1, y - 3, 3, 21, 'n');
      a.rect(x + dx - 1, y - 3, 1, 18, 's');
    }
    a.rect(x - r + 6, y + 7, 2 * r - 11, 2, 's');
    for (let i = 0; i < 5; i++) {
      const left = x - 13 + i * 5, h = [9, 4, 6, 8, 13][i];
      a.rect(left, 45 - h, 5, h, 'v');
      a.rect(left, 45 - h, 4, h, 'b');
      a.rect(left, 45 - h, 4, 1, 'd');
      a.rect(left + 2, 46 - h, 1, h - 2, 's');
    }
  }
  for (const dx of [-r - 5, r + 4]) moss(a, x + dx, 26, dx > 0 ? 6 : 11);
  return a;
}
export function paving(k) {
  const a = new Art(16, 16);
  a.rect(0, 0, 16, 16, 'b');
  const joints = [[0, 8], [9, 3], [5, 11], [1, 6], [12, 3]];
  for (let j = 0; j < 2; j++) {
    const y = j * 8, x = joints[k][j];
    a.rect(0, y, 16, 7, 'a');
    a.rect(x, y, 1, 7, 'b');
    a.rect(x + 1, y, 6, 1, 'd');
    a.rect(x - 2, y + 6, 3, 1, 'b');
  }
  if (k === 1) a.stamp(4, 4, 'bb.. .bb. ..b. ..bb ..b.');
  if (k === 2) a.stamp(3, 10, '.......dd. ...ddll... .ddddd.... ddd...b...');
  if (k === 3) moss(a, 11, 8, 4);
  return a;
}
export function ledge(near, k) {
  const a = paving(k);
  const y = near ? 0 : 10;
  a.rect(0, y, 16, 6, 's');
  a.rect(0, y, 15, 4, 'd');
  a.rect(1, y, 13, 1, 'l');
  a.rect(2, y, 4, 1, 'g');
  a.rect(9, y + 3, 6, 1, 'a');
  a.rect(5, y + 4, 6, 1, 'b');
  if (k === 2) moss(a, 3, y + 1, 6);
  return a;
}
export function foreground() {
  const a = new Art(48, 32);
  a.rect(0, 0, 48, 32, 'i');
  for (let i = 0; i < 3; i++) {
    a.rect(i * 16, 0, 15, 11, 'v');
    a.rect(i * 16, 0, 15, 5, 'b');
    a.rect(i * 16 + 1, 0, 13, 1, 'd');
    a.rect(i * 16 + 2, 1, 3, 2, 'a');
  }
  for (let x = 0; x < 48; x++) {
    const h = Math.round(Math.sqrt(Math.max(0, 21 ** 2 - (x - 24) ** 2)));
    a.rect(x, 32 - h, 1, h, 'n');
    a.rect(x, 36 - h, 1, h, 'i');
  }
  a.rect(0, 6, 9, 26, 's');
  a.rect(1, 6, 3, 26, 'b');
  a.rect(0, 5, 11, 3, 'b');
  a.rect(0, 5, 10, 1, 'a');
  moss(a, 9, 4, 11);
  moss(a, 33, 1, 6);
  return a;
}
export function buildAbbey() {
  const bank = {}, cells = [], entries = {};
  const add = (name, art, solid) => {
    const key = 'abbey/tile/' + name;
    if (!bank[name]) {
      art.solid = solid;
      bank[name] = art;
      entries[key] = { atlas_name: 'abbey.json', kind: 'tile', source_name: name }
    }
    return key;
  };
  const stair = arcade(true), bay = arcade(false), edge = foreground();
  for (let y = 0; y < 12; y++)
    for (let x = 0; x < 20; x++) {
      const k = (17 * x + 7 * y + 3 * x * y) % 5, blocked = x === 0 || x === 19;
      const tile = (name, art, solid) => cells.push(add(name, art, solid));
      if (y < 3) {
        const special = x >= 8 && x <= 12, part = special ? x - 8 : (x < 8 ? x : x - 13) % 4;
        const solid = !special || y === 0 || (y === 1 && x !== 10) || Math.abs(x - 10) > 1;
        tile(
            (special ? 'vestry' : 'arcade') + '_' + part + '_' + y,
            (special ? stair : bay).tile(part * 16, y * 16), solid);
      } else if (y >= 10) {
        tile('parapet_' + x % 3 + '_' + y, edge.tile(16 * (x % 3), 16 * (y - 10)), true);
      } else if (y === 3 || y === 7 && x >= 5) {
        tile(
            (y === 3 ? 'north' : 'south') + k % 3 + (blocked ? '_end' : ''), ledge(y === 7, k % 3),
            blocked);
      } else if (y < 7 || x < 5) {
        const channel = x >= 9 && x <= 11;
        const t = y === 4 ? (x % 4 === 0 || x % 4 === 3 ? 3 : 4) : k % 3;
        tile((channel ? 'ford' : 'river') + t, water(t), !channel);
      } else
        tile('slate' + k + (blocked ? '_end' : ''), paving(k), blocked);
    }
  atlas('abbey', bank, 16, 12);
  json('../tilesets/floodplain', {tile_size: [16, 16], entries});
  json('../tilemaps/quay', {
    size: [20, 12],
    tile_size: [16, 16],
    tileset: 'floodplain.json',
    layers: [{
      name: 'Widow’s Quay',
      tiles: cells,
      collision_enabled: true,
      visible: true,
      above_entities: false
    }]
  });
}

// The laundry is built from the quay's stone, under a broken gallery of tall lancets.
import {arcade, foreground, ledge, paving} from './abbey.mjs';
import {buildLinen} from './linen.mjs';
import {Art, atlas, json, objects} from './pixels.mjs';
import {northSteps} from './stairs.mjs';
import {water} from './river.mjs';

function windowBay() {
  const panel = arcade(false);
  for (let x = 19; x <= 45; x++) {
    const dx = Math.abs(x - 32);
    const top = 11 + Math.ceil(dx * dx / 17);
    panel.rect(x, top, 1, 39 - top, 't');
    panel.rect(x, top + 2, 1, 31 - top, dx > 10 ? 'u' : 'm');
    panel.rect(x, top + 4, 1, 22 - top, 'h');
  }
  for (const x of [25, 32, 39]) {
    panel.rect(x - 1, 12 + Math.abs(32 - x), 3, 27 - Math.abs(32 - x), 's');
    panel.rect(x, 14 + Math.abs(32 - x), 1, 23 - Math.abs(32 - x), 'v');
  }
  panel.rect(18, 28, 29, 2, 'v');
  panel.stamp(28, 16, '....h.... ...hmh... ..hmmmh.. .hmhfhmh. ..hmmmh.. ...hmh... ....h....');
  panel.rect(15, 39, 34, 2, 'l');
  panel.rect(15, 41, 34, 5, 'b');
  panel.rect(17, 42, 29, 2, 'a');
  return panel;
}
function basin(x, y) {
  if (x <= 5 || y >= 13) return false;
  if (x >= 21) return y < 6 || y === 12;
  return y >= 6 && y < 13 || x >= 17;
}
function tileBank() {
  const bank = {}, entries = {}, tiles = [];
  const place = (name, a, solid = true) => {
    const key = 'laundry/tile/' + name;
    if (!bank[name]) {
      a.solid = solid;
      bank[name] = a;
      entries[key] = {atlas_name: 'laundry.json', kind: 'tile', source_name: name};
    }
    tiles.push(key);
  };
  const bay = windowBay(), arch = arcade(false), edge = foreground(), stairs = northSteps();
  for (let y = 0; y < 18; y++)
    for (let x = 0; x < 30; x++) {
      const k = (17 * x + 7 * y + 3 * x * y) % 5;
      if (y < 3) {
        const glazed = Math.floor(x / 4) % 3 !== 0;
        place(
            (glazed ? 'light' : 'dark') + x % 4 + '_' + y,
            (glazed ? bay : arch).tile(x % 4 * 16, y * 16));
      } else if (y >= 16)
        place('lip' + x % 3 + '_' + y, edge.tile(16 * (x % 3), 16 * (y - 16)));
      else if (x === 0 || x === 29) {
        const a = paving(k);
        a.rect(1, 0, 14, 16, 'v');
        a.rect(3, 0, 11, 15, 's');
        a.rect(4, 0, 1, 15, 'd');
        a.rect(6, 0, 6, 14, 'b');
        place('buttress' + k, a);
      } else if (y >= 6 && y <= 7 && x >= 25 && x <= 27) {
        place('drain' + x + '_' + y, stairs.tile((x - 25) * 16, (y - 6) * 16), false);
      } else if (basin(x, y)) {
        const recess = y === 7 && x >= 12 && x <= 14;
        const channel = recess || x <= 20 && y >= 8 && y <= 10;
        // A continuous surface until the bridge lifts. The banks already have a stone lip.
        place((channel ? 'submerged' : 'pool') + k, water(k % 3), !channel);
      } else if (y === 3 || y === 13 || y === 6) {
        place('ledge' + k, ledge(true, k % 3), false);
      } else if (y === 5 || y === 15 || y === 11 && x >= 21) {
        place('edge' + k, ledge(false, k % 3), false);
      } else
        place('slate' + k, paving(k), false);
    }
  atlas('laundry', bank, 16, 12);
  json('../tilesets/troughs', {tile_size: [16, 16], entries});
  json('../tilemaps/wash', {
    size: [30, 18],
    tile_size: [16, 16],
    tileset: 'troughs.json',
    layers: [
      {name: 'The Wash House', tiles, collision_enabled: true, visible: true, above_entities: false}
    ]
  });
}
function bridge(surf) {
  const a = new Art(48, 48);
  for (let x = 0; x < 48; x += 16)
    for (let y = 0; y < 48; y += 16) {
      a.rect(x, y, 16, 16, 'w');
      a.rect(x + 1, y + 1, 15, 13, surf ? 'f' : y === 16 ? 'm' : 'u');
      a.rect(x + 1, y + 1, 14, 11, surf ? 'h' : y === 16 ? 'h' : 'm');
      a.rect(x + 2, y, 12, 1, surf ? 'f' : 'h');
      a.stamp(
          x + 5, y + 3,
          y === 16 ? '..m.. .m.m. m.f.m .m.m. ..m..' : '...u. ..u.. .u... .u.u. ..u..');
      if (surf)
        for (let j = 0; j < 8; j++) a.rect(x + j * 2, y + ((x + 3 * j) % 13), 1, 3, 'f');
    }
  for (const y of [0, 45])
    for (let x = 0; x < 48; x += 8) {
      a.rect(x, y, 7, 3, 't');
      a.rect(x, y, 6, 1, 'h');
    }
  return a;
}
// The north side step surfaces on the same beat as its span.
function refuge() {
  const a = new Art(48, 64);
  a.stamp(0, 16, bridge(false).p);
  for (let i = 0; i < 3; i++) a.stamp(i * 16, 0, ledge(true, i).p);
  return a;
}
function warning(stage) {
  const a = new Art(48, 48);
  const radius = [22, 16, 10, 20][stage];
  for (let j = 0; j < 8; j++) {
    const ang = j * Math.PI / 4;
    const x = 24 + 20 * Math.cos(ang), y = 24 + 20 * Math.sin(ang);
    a.rect(x - 1, y - 1, 3, 3, 'i');
    a.rect(x, y, 1, 1, 'z');
  }
  if (stage === 3) {
    for (let i = 0; i < 12; i++) {
      const ang = i * Math.PI / 6;
      for (const k of [6, 14]) {
        const x = 24 + k * Math.cos(ang), y = 24 + k * Math.sin(ang);
        a.line(x, y, x + 7 * Math.cos(ang), y + 7 * Math.sin(ang), 'x');
        a.line(x - 1, y - 1, x + 6 * Math.cos(ang), y + 6 * Math.sin(ang), 'e');
      }
    }
  } else {
    a.oval(24, 24, 21, 21, 'k', false);
    a.oval(24, 24, 20, 20, 'x', false);
    a.oval(24, 24, radius, radius, 'e', false);
    a.oval(24, 24, radius - 1, radius - 1, 'x', false);
    for (const j of [-1, 1]) a.stamp(21, 22 + 16 * j, '...x... ..xxx.. .xxzxx. xxxxxx.', false);
  }
  return a;
}
export function buildLaundry() {
  tileBank();
  objects('weir', {
    span: bridge(false),
    surf: bridge(true),
    refuge: refuge(),
    wide: warning(0),
    close: warning(1),
    last: warning(2),
    burst: warning(3)
  });
  buildLinen();
}

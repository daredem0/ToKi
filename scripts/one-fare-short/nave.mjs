// The cathedral is revealed from south to north. Dry aisles beside the broken pews
// give Kit room to sidestep the rush and circle back around the last guard.
import {arcade, foreground, ledge, paving} from './abbey.mjs';
import {buildCarvings} from './carvings.mjs';
import {buildChoir} from './choir.mjs';
import {northSteps} from './stairs.mjs';
import {Art, atlas, json} from './pixels.mjs';

function rose() {
  const panel = new Art(96, 48);
  for (const x of [-16, 48]) panel.stamp(x, 0, arcade(false).p);
  const cx = 48, cy = 21;
  for (const [r, ink] of [[27, 'i'], [26, 'b'], [24, 'a'], [23, 's'], [21, 'g'], [20, 't']])
    panel.oval(cx, cy, r, r, ink);
  for (let y = 1; y < 42; y++) {
    for (let x = 28; x <= 68; x++) {
      const r = Math.hypot(x - cx, y - cy);
      if (r > 20) continue;
      const petal = Math.abs(Math.sin(Math.atan2(y - cy, x - cx) * 6));
      const c = petal < .22     ? 's' :
          r < 8 || r > 19       ? 'u' :
          r < 13                ? 'h' :
          petal > .82 && r < 17 ? 'f' :
                                  'm';
      panel.rect(x, y, 1, 1, c);
    }
  }
  for (const [r, ink] of [[8, 'v'], [7, 'B'], [6, 'z'], [5, 't']]) panel.oval(cx, cy, r, r, ink);
  panel.stamp(45, 17, '...h... ...f... ..fff.. .hfffh. fffffff .hfffh. ..fff.. ...f... ...h...');
  for (const x of [13, 76]) {
    panel.rect(x, 8, 7, 29, 'n');
    panel.rect(x + 1, 11, 5, 23, 'u');
    panel.rect(x + 2, 14, 3, 18, 'h');
    panel.rect(x, 24, 7, 2, 'v');
  }
  panel.rect(9, 44, 78, 4, 'v');
  panel.rect(10, 44, 76, 1, 'l');
  return panel;
}
function pew() {
  const a = new Art(48, 16);
  a.rect(1, 2, 45, 14, 'n');
  a.rect(2, 1, 43, 9, 'k');
  a.rect(2, 1, 43, 1, 'B');
  a.rect(2, 3, 43, 2, 'S');
  a.rect(3, 8, 42, 4, 'K');
  a.rect(4, 8, 39, 1, 'J');
  a.rect(4, 11, 39, 3, 'k');
  a.stamp(13, 0, '.....a..... ....vnv.... ...bnvvn... ..vnvvvvn.. .nkk..k..n. k....k...kk');
  for (const x of [0, 41]) {
    a.rect(x, 1, 6, 14, 'i');
    a.rect(x + 1, 2, 4, 11, 'S');
    a.rect(x + 1, 2, 1, 9, 'B');
    a.stamp(x, 0, '..cc.. .cBBg. lBzzBg .gBBa. ..aa..');
  }
  return a;
}
function column() {
  const a = new Art(32, 64);
  a.rect(0, 0, 32, 64, 'n');
  for (let y = 0; y < 64; y += 8) {
    a.rect(1, y, 30, 7, 'v');
    a.rect(4, y, 24, 7, 's');
    for (const x of [7, 14, 21]) {
      a.rect(x, y, 4, 7, 'b');
      a.rect(x, y, 1, 7, 'd');
    }
  }
  for (const y of [0, 5, 48, 55]) {
    a.rect(1, y, 30, 6, 'i');
    a.rect(2, y + 1, 28, 4, 'b');
    a.rect(3, y + 1, 25, 1, 'l');
  }
  a.stamp(
      12, 17,
      '....o.... ...pqo... ...qzo... ..qzzqo.. .qzzzzqo. qzzyyyqqo .oqyyqpo. ..oqqpo.. ...opo... ....o....');
  return a;
}
function mosaic(x, k) {
  const a = paving(k);
  if (x === 9 || x === 13) {
    const sx = x === 9 ? 13 : 1;
    a.rect(sx, 0, 2, 16, 'o');
    a.rect(sx, 0, 1, 13, 'q');
    a.stamp(sx - 2, 4, '..a.. .aya. ayzya .aya. ..a..');
  }
  if (x === 11) a.stamp(4, 5, '...l... ..ldl.. .ldadl. ldabadl .ldadl. ..ldl.. ...l...');
  return a;
}
function paintBank(a, k, low) {
  const y = low ? 11 : 0;
  a.rect(0, y, 16, 5, 's');
  a.rect(1, y, 15, 2, 'a');
  a.rect(1, y, 13, 1, 'l');
  a.rect(k * 3, y + 3, 4, 1, 'd');
  if (!low) {
    a.rect(2, 5, 11, 1, 'n');
    a.rect(3 + k, 6, 5, 1, 'R');
    if (k === 1) a.stamp(7, 3, 'opo ..o ..p ... ..u');
  }
}

// Trace the small folds through the whole pool before cutting the sheet.
// Only the stone banks and collision mask follow the tile grid.
function waterShade(along, across) {
  const bend = Math.sin(along * .12 + across * .19) + Math.sin(along * .23 - across * .13) * .45;
  const crest = Math.sin(across * .72 + bend) + Math.cos(along * .17 - across * .42) * .65 +
      Math.sin(along * .09 + across * .33) * .45;
  return crest > 1.22 ? 'R' : crest > .45 ? 'L' : 'r';
}
function pool(width, height) {
  const surface = new Art(width, height);
  const vertical = height > width;
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      surface.rect(x, y, 1, 1, vertical ? waterShade(y, x) : waterShade(x, y));
    }
  }
  return surface;
}
function buildFloor() {
  const bank = {}, entries = {}, tiles = [];
  function place(name, art, solid = true) {
    const id = 'cloister/tile/' + name;
    if (!bank[name]) {
      art.solid = solid;
      bank[name] = art;
      entries[id] = {atlas_name: 'cloister.json', kind: 'tile', source_name: name};
    }
    tiles.push(id);
  }
  const glass = rose(), wall = arcade(false), side = column(), seat = pew();
  const exit = northSteps(), rail = foreground();
  const basin = pool(18 * 16, 4 * 16), aisles = pool(3 * 16, 10 * 16);
  for (let y = 0; y < 30; y++) {
    for (let x = 0; x < 22; x++) {
      const k = (17 * x + 7 * y + 3 * x * y) % 5;
      const seatStart = (y === 6                  ? [6, 13] :
                             y === 15             ? [7, 13] :
                             y === 19 || y === 24 ? [4, 16] :
                             y === 22             ? [5, 15] :
                                                    [])
                            .find(left => x >= left && x < left + 3);
      if (y < 3 && x >= 8 && x < 14)
        place('rose' + x + '_' + y, glass.tile((x - 8) * 16, y * 16));
      else if (y < 3)
        place('wall' + x % 4 + '_' + y, wall.tile(x % 4 * 16, y * 16));
      else if (y >= 28)
        place('rail' + x % 3 + '_' + y, rail.tile(x % 3 * 16, (y - 28) * 16));
      else if (x < 2 || x > 19)
        place('pier' + x % 2 + '_' + y % 4, side.tile(x % 2 * 16, y % 4 * 16));
      else if (seatStart)
        place('pew' + (x - seatStart), seat.tile((x - seatStart) * 16, 0));
      else if (x >= 16 && x <= 18 && y < 5)
        place('steps' + x + '_' + y, exit.tile((x - 16) * 16, (y - 3) * 16), false);
      else if (y >= 9 && y <= 12) {
        const path = x >= 10 && x <= 12;
        const slice = basin.tile((x - 2) * 16, (y - 9) * 16);
        if (y === 9 || y === 12) paintBank(slice, k, y === 12);
        place((path ? 'deep' : 'pool') + x + '_' + y, slice, !path);
      } else if (y >= 18 && (x <= 3 || x >= 19)) {
        const col = x === 19 ? 2 : x - 2;
        place('font' + x + '_' + y, aisles.tile(col * 16, (y - 18) * 16));
      } else if ([3, 8, 13, 27].includes(y))
        place('trim' + k + '_' + y, ledge(y === 13 || y === 3, k % 3), false);
      else if (x >= 9 && x <= 13)
        place('way' + x + '_' + k, mosaic(x, k), false);
      else
        place('slate' + k, paving(k), false);
    }
  }
  atlas('cloister', bank, 16, 12);
  json('../tilesets/cathedral', {tile_size: [16, 16], entries});
  json('../tilemaps/nave', {
    size: [22, 30],
    tile_size: [16, 16],
    tileset: 'cathedral.json',
    layers: [
      {name: 'Sunken Nave', tiles, collision_enabled: true, visible: true, above_entities: false}
    ]
  });
}

export function buildNave() {
  buildFloor();
  buildCarvings();
  buildChoir();
}

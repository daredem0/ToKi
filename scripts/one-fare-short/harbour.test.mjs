import {strict as assert} from 'node:assert';
import {readFileSync as read} from 'node:fs';
import {test} from 'node:test';

const assets = new URL('../../example_project/OneFareShort/assets/', import.meta.url);
const json = path => JSON.parse(read(new URL(path, assets)));

// Follow the actual map → tileset → atlas bindings. A repeated piece of water can
// point at a solid tile from outside the span if the artist deduplicates by colour.
function walkable(map, size) {
  const {layers, tileset, size: actual} = json('tilemaps/' + map + '.json');
  assert.deepEqual(actual, size);
  const {entries} = json('tilesets/' + tileset);
  const [ground] = layers;
  assert(ground.collision_enabled && ground.visible);
  assert.equal(ground.tiles.length, size[0] * size[1]);
  const atlases = {};
  const paths = new Set();
  ground.tiles.forEach((key, index) => {
    const {atlas_name: atlas, source_name: name} = entries[key];
    atlases[atlas] ??= json('sprites/' + atlas);
    const {solid} = atlases[atlas].tiles[name].properties;
    if (!solid) paths.add([index % size[0], Math.floor(index / size[0])].join());
  });
  return paths;
}
function reach(paths, start) {
  const passable = new Set([start.join()]);
  for (const pos of passable) {
    const [x, y] = pos.split(',').map(Number);
    for (const point of [[x - 1, y], [x + 1, y], [x, y - 1], [x, y + 1]]) {
      if (paths.has(point.join())) passable.add(point.join());
    }
  }
  return passable;
}

test('the rail reaches the market, doors and memorial but cannot bypass a sunken road', () => {
  const paths = walkable('harbour', [50, 36]);
  for (let x = 22; x <= 24; x++)
    for (let y = 11; y <= 13; y++) assert(paths.delete([x, y].join()));
  const bank = reach(paths, [24, 29]);
  for (const pos of [[7, 15], [8, 28], [8, 29], [41, 23], [41, 24], [24, 21], [23, 14]])
    assert(bank.has(pos.join()), 'Could not walk to ' + pos);
  assert(!bank.has('23,9'));
  for (let x = 15; x < 20; x++)
    for (let y = 26; y < 31; y++) assert(!paths.has([x, y].join()), 'walked into the ferry');
});

test('both shoulders of the road stay clear to the far stair', () => {
  const paths = walkable('harbour', [50, 36]);
  assert.deepEqual(paths, reach(paths, [24, 29]));
  for (let y = 4; y <= 29; y++)
    for (let x = 22; x <= 24; x++) assert(paths.has([x, y].join()), 'blocked ' + [x, y]);
});

for (const [room, x] of [['cottage', 7], ['boathouse', 12]]) {
  test(room + ' entry clears the mat and the clue is accessible', () => {
    const paths = walkable(room, [20, 12]);
    assert.deepEqual(paths, reach(paths, [10, 8]));
    for (const pos of [[10, 9], [9, 9], [x, 6]]) assert(paths.has(pos.join()));
    assert(!paths.has([x, 5].join()));
  });
}

test('the river mask stops at the mooring and both banks of the bell crossing', async () => {
  const {harbourArt, isHarbourWater} = await import('./harbour.mjs');
  const town = harbourArt();
  for (const [x, y] of [[324, 469], [250, 400], [376, 160], [376, 230], [375, 64]]) {
    assert(!isHarbourWater(town, x, y), 'water painted over ' + [x, y]);
  }
  for (let x = 352; x < 400; x++)
    for (let y = 192; y < 224; y++) assert(isHarbourWater(town, x, y), 'dry gap in channel');
});

test('the village and both interiors contain no transparent tile edges', async () => {
  const {harbourArt} = await import('./harbour.mjs');
  const {palette} = await import('./pixels.mjs');
  const {cottage, boathouse} = await import('./harbour-rooms.mjs');
  for (const [draw, width, height] of [[harbourArt, 800, 576], [cottage, 320, 192], [boathouse, 320, 192]]) {
    const {w, h, p} = draw();
    assert.deepEqual([w, h], [width, height]);
    assert(p.every(row => row.length === width && row.every(t => Object.hasOwn(palette, t))), draw.name);
  }
});

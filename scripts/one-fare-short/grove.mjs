import {readFileSync} from 'node:fs';

import {plaque} from './carvings.mjs';
import {banks, ground, height, width} from './grove-floor.mjs';
import {landmarks, rings} from './grove-gates.mjs';
import {buildPlants, tuft} from './grove-plants.mjs';
import {roots} from './grove-ruins.mjs';
import {buildStream} from './grove-stream.mjs';
import {banyan, waterway, woodland} from './grove-wood.mjs';
import {Art, atlas, json, objects} from './pixels.mjs';

function inscription() {
  const a = new Art(32, 32);
  a.oval(16, 12, 12, 11, 'A');
  a.rect(4, 12, 25, 17, 'A');
  a.oval(16, 12, 10, 9, 'q');
  a.rect(6, 12, 21, 15, 'q');
  a.oval(16, 13, 9, 9, 'p');
  a.rect(7, 13, 19, 14, 'p');
  a.oval(16, 14, 8, 8, 'b');
  a.rect(8, 14, 17, 11, 'b');
  a.stamp(
      11, 7,
      '.....U..... ....UhU.... ....UfU.... ...UfhUU... ...hfhMU... ...UhhMU... ....UMU.... ........... .hh..h..hh. h..hh.hh..h ........... ..hh..hhh.. hh..hh...hh');
  a.rect(2, 25, 29, 6, 'A');
  a.rect(3, 25, 27, 3, 'o');
  a.rect(4, 25, 25, 1, 'q');
  tuft(a, 6, 26, 6);
  tuft(a, 26, 29, 5);
  return a;
}
export function makeTerrain() {
  const a = new Art(width * 16, height * 16);
  woodland(a);
  waterway(a);
  banks(a);
  landmarks(a);
  banyan(a);
  return a;
}
function saveTerrain(a) {
  const tiles = [], images = {}, entries = {}, seen = new Map();
  for (let y = 0; y < height; y++)
    for (let x = 0; x < width; x++) {
      const art = a.tile(16 * x, 16 * y);
      art.solid = !ground(x, y);
      const key = art.solid + art.p.flat().join('');
      if (!seen.has(key)) {
        const name = 'grove_' + x + '_' + y;
        const id = 'grove/tile/' + name;
        seen.set(key, id);
        images[name] = art;
        entries[id] = {atlas_name: 'grove.json', kind: 'tile', source_name: name};
      }
      tiles.push(seen.get(key));
    }
  atlas('grove', images, 16, 72);
  json('../tilesets/rootbed', {tile_size: [16, 16], entries});
  json('../tilemaps/grove', {
    size: [width, height],
    tile_size: [16, 16],
    tileset: 'rootbed.json',
    layers: [{
      name: 'The Drowned Grove',
      tiles,
      collision_enabled: true,
      visible: true,
      above_entities: false
    }]
  });
}
export function buildGrove() {
  buildPlants();
  rings();
  const terrain = makeTerrain();
  const scene =
      new URL('../../example_project/OneFareShort/scenes/03b_Grove.json', import.meta.url);
  const {entities} = JSON.parse(readFileSync(scene, 'utf8'));
  buildStream(terrain, entities);
  saveTerrain(terrain);
  objects('spillways', {
    moon: plaque('moon', false),
    fish: plaque('fish', false),
    reed: plaque('reed', false),
    ...roots(),
    stone: inscription()
  });
}

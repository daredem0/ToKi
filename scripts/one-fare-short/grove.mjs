import {readFileSync} from 'node:fs';

import {plaque} from './carvings.mjs';
import {buildPlants, tuft} from './grove-plants.mjs';
import {courtyard, path, roots, verge} from './grove-ruins.mjs';
import {buildStream} from './grove-stream.mjs';
import {Art, atlas, json, objects} from './pixels.mjs';
import {eastSteps} from './stairs.mjs';

const width = 48, height = 14;
function bank(x, y) {
  if (x < 2 || x >= 47) return false;
  if (x < 13) return y >= 7 && y < 11;
  if (x < 16) return y >= 9 && y < 11;
  if (x < 39) return y >= 8 && y < 12;
  if (x < 43) return false;
  return y >= 8 && y < 12;
}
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
function sockets(a) {
  for (const x of [474, 541]) {
    a.rect(x, 4, 3, 56, 'A');
    a.rect(x, 6, 1, 48, 'p');
  }
  a.rect(464, 53, 88, 24, 'A');
  a.rect(465, 54, 86, 21, 'o');
  a.rect(463, 52, 90, 3, 'p');
  a.rect(464, 52, 88, 1, 'q');
  a.rect(465, 74, 86, 1, 'p');
  for (let i = 0; i < 4; i++) {
    const x = 470 + i * 20;
    a.rect(x, 57, 16, 16, 'A');
    a.rect(x, 57, 16, 1, 'n');
    a.rect(x, 73, 16, 1, 'q');
    for (const sign of [-1, 1]) {
      a.line(x + 8, 60, x + 8 + sign * 4, 65, 'p');
      a.line(x + 8, 69, x + 8 + sign * 4, 65, 'p');
    }
  }
  tuft(a, 465, 55, 7);
  tuft(a, 550, 54, 8);
}
function makeTerrain() {
  const a = new Art(width * 16, height * 16);
  courtyard(a);
  for (let y = 0; y < height; y++)
    for (let x = 0; x < width; x++)
      if (bank(x, y)) path(a, x, y, !bank(x - 1, y), !bank(x, y - 1), !bank(x, y + 1));
  verge(a);
  sockets(a);
  a.stamp(700, 144, eastSteps().p);
  return a;
}
function saveTerrain(a) {
  const tiles = [], images = {}, entries = {}, seen = new Map();
  for (let y = 0; y < height; y++)
    for (let x = 0; x < width; x++) {
      const art = a.tile(16 * x, 16 * y);
      const crossing = x >= 39 && x < 43 && y >= 9 && y < 11;
      art.solid = !bank(x, y) && !crossing;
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
  atlas('grove', images, 16, 24);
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

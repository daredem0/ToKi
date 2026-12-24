import {Art, atlas, json} from './pixels.mjs';
import {northSteps} from './stairs.mjs';
import {land, tide} from './harbour-river.mjs';
import {village} from './harbour-life.mjs';
import {reflections, weathering} from './harbour-wear.mjs';
import {abbey} from './harbour-abbey.mjs';
import {cottage, boathouse} from './harbour-rooms.mjs';
export {isHarbourWater} from './harbour-river.mjs';

// Water .   cobbles :   duckboards =   churchyard ;   occupied ground x
// The three + rows are passable water behind the scene's retractable barrier.
const shore = [
  //         1         2         3         4
  //1234567890123456789012345678901234567890123456789
  '..................................................',
  '..................................................',
  '..................................................',
  '..................................................',
  '......................:::.........................',
  '......................:::.........................',
  '..................:::::::::::.....................',
  '.................::::::::::::.....................',
  '.................::::::::::::::...................',
  '.................::::::::::::::...................',
  '..................:::::::::::.....................',
  '......................+++.........................',
  '......................+++.........................',
  '......................+++.........................',
  '...................::::::::::.....................',
  '....;;;;;;;......:::::::::::::....................',
  '...;;;;;;;;;...:::::::::::::::::..................',
  '...;;;;;;;;=====xxxx:::::::xxxx:..................',
  '...;;;;;;;;=====xxxx:::::::xxxx:..................',
  '....;;;;;;;=====xxxx:::::::xxxx:===...............',
  '.....;;;;;;==:::::::::::::::::::====..............',
  '...........==:::::::::::::::::::====..............',
  '...........==::::::::::::::::::::============.....',
  '...........==========::::::.......===========.....',
  '...........==========::::::.......===========.....',
  '...........:::======:::::::.......===========.....',
  '...........:::......==:::::............====.......',
  '...........:::......==:::::.......................',
  '....::::::::::......x=::::::::::xx................',
  '....::::::::::......x=::::::::::::................',
  '......:::::::.......==::::::::::::................',
  '...................=::::::::::::::................',
  '...................=:::::::...:::.................',
  '.......................====.......................',
  '..................................................',
  '..................................................',
];

export function harbourArt() {
  const town = new Art(800, 576);
  tide(town);
  land(town, shore);
  weathering(town);
  abbey(town);
  village(town);
  town.stamp(22 * 16, 4 * 16, northSteps().p);
  reflections(town);
  return town;
}

export function pack(name, title, art, open) {
  const width = art.w / 16, height = art.h / 16;
  const tiles = [], cells = {}, entries = {}, seen = new Map();
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const tile = art.tile(16 * x, 16 * y);
      tile.solid = !open(x, y);
      const key = tile.solid + tile.p.flat().join('');
      if (!seen.has(key)) {
        const cell = name + '_' + x + '_' + y;
        const id = name + '/tile/' + cell;
        seen.set(key, id);
        cells[cell] = tile;
        entries[id] = {atlas_name: name + '.json', kind: 'tile', source_name: cell};
      }
      tiles.push(seen.get(key));
    }
  }
  atlas(name, cells, 16, width > 20 ? 40 : 16);
  json('../tilesets/' + name + '_floor', {tile_size: [16, 16], entries});
  json('../tilemaps/' + name, {
    size: [width, height],
    tile_size: [16, 16],
    tileset: name + '_floor.json',
    layers: [{name: title, tiles, collision_enabled: true, visible: true, above_entities: false}],
  });
}

export function buildHarbour() {
  pack('harbour', 'Widow’s Quay', harbourArt(), (x, y) => ':;=+'.includes(shore[y][x]));
  pack('cottage', 'The second bowl', cottage(), (x, y) =>
      (x >= 5 && x <= 14 && y >= 6 && y <= 8 && !(x >= 13 && y < 8)) ||
      (y === 9 && [9, 10].includes(x)));
  pack('boathouse', 'The ledger', boathouse(), (x, y) =>
      (x >= 4 && x <= 15 && y >= 6 && y <= 8 && !(x <= 6 && y < 8)) ||
      (y === 9 && [9, 10].includes(x)));
}

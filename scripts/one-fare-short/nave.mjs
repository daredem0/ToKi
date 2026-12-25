// Lay out the whole basin before cutting its atlas so reflected light,
// stonework and foliage flow continuously across tile boundaries.
import {buildCarvings} from './carvings.mjs';
import {buildChoir} from './choir.mjs';
import {galleries} from './nave-gallery.mjs';
import {buildMemory} from './nave-memory.mjs';
import {aisle, paintRooms} from './nave-rooms.mjs';
import {basin, open} from './nave-stone.mjs';
import {atlas, json} from './pixels.mjs';

export function buildNave() {
  const room = basin();
  aisle(room);
  galleries(room);
  paintRooms(room);
  // The two friezes give the order. The empty sockets at the centre
  // remember only the notes Kit has actually played.
  for (const x of [454, 480, 506]) {
    room.rect(x, 688, 16, 16, 'i');
    room.rect(x + 1, 689, 14, 14, 'd');
    room.rect(x + 2, 690, 12, 12, 'n');
    room.oval(x + 8, 696, 4, 4, 'b', false);
    room.stamp(x + 7, 695, '.d. dld .d.');
  }
  const bank = {}, entries = {}, tiles = [];
  for (let y = 0; y < 72; y++) {
    for (let x = 0; x < 60; x++) {
      const key = 'bay' + x + '_' + y;
      const tile = room.tile(x * 16, y * 16);
      tile.solid = !open(x, y);
      bank[key] = tile;
      const id = 'cloister/tile/' + key;
      entries[id] = {atlas_name: 'cloister.json', kind: 'tile', source_name: key};
      tiles.push(id);
    }
  }
  atlas('cloister', bank, 16, 60);
  json('../tilesets/cathedral', {tile_size: [16, 16], entries});
  json('../tilemaps/nave', {
    size: [60, 72],
    tile_size: [16, 16],
    tileset: 'cathedral.json',
    layers: [
      {name: 'Sunken Nave', tiles, collision_enabled: true, visible: true, above_entities: false}
    ]
  });
  buildCarvings();
  buildChoir();
  buildMemory();
}

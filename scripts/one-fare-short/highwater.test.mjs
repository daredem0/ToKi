import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import test from 'node:test';

const path = name => new URL('../../example_project/OneFareShort/' + name, import.meta.url);
const json = name => JSON.parse(readFileSync(path(name + '.json')));
test('the first screen waits for a decision before starting the opening', () => {
  const film = json('scenes/00_Menu').presentation;
  assert.equal(film.entry_menu, 'title');
  assert.equal(film.next_scene, '00_Opening');
  const toml = readFileSync(path('project.toml'), 'utf8');
  assert.match(toml, /last_scene = "00_Menu"/);
  const title = toml.split('id = "title"')[1].split('[[runtime.menu.screens]]')[0];
  assert.deepEqual(
      [...title.matchAll(/text = "(.+?)"/g)].map(m => m[1]),
      ['New Game', 'Load Game', 'Settings', 'Quit']);
  assert.match(title, /kind = "load_game", slot = 1/);
  assert.match(title, /kind = "exit_runtime"/);
});
test('the shortcuts and the arena all resolve to whole objects', () => {
  for (const id of ['02_Streets', '04_Pit', '04_Watch']) {
    for (const entity of json('scenes/' + id).entities) {
      const o = entity.rendering?.static_object_render;
      if (!o) continue;
      const sheet = json('assets/sprites/' + o.sheet);
      const size = sheet.objects[o.object_name].size_tiles;
      assert(size.every(Number.isInteger), o.object_name);
    }
  }
  assert.deepEqual(json('assets/tilemaps/pit').size, [48, 48]);
  assert.deepEqual(json('assets/tilemaps/streets').size, [56, 40]);
});
test('the eaves east of the tide steps are outside the path', () => {
  const {layers, size} = json('assets/tilemaps/streets');
  const {entries} = json('assets/tilesets/streets_floor');
  const {tiles} = json('assets/sprites/streets');
  function solid(x, y) {
    const cell = entries[layers[0].tiles[y * size[0] + x]];
    return tiles[cell.source_name].properties.solid;
  }
  assert(solid(32, 32));
  assert(solid(32, 31));
  assert(!solid(27, 32));
  assert(!solid(32, 29));
});
test('the watchman locks inside the frame and the outer piers keep Kit on screen', () => {
  const {layers, size} = json('assets/tilemaps/watch');
  const {entries} = json('assets/tilesets/watch_floor');
  const {tiles} = json('assets/sprites/watch');
  for (const {actions} of json('scenes/04_Watch').rules.rules) {
    for (const {TeleportEntity: move} of actions) {
      if (!move) continue;
      assert(move.tile_x >= 0 && move.tile_x <= size[0] - 3);
    }
  }
  for (let y = 0; y < size[1]; ++y) {
    for (const x of [0, size[0] - 1]) {
      const cell = entries[layers[0].tiles[y * size[0] + x]];
      assert(tiles[cell.source_name].properties.solid);
    }
  }
});
test('combat cues are local to the room and the bell frames leave the yellow hood visible', () => {
  for (const id of ['02_Streets', '04_Watch']) {
    const room = json('scenes/' + id);
    for (const {actions} of room.rules.rules) {
      for (const action of actions) {
        const name = action.Lighting?.command?.PlayTimeline?.timeline;
        if (name) assert(room.lighting.timelines?.some(t => t.id === name), name);
      }
    }
  }
  const kit = json('entities/kit');
  for (const e of json('scenes/04_Watch').entities) {
    if (['open', 'shut', 'rung'].includes(e.category)) {
      assert(e.rendering.render_layer < kit.rendering.render_layer);
      // Ground contact sorts before layer. The bell hangs from its top beam.
      assert.deepEqual(e.rendering.grounding?.footprint, {offset: [0, 0], size: [32, 1]});
    }
  }
});

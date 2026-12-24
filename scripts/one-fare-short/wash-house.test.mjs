import {strict as assert} from 'node:assert';
import {readFileSync as read} from 'node:fs';
import {test} from 'node:test';

const root = new URL('../../example_project/OneFareShort/', import.meta.url);
const file = path => read(new URL(path, root));
const json = path => JSON.parse(file(path + '.json'));
const wash = () => json('scenes/02_WashHouse');
test('the stair at the far bank leads to the wash house', () => {
  assert(json('scenes/01_Quay')
             .rules.rules.some(
                 r => r.actions.some(a => a.SwitchScene?.scene_name === '02_WashHouse')));
});
test('a broad wash hall has a clear sight line to the passenger', () => {
  const map = json('assets/tilemaps/wash');
  assert.deepEqual(map.size, [30, 18]);
  assert.deepEqual(map.tile_size, [16, 16]);
  const room = wash();
  const origin = room.anchors[0].position;
  const passenger = room.entities.find(e => e.category === 'Laundress');
  assert(passenger.position[0] > origin[0] && passenger.position[0] - origin[0] < 160);
  const lines = room.entities.filter(e => e.category === 'Linen');
  assert.equal(lines.length, 2);
  assert(!room.entities.some(e => e.category === 'paddle'));
  for (const line of lines) {
    const [x, y] = line.position;
    const feet = y + line.rendering.grounding.footprint.offset[1];
    assert(
        feet >= 48 && feet <= 55 && x >= 64 && x + line.size[0] <= 216,
        'Linen stands on the dry bank next to the basket');
    const clip = line.rendering.animation_controller.clips.Idle;
    assert(new Set(clip.frame_tile_names).size >= 3);
    assert(line.rendering.grounding.footprint.offset[1] > line.size[1] / 2);
  }
});
test('the yellow cuff adds one memory, with the same farewell and outcome', () => {
  const nodes = name => json('dialogs/' + name).nodes;
  const plain = nodes('laundress'), stitched = nodes('sailcloth');
  assert.equal(plain.length, 2);
  assert.deepEqual(
      plain.map(n => n.body),
      ['I stitched that cuff twice.', 'Tell your mother the sheets are dry.']);
  assert.deepEqual(
      stitched.map(n => n.body), [plain[0].body, 'Third time, I used sailcloth.', plain[1].body]);
  for (const path of [plain, stitched]) assert.equal(path.at(-1).outcome_id, 'aboard');
});
test('warning, reward and room have separate sound assets', () => {
  assert.equal(file('assets/audio/music/wash.ogg').toString('ascii', 0, 4), 'OggS');
  for (const name of ['veil', 'glass'])
    assert.equal(file('assets/audio/sfx/' + name + '.wav').toString('ascii', 0, 4), 'RIFF');
});
test('the first farewell leads to the Nave', () => {
  const drain =
      wash().rules.rules.find(r => r.actions.some(a => a.SwitchScene?.scene_name === '03_Nave'));
  assert(drain.conditions.some(
      c => c.FlagEquals?.flag === 'laundress_aboard' && c.FlagEquals.value.value));
});
test('the open pool has no masonry seams and the moving glints stay off the bridge', () => {
  const map = json('assets/tilemaps/wash');
  const atlas = json('assets/sprites/laundry');
  const at = (x, y) => map.layers[0].tiles[y * map.size[0] + x].split('/').at(-1);
  for (let x = 6; x < 21; x++) {
    for (const y of [6, 11, 12]) {
      assert.match(at(x, y), /^pool/);
      assert(atlas.tiles[at(x, y)].properties.solid);
    }
    for (const y of [8, 9, 10]) assert(!atlas.tiles[at(x, y)].properties.solid);
  }
  for (const e of wash().entities.filter(e => e.category === 'reflection')) {
    const [x, y] = e.position;
    for (let u = x; u < x + e.size[0]; u += 8)
      for (let v = y; v < y + e.size[1]; v += 8)
        assert.match(at(Math.floor(u / 16), Math.floor(v / 16)), /^pool/);
  }
});
test('the side step comes out of the water with the centre span, including on retry', () => {
  const map = json('assets/tilemaps/wash');
  for (let x = 12; x <= 14; x++) assert.match(map.layers[0].tiles[7 * 30 + x], /\/submerged/);
  const scene = wash();
  const span =
      scene.entities.find(e => e.position[0] === 192 && e.position[1] === 112 && e.size[1] === 64);
  assert(span && !span.active);
  const key = span.rendering.static_object_render.object_name;
  assert.deepEqual(json('assets/sprites/weir').objects[key].size_tiles, [3, 4]);
  for (const id of ['Bell · Stone 3', 'Wash · Raised on return']) {
    const r = scene.rules.rules.find(r => r.id === id);
    assert(r.actions.some(
        a => a.SetEntityActive?.active && a.SetEntityActive.target.Entity === span.id));
  }
});

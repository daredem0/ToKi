import {strict as assert} from 'node:assert';
import {readFileSync as read} from 'node:fs';
import {test} from 'node:test';

const root = new URL('../../example_project/OneFareShort/', import.meta.url);
const file = path => read(new URL(path, root));
const json = path => JSON.parse(file(path + '.json'));
const wash = () => json('scenes/02_WashHouse');

test('stairs and drain join the Streets and Nave by different doors', () => {
  const links = name => json('scenes/' + name).rules.rules.flatMap(r =>
      r.actions.flatMap(a => a.SwitchScene ? [a.SwitchScene] : []));
  assert(links('02_Streets').some(s => s.scene_name === '02_WashHouse'));
  assert(links('02_WashHouse').some(s => s.scene_name === '02_Streets' && s.spawn_point_id === 'arch'));
  const drain =
      wash().rules.rules.find(r => r.actions.some(a => a.SwitchScene?.scene_name === '03_Nave'));
  assert(drain.conditions.some(
      c => c.FlagEquals?.flag === 'laundress_aboard' && c.FlagEquals.value.value));
});

test('the linen wall is high enough to leave the full road and both guards readable', () => {
  const map = json('assets/tilemaps/wash');
  assert.deepEqual(map.size, [64, 48]);
  assert.deepEqual(map.tile_size, [16, 16]);
  const room = wash();
  assert.deepEqual(room.anchors[0].position, [504, 680]);
  const passenger = room.entities.find(e => e.category === 'Laundress');
  assert.deepEqual(passenger.position, [728, 328]);
  const lines = room.entities.filter(e => e.category === 'Linen');
  assert(lines.length >= 5);
  assert(!room.entities.some(e => e.category === 'paddle'));
  for (const line of lines) {
    const [x, y] = line.position;
    assert(x + line.size[0] <= 320 || x >= 640 || y + line.size[1] <= 272 || y >= 368);
    const clip = line.rendering.animation_controller.clips.Idle;
    assert(new Set(clip.frame_tile_names).size >= 4);
    assert(line.rendering.grounding.footprint.offset[1] > line.size[1] / 2);
  }
});

test('the yellow cuff changes one repair while preserving the impossible return', () => {
  const nodes = name => json('dialogs/' + name).nodes;
  const plain = nodes('laundress'), stitched = nodes('sailcloth');
  assert.deepEqual(plain.map(n => n.body), [
    'I stitched that cuff twice.', 'You said the next one would cost me.',
    'You had the best view from the loft. Did you see me get back?',
    'I saw you get the little one up.', 'Tell your mother the sheets are dry.'
  ]);
  assert.deepEqual(
      stitched.map(n => n.body), [plain[0].body, plain[1].body, 'Third time, I used sailcloth.',
                                   ...plain.slice(2).map(n => n.body)]);
  for (const path of [plain, stitched]) assert.equal(path.at(-1).outcome_id, 'aboard');
  assert.equal(nodes('loft')[0].body, 'Cut the good sheets into strips. One long line from chimney to chimney.');
  assert.equal(nodes('needle')[0].body, 'She’s left the needle threaded.');
});

test('warning, reward and room have separate sound assets', () => {
  assert.equal(file('assets/audio/music/wash.ogg').toString('ascii', 0, 4), 'OggS');
  for (const name of ['veil', 'glass'])
    assert.equal(file('assets/audio/sfx/' + name + '.wav').toString('ascii', 0, 4), 'RIFF');
});

test('the side step comes out of the water with the centre span, including on retry', () => {
  const scene = wash();
  const span = scene.entities.find(e => e.category === 'refuge');
  assert(span && !span.active);
  assert.deepEqual(span.position, [448, 288]);
  const key = span.rendering.static_object_render.object_name;
  assert.deepEqual(json('assets/sprites/weir').objects[key].size_tiles, [4, 5]);
  for (const id of ['Bell · Stone 3', 'Wash · Raised on return']) {
    const r = scene.rules.rules.find(r => r.id === id);
    assert(r.actions.some(
        a => a.SetEntityActive?.active && a.SetEntityActive.target.Entity === span.id));
  }
});

test('the dry lane and yard have no shortcut to the island before the bell', () => {
  const map = json('assets/tilemaps/wash');
  const atlas = json('assets/sprites/laundry');
  const [width] = map.size;
  const solid = (x, y) => atlas.tiles[map.layers[0].tiles[width * y + x].split('/').at(-1)].properties.solid;
  const shut = new Set();
  for (const gate of wash().entities.filter(e => e.active && e.solid)) {
    const [x, y] = gate.position;
    for (let u = x; u < x + gate.size[0]; u += 16)
      for (let v = y; v < y + gate.size[1]; v += 16) shut.add([u / 16, v / 16].join());
  }
  const route = new Set(['32,43']);
  for (const key of route) {
    const [x, y] = key.split(',').map(Number);
    for (const [u, v] of [[x - 1, y], [x + 1, y], [x, y - 1], [x, y + 1]]) {
      if (!solid(u, v) && !shut.has([u, v].join())) route.add([u, v].join());
    }
  }
  for (const point of ['9,10', '33,9', '14,21', '45,35']) assert(route.has(point), point);
  for (const point of ['46,21', '54,9']) assert(!route.has(point), point);
  for (let x = 20; x < 40; x++)
    for (let y = 20; y < 23; y++) assert(!solid(x, y));
});

test('the first light lands on the glass and cloth never replaces a sconce', () => {
  const {entities, lighting} = wash();
  const lamp = entities.find(e => e.id === 64);
  assert(!lamp.active);
  assert.deepEqual(lamp.position, [760, 304]);
  assert.deepEqual(lighting.timelines.find(t => t.id === 'beacon').tracks[0].offset, [0, 0]);
  for (const id of [60, 61, 62, 63])
    assert.equal(entities.find(e => e.id === id).category, lamp.category);
});

test('the moving glints and spouts stop at the masonry and miss all five raised spans', async () => {
  const {washHouse, pool} = await import('./wash-court.mjs');
  const {flowFrames} = await import('./wash-flow.mjs');
  const court = washHouse();
  const frames = flowFrames(court);
  const scene = wash();
  const effects = scene.entities.filter(
      e => e.rendering?.animation_controller?.clips?.Idle?.atlas_name === 'washflow.json');
  const spans = scene.entities.filter(e => e.id >= 30 && e.id <= 34);
  assert.equal(effects.length * 8, Object.keys(frames).length);
  for (const e of effects) {
    const [x,y] = e.position;
    const names = e.rendering.animation_controller.clips.Idle.frame_tile_names;
    const seen = new Set();
    for (const name of names) {
      const {p} = frames[name];
      seen.add(p.flat().join(''));
      for (const [j, row] of p.entries()) {
        for (const [i, color] of row.entries()) {
          if (color === '.') continue;
          if (e.category !== 'Spout' || j > 6) assert(pool.includes(court.p[y+j][x+i]), name);
          for (const {position:[u,v],size:[w,h]} of spans)
            assert(x+i<u || x+i>=u+w || y+j<v || y+j>=v+h, name);
        }
      }
    }
    assert(seen.size >= 7, names[0] + ' appears frozen');
  }
});

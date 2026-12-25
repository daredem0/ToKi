import {strict as assert} from 'node:assert';
import {readFileSync as read} from 'node:fs';
import {test} from 'node:test';

const root = new URL('../../example_project/OneFareShort/', import.meta.url);
const file = path => read(new URL(path, root));
const json = path => JSON.parse(file(path + '.json'));
const nave = () => json('scenes/03_Nave');

test('the Nave reveals the altar vertically and keeps the bells in a single view', () => {
  const map = json('assets/tilemaps/nave');
  assert.deepEqual(map.size, [60, 72]);
  const scene = nave();
  const boy = scene.entities.find(e => e.category === 'Boy');
  assert(scene.anchors[0].position[1] - boy.position[1] > 192);
  const object = name =>
      scene.entities.filter(e => e.rendering.static_object_render?.object_name === name);
  const reliefs = object('frieze');
  assert.equal(reliefs.length, 2);
  assert(Math.abs(reliefs[0].position[0] - reliefs[1].position[0]) > 224);
  const bells = ['moon', 'fish', 'reed'].map(name => object(name)[0].position);
  assert(bells[0][0] < bells[1][0] && bells[1][0] < bells[2][0]);
  assert(bells[2][0] - bells[0][0] < 256);
  assert.equal(new Set(bells.map(v => v[1])).size, 1);
});

test('each carving has its own pitch cue and ripple', () => {
  const sources = new Set();
  for (const bell of ['moon', 'fish', 'reed']) {
    const sample = file('assets/audio/sfx/' + bell + '.wav');
    assert.equal(sample.toString('ascii', 0, 4), 'RIFF');
    sources.add(sample.toString('base64'));
    assert(
        nave().entities.some(
            e => e.rendering.static_object_render?.object_name === bell + '_wave'));
  }
  assert.equal(sources.size, 3);
  assert.equal(file('assets/audio/music/nave.ogg').toString('ascii', 0, 4), 'OggS');
});

test('the friezes, library, crypt and Pip frame the second fare', () => {
  const lines = name => json('dialogs/' + name).nodes.map(node => node.body);
  assert.deepEqual(lines('carving'), ['Fish under reeds. Moon on the water.']);
  assert.deepEqual(lines('boy'), [
    'You pushed me up onto the roof.', 'You kicked my hat off.', 'I waited for you to come up too.',
    'I wouldn’t have left you.', 'I know. I kept a place.'
  ]);
  assert.deepEqual(lines('nave_alarm'), ['That’s both of them. Why’s he still ringing?']);
  assert.deepEqual(
      lines('register'), ['At the passing of a neighbour, carry an empty seat across.']);
  assert.deepEqual(lines('crypt'), ['The warning bell is never rung for a burial.']);
});

test('every bell is the target of an E prompt, with no remaining pressure plates', () => {
  for (const [name, count] of [
           ['01_Quay', 1], ['02_WashHouse', 1], ['03_Nave', 3], ['03b_Grove', 3]]) {
    const scene = json('scenes/' + name);
    const bells = scene.entities.filter(e => ['bell', 'moon', 'fish', 'reed'].includes(e.category));
    assert.equal(bells.length, count);
    assert(!scene.entities.some(e => ['plate', 'rung'].includes(e.category)));
    for (const bell of bells) {
      assert(bell.components.interaction);
      const usesBell = r => r.conditions.some(
          c => c.InteractionFocus?.target?.Entity === bell.id && c.InteractionFocus.focused);
      const rules = scene.rules.rules.filter(usesBell);
      assert(rules.some(r => r.trigger.OnKey?.key === 'Interact'));
      assert(
          rules.some(r => r.actions.some(a => a.Lighting?.target?.Entity === bell.id)),
          name + ' flash should originate at ' + bell.category);
      assert(rules.some(
          r => r.trigger === 'OnUpdate' &&
              r.actions.some(
                  a => a.SetEntityActive?.active &&
                      scene.entities.some(
                          e =>
                              e.id === a.SetEntityActive.target.Entity && e.category === 'talk'))));
    }
  }
});

test(
    'the Nave water keeps only the three-tile crossing passable and varies across each row', () => {
      const map = json('assets/tilemaps/nave');
      const atlas = json('assets/sprites/cloister');
      for (let y = 35; y <= 38; y++) {
        const variants = new Set();
        for (let x = 21; x <= 39; x++) {
          const name = map.layers[0].tiles[y * map.size[0] + x].split('/').at(-1);
          const {position, properties} = atlas.tiles[name];
          assert.equal(properties.solid, x < 29 || x > 31);
          variants.add(position.join(','));
        }
        assert(variants.size > 2, 'The same pair of tiles repeats across row ' + y);
      }
    });

test('both side aisles lead to clues and the flood cannot be walked around', () => {
  const {layers, size: [width, height]} = json('assets/tilemaps/nave');
  const {tiles} = json('assets/sprites/cloister');
  function reached(open) {
    const queue = [[30, 66]], seen = new Set();
    while (queue.length) {
      const [x, y] = queue.pop(), key = x + ',' + y;
      if (x < 0 || y < 0 || x >= width || y >= height || seen.has(key)) continue;
      if (!open && y === 35 && x >= 29 && x <= 31 || x >= 47 && x <= 49 && y === 34) continue;
      const tile = layers[0].tiles[y * width + x].split('/').at(-1);
      if (tiles[tile].properties.solid) continue;
      seen.add(key);
      queue.push([x - 1, y], [x, y - 1], [x + 1, y], [x, y + 1]);
    }
    return seen;
  }
  const bank = reached(false), open = reached(true);
  for (const point of ['10,27', '12,51', '26,41', '30,41', '34,41', '50,43']) {
    assert(bank.has(point), 'missing approach at ' + point);
  }
  for (const point of ['28,16', '44,24', '49,12']) {
    assert(!bank.has(point), 'bypass to ' + point);
    assert(open.has(point), 'missing route to ' + point);
  }
});

test('the Nave keeps the cast and the water outside both doorways and the bell approaches', () => {
  const scene = nave();
  assert.deepEqual(scene.anchors.map(a => a.id), ['start', 'east']);
  for (const {material, position: [x, y], size: [w, h]} of scene.lighting.paint) {
    if (material !== 'water') continue;
    for (const [cx, cy] of [
             [488, 1064], [792, 198], [424, 640], [488, 632], [552, 640], [456, 232]]) {
      assert(x + w < cx - 12 || x > cx + 12 || y + h < cy - 12 || y > cy + 12);
    }
  }
});

test('the roof memory fits above Kit and displays every frame without a scene change', () => {
  const panel = json('ui/nave_memory').root.children[0];
  const atlas = json('assets/sprites/' + panel.kind.atlas);
  const [x, y] = panel.layout.offset;
  assert.equal(panel.kind.index.expression, 'flags.nave_alarm / 6');
  for (let i = 0; i < 32; i++) assert(atlas.tiles[panel.kind.tile + i]);
  assert(x >= 0 && x + atlas.tile_size[0] <= 320);
  assert(y + 76 <= 95, 'obscures Kit');
  const outcome = nave().rules.rules.find(r => r.trigger.OnDialogComplete?.dialog_id === 'boy');
  assert(!outcome.actions.some(action => action.SwitchScene));
});

test('rain follows the roof memory and the drain recedes beyond the porch', () => {
  const {audio: {emitters}} = nave();
  const rain = emitters.find(e => e.id === 'roof_rain');
  assert.equal(rain.while_flag, 'speaking');
  assert.equal(json('assets/audio/cues/' + rain.cue).kind, 'loop');
  const drain = emitters.find(e => e.id === 'cloister_drain');
  const radius = json('assets/audio/cues/' + drain.cue).radius_px;
  assert(drain.position[1] - radius > 836);
});

test('each gallery has movement independent of the bell and lamp timelines', () => {
  const actors = nave().entities;
  const {tiles} = json('assets/sprites/choir');
  for (const name of ['Drip', 'Moth', 'Ember']) {
    const instances = actors.filter(e => e.category === name);
    assert(instances.length >= 2);
    const clips = instances.map(e => e.rendering.animation_controller.clips.Idle);
    assert(new Set(clips.map(c => c.frame_duration_ms)).size > 1);
    for (const c of clips) {
      assert(c.frame_tile_names.every(name => name in tiles));
      assert(c.loop_mode === 'Loop');
    }
  }
});

test('the open aisle beside the confessional reaches its tide mark from the west', () => {
  const {layers, size: [width]} = json('assets/tilemaps/nave');
  const {tiles} = json('assets/sprites/cloister');
  function closed(x, y) {
    return tiles[layers[0].tiles[y * width + x].split('/').at(-1)].properties.solid;
  }
  for (const row of [41, 42]) {
    assert(!closed(49, row), 'the left edge of the screen is clear floor');
    assert(closed(50, row) && closed(53, row), 'the screen spans both seats');
  }
});

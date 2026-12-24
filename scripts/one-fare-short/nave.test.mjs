import {strict as assert} from 'node:assert';
import {readFileSync as read} from 'node:fs';
import {test} from 'node:test';

const root = new URL('../../example_project/OneFareShort/', import.meta.url);
const file = path => read(new URL(path, root));
const json = path => JSON.parse(file(path + '.json'));
const nave = () => json('scenes/03_Nave');

test('the Nave reveals the altar vertically and keeps the bells in a single view', () => {
  const map = json('assets/tilemaps/nave');
  assert.deepEqual(map.size, [22, 30]);
  const scene = nave();
  const boy = scene.entities.find(e => e.category === 'Boy');
  assert(scene.anchors[0].position[1] - boy.position[1] > 192);
  const object = name =>
      scene.entities.filter(e => e.rendering.static_object_render?.object_name === name);
  const reliefs = object('frieze');
  assert.equal(reliefs.length, 2);
  assert(Math.abs(reliefs[0].position[1] - reliefs[1].position[1]) > 120);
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

test('the inscription and the two lines at the altar use the original wording', () => {
  const lines = name => json('dialogs/' + name).nodes.map(node => node.body);
  assert.deepEqual(lines('carving'), ['Fish under reeds. Moon on the water.']);
  assert.deepEqual(
      lines('boy'), ['You pushed me up onto the roof.', 'I waited for you to come up too.']);
});

test('every bell is the target of an E prompt, with no remaining pressure plates', () => {
  for (const [name, count] of [['01_Quay', 1], ['02_WashHouse', 1], ['03_Nave', 3], ['03b_Grove', 3]]) {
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
      for (let y = 9; y <= 12; y++) {
        const variants = new Set();
        for (let x = 2; x <= 19; x++) {
          const name = map.layers[0].tiles[y * map.size[0] + x].split('/').at(-1);
          const {position, properties} = atlas.tiles[name];
          assert.equal(properties.solid, x < 10 || x > 12);
          variants.add(position.join(','));
        }
        assert(variants.size > 2, 'The same pair of tiles repeats across row ' + y);
      }
    });

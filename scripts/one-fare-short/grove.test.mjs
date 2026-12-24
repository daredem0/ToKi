import {strict as assert} from 'node:assert';
import {readFileSync as read} from 'node:fs';
import {test} from 'node:test';

const root = new URL('../../example_project/OneFareShort/', import.meta.url);
const file = path => read(new URL(path, root));
const json = path => JSON.parse(file(path + '.json'));
const grove = () => json('scenes/03b_Grove');

test('the Nave stair opens onto the grove', () => {
  assert(
      json('scenes/03_Nave')
          .rules.rules.some(r => r.actions.some(a => a.SwitchScene?.scene_name === '03b_Grove')));
});
test('a local waterfall and a separate forest loop leave room for the bells', () => {
  const emitters = grove().audio.emitters;
  for (const name of ['spring', 'canopy']) {
    const source = emitters.find(e => e.id === name);
    const cue = json('assets/audio/cues/' + source.cue);
    assert.equal(cue.kind, 'loop');
    assert.equal(cue.bus, 'environment');
    if (name === 'spring') {
      assert.deepEqual(source.position, [96, 70]);
      assert(cue.radius_px < 320);
    } else
      assert(!source.position);
    for (const clip of cue.clips)
      assert.equal(file('assets/audio/sfx/' + clip + '.ogg').toString('ascii', 0, 4), 'OggS');
  }
});
test('the spring and the bend show the same glyphs as the corresponding sockets', () => {
  const scene = grove();
  const marks = scene.entities.filter(e => e.category === 'Spillway');
  const name = e => e.rendering.static_object_render.object_name;
  assert.deepEqual(marks.map(name), ['reed', 'moon', 'reed', 'fish']);
  assert(marks[0].position[0] < marks[1].position[0]);
  assert(marks[2].position[0] > marks[3].position[0]);
  assert(marks[2].position[0] - marks[0].position[0] > 192);
  for (let i = 0; i < marks.length; i++) {
    const socket = scene.entities.find(e => e.id === 34 + i);
    assert(!socket.active);
    assert.equal(name(socket), name(marks[i]) + '_lit');
  }
  assert(!scene.entities.some(e => ['plate', 'rung'].includes(e.category)));
  assert.equal(scene.entities.filter(e => e.components?.interaction).length, 3);
});
test('morning light, plants, wind and a passing shower work as distinct layers', () => {
  const {daylight, atmosphere: a, entities} = grove();
  assert.equal(daylight.time, 'morning');
  assert(a.leaves.enabled && a.leaves.palette === 'green' && a.leaves.sources.length >= 3);
  assert(a.wind.enabled && a.clouds.enabled && a.clouds.shadow > 0);
  assert(a.fog.enabled && a.fog.top + a.fog.height <= 130);
  assert(!a.rain.enabled && a.rain.density > 0);
  for (const key of ['wind', 'gust', 'rain'])
    assert.equal(json('assets/audio/cues/' + a.audio[key]).kind, 'loop');
  for (const cat of ['Waterfall', 'Fern', 'Vine', 'Current']) {
    const sprites = entities.filter(e => e.category === cat);
    assert(sprites.length > 0, cat);
    for (const sprite of sprites) {
      const clip = sprite.rendering.animation_controller.clips.Idle;
      assert(new Set(clip.frame_tile_names).size >= 4);
      assert(!sprite.solid);
      const atlas = json('assets/sprites/' + clip.atlas_name.split('.')[0]);
      for (const name of clip.frame_tile_names) assert(atlas.tiles[name]);
    }
  }
});
test('the scrolling horizon has a single sun and mist clears the bell faces', async () => {
  const {Art} = await import('./pixels.mjs');
  const {courtyard} = await import('./grove-ruins.mjs');
  const sky = new Art(768, 224);
  courtyard(sky);
  const glow = sky.p[46].flatMap((t, x) => t === 'N' || t === 'f' ? [x] : []);
  assert(glow.length > 8);
  assert(glow.at(-1) - glow[0] < 40);
  const {fog} = grove().atmosphere;
  assert(fog.top + fog.height <= 88);
});
test('the four roots rise as different adjoining pieces of one level crossing', () => {
  const scene = grove();
  const sections = scene.entities.filter(e => e.id >= 70 && e.id <= 73);
  const names = sections.map(e => e.rendering.static_object_render.object_name);
  assert.equal(new Set(names).size, 4);
  const sheet = json('assets/sprites/spillways');
  for (const [i, s] of sections.entries()) {
    assert.deepEqual(s.position, [624 + 16 * i, 144]);
    assert.deepEqual(sheet.objects[names[i]].size_tiles, [1, 2]);
    assert(!s.active);
  }
});

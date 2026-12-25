import {strict as assert} from 'node:assert';
import {readFileSync as file} from 'node:fs';
import {test} from 'node:test';
import {rail} from './opening.mjs';

const root = new URL('../../example_project/OneFareShort/', import.meta.url);
const json = name => JSON.parse(file(new URL(name + '.json', root)));
const scene = name => json('scenes/05_' + name);
const dialog = name => json('dialogs/' + name);
const entity = (name, id) => scene(name).entities.find(e => e.id === id);

test('the empty boots occupy the opening mark under the same camera', () => {
  const opening = json('scenes/01_Quay');
  const boots = entity('Boots', 50);
  const mark = opening.anchors.find(a => a.id === 'start').position;
  assert.deepEqual(boots.position.map((p, i) => p + rail[i]), mark);
  assert.deepEqual(scene('Home').maps, opening.maps);
  assert.deepEqual(json('assets/tilemaps/rail').size, [20, 12]);
  const c4 = scene('Boots').presentation;
  assert.equal(c4.duration_ticks, 240);
  assert.equal(c4.next_scene, '05_Home');
  assert.equal(c4.spawn_point_id, 'rail');
});

test('both decisions finish at the same moving tableau after six seconds', () => {
  for (const name of ['Seat', 'Oar']) {
    const s = scene(name);
    assert.deepEqual(s.maps, scene('Boots').maps);
    assert.equal(s.presentation.next_scene, '05_Fare');
    assert.equal(s.presentation.duration_ticks, 360);
    assert.equal(s.presentation.skip_hold_ticks, 30);
    assert.deepEqual(s.presentation.shots, scene('Boots').presentation.shots);
    const poster = entity(name, name === 'Seat' ? 51 : 52);
    assert.deepEqual(poster.position, entity('Fare', poster.id).position);
    assert.equal(poster.active, false);
  }
  for (const id of [86, 104]) {
    const clip = entity('Fare', id).rendering.animation_controller.clips.Idle;
    assert.equal(clip.loop_mode, 'Loop');
    assert(new Set(clip.frame_tile_names).size > 2);
  }
});

test('the coin changes hands only once and a fare cannot be chosen by default', () => {
  const coin = dialog('last_coin');
  assert.deepEqual(coin.nodes.map(n => n.body), [
    'Who paid for the last seat?', 'I did.', 'I kept waiting for you to come home.',
    'Then I remembered you needed the fare.'
  ]);
  const tomorrow = dialog('tomorrow');
  assert(!tomorrow.allow_cancel);
  const node = id => tomorrow.nodes.find(n => n.id === id);
  for (const id of ['sit', 'row']) {
    const [back, yes] = node(id).choices;
    assert.equal(back.label, 'Decide again');
    assert.equal(back.next_node_id, 'choice');
    assert.equal(yes.label, 'Yes');
    assert.equal(node(yes.next_node_id).kind, 'end');
  }
  assert.deepEqual(dialog('feet').nodes.map(n => n.body), ['Feet in, love.']);
  assert.deepEqual(dialog('stones').nodes.map(n => n.body), ['Do you know the way?', 'I know every stone.']);
});

test('the handover stays next to Mother and the boots shot holds both figures', () => {
  const [x,y] = entity('Home',11).position;
  const hand = entity('Home',54);
  assert.deepEqual(hand.position, [x, y - 16]);
  for (const id of [11, 54]) {
    const clip = entity('Boots',id).rendering.animation_controller.clips.Idle;
    assert.equal(clip.loop_mode,'Loop');
  }
  assert(scene('Home').entities.some(e => e.rendering?.static_object_render?.object_name === 'skiff'));
});

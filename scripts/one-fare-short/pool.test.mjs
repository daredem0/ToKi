import {strict as assert} from 'node:assert';
import {readFileSync as read} from 'node:fs';
import {test} from 'node:test';

import {packTrack} from './prologue.mjs';

const root = new URL('../../example_project/OneFareShort/', import.meta.url);
const file = path => read(new URL(path, root));
const json = path => JSON.parse(file(path + '.json'));
const pool = () => json('scenes/04_Pool');

test('the six second insert hands control to the relieved watch, with no voyage mutations', () => {
  const {presentation: show, rules} = pool();
  assert.equal(show.duration_ticks, 360);
  assert.equal(show.skip_hold_ticks, 30);
  assert.equal(show.next_scene, '04_Pit');
  assert.equal(show.spawn_point_id, 'quiet');
  assert.deepEqual(
      show.shots, [{at_tick: 0, camera_origin: [0, 0]}, {at_tick: 132, camera_origin: [0, 240]}]);
  assert.equal(rules.rules.length, 1);
  const {trigger, actions} = rules.rules[0];
  assert.equal(trigger, 'OnStart');
  for (const a of actions) {
    if (a.HideUi) continue;
    const {cue, delay_ticks: tick} = a.PlayCue;
    assert.equal(json('assets/audio/cues/' + cue).kind, 'one_shot');
    assert(tick < show.duration_ticks);
  }
  assert(actions.some(a => a.PlayCue?.cue === 'under_glass' && a.PlayCue.delay_ticks === 132));
});

test('the two camera cuts stay on opaque sets with guarded, non-looping clips', async () => {
  const {poolArt} = await import('./pool.mjs');
  const {sets, tracks} = poolArt();
  const scene = pool();
  assert.equal(tracks.length, scene.entities.length);
  for (const set of sets) {
    assert.equal(set.w, 320);
    assert.equal(set.h, 192);
    assert(set.p.every(row => row.every(c => c !== '.')));
  }
  for (const [i, t] of tracks.entries()) {
    const e = scene.entities[i], clip = e.rendering.animation_controller.clips.Idle;
    assert.equal(e.category, t.name);
    assert.deepEqual(e.position, [t.x, t.y]);
    assert(e.active && !e.solid);
    assert.equal(clip.loop_mode, 'Once');
    assert(clip.frame_tile_names.length * clip.frame_duration_ms > 6000);
    const {tiles} = json('assets/sprites/' + clip.atlas_name.split('.')[0]);
    const packed = packTrack(t);
    assert.deepEqual(clip.frame_tile_names, packed.clip.frames);
    assert.equal(clip.frame_duration_ms, packed.clip.ms);
    assert(clip.frame_tile_names.every(name => tiles[name]));
    assert(Object.keys(tiles).length > 20);
  }
});

test('the brass clapper drops and the last shot holds on yellow', async () => {
  const {poolArt} = await import('./pool.mjs');
  const {tracks} = poolArt();
  const down = (name, t, pixel) => {
    const {cels, step} = tracks.find(a => a.name === name);
    return cels[t / step].p.findLastIndex(row => row.includes(pixel));
  };
  assert(down('iron', 72, 'z') > down('iron', 0, 'z') + 45);
  assert.equal(down('hood', 132, 'y'), -1);
  assert(down('hood', 300, 'y') > 50);
  assert(down('hood', 360, 'y') > 50);
});

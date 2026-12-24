import {strict as assert} from 'node:assert';
import {readFileSync} from 'node:fs';
import {test} from 'node:test';

import {palette} from './pixels.mjs';
import {packTrack, paintPrologue} from './prologue.mjs';

const {sets, tracks} = paintPrologue();
const track = name => tracks.find(t => t.name === name);
const frame = (name, tick) => {
  const {cels, start, step} = track(name);
  return cels[Math.floor((tick - start) / step)];
};
const bright = color => color !== '.' && parseInt(palette[color].slice(0, 2), 16) > 205;
const count = (art, f) => art.p.flat().filter(f).length;
const opaque = ink => ink !== '.';

test('each shot is a complete native frame and its animation stays within its own viewport', () => {
  assert.equal(sets.length, 4);
  for (const [i, shot] of sets.entries()) {
    assert.equal(shot.w, 320);
    assert.equal(shot.h, 192);
    assert.equal(count(shot, opaque), 320 * 192);
    assert(tracks.some(t => t.start === i * 300));
  }
  assert.equal(new Set(tracks.map(t => t.name)).size, tracks.length);
  for (const t of tracks) {
    assert.equal(t.start % 300, 0);
    assert.equal(t.end, t.start + 300);
    assert.equal(t.cels.length * t.step, 300 + t.step, t.name);
    assert(t.x >= 0 && t.x + t.size <= 320 && t.y >= 0 && t.y + t.size <= 192, t.name);
    for (const cel of t.cels) {
      assert(cel.p.length === t.size && cel.p.every(row => row.length === t.size));
      assert(cel.p.every(row => row.every(t => !opaque(t) || palette[t])));
    }
  }
});

test('the first silver flash waits two seconds, then tears the reflected spire', () => {
  assert.equal(count(frame('silver', 119), bright), 0);
  assert(count(frame('silver', 120), bright) > 6);
  assert.equal(count(frame('wake', 140), opaque), 0);
  assert(count(frame('wake', 228), opaque) > 120);
});

test('the rescue sheet pulls taut once over the rooftops', () => {
  const hem = tick => frame('linen', tick).p.findLastIndex(row => row.some(bright));
  assert(hem(330) - hem(426) >= 8);
  assert(hem(515) > hem(426));
});

test('the road is visible only after the toll and submerges before the cut', () => {
  assert.equal(count(frame('road', 696), opaque), 0);
  assert(count(frame('road', 786), opaque) > 850);
  assert.equal(count(frame('road', 894), opaque), 0);
});

test('the hand places one fare and leaves it in the light', () => {
  const glint = tick => count(frame('glint', tick), bright);
  assert.equal(glint(1032), 0);
  assert(glint(1134) > glint(1158));
  assert(count(frame('payment', 1032), opaque) > 1000);
  const coin = frame('payment', 1194);
  assert(count(coin, opaque) > 160 && count(coin, opaque) < 800);
  assert(count(coin, bright) >= 8);
});

test('ripples cannot cross the rescue sheet or the arm when the sprites overlap', () => {
  // Presentation actors use the top scanline for their one-pixel footprint.
  // ToKi sorts by ground_contact_y before render_layer.
  for (const [front, back] of [['linen', 'foam'], ['payment', 'backwater'], ['road', 'echo']]) {
    const near = track(front), far = track(back);
    assert(
        near.y > far.y || (near.y === far.y && near.layer > far.layer),
        front + ' must draw in front of ' + back);
  }
});

test('the authored actors use the generated strip, order and camera-relative position', () => {
  const opening =
      new URL('../../example_project/OneFareShort/scenes/00_Opening.json', import.meta.url);
  const scene = JSON.parse(readFileSync(opening));
  for (const track of tracks) {
    const {clip} = packTrack(track);
    const actor = scene.entities.find(e => e.category === clip.name);
    assert(actor, clip.name);
    const shot = scene.presentation.shots.find(s => s.at_tick === clip.start);
    const [x, y] = shot.camera_origin;
    assert.deepEqual(actor.position, [x + clip.x, y + clip.y], clip.name);
    assert.deepEqual(actor.size, [clip.size, clip.size]);
    const sprite = actor.rendering;
    assert.equal(sprite.render_layer, clip.layer);
    assert.deepEqual(sprite.grounding.footprint, {offset: [0, 0], size: [clip.size, 1]});
    const idle = sprite.animation_controller.clips.Idle;
    assert.equal(idle.atlas_name, clip.atlas + '.json');
    assert.equal(idle.frame_duration_ms, clip.ms);
    assert.deepEqual(idle.frame_tile_names, clip.frames, clip.name);
  }
});

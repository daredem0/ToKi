// Run from any directory. Check rendered source assets independently of the editor.
import {strict as assert} from 'node:assert';
import {existsSync, readFileSync as read} from 'node:fs';

const base = new URL('../../example_project/OneFareShort/', import.meta.url);
const file = name => new URL(name, base);
const json = name => JSON.parse(read(file(name)));
const assertPNG = path => {
  const b = read(file(path));
  assert.equal(b.readUInt32BE(), 0x89504e47, path);
  return [b.readUInt32BE(16), b.readUInt32BE(20)];
};
const kit = json('entities/kit.json');
assert.deepEqual(kit.collision.size, [10, 6]);
assert.equal(kit.components.combat.health, 5);
const sheets = ['abbey', 'actors', 'relics', 'skills', 'reflections', 'choir', 'cloister'];
for (const name of sheets) {
  const path = 'assets/sprites/' + name;
  const meta = json(path + '.json');
  const [width, height] = assertPNG(path + '.png');
  assert.equal(meta.image, name + '.png');
  for (const [tile, def] of Object.entries(meta.tiles || {})) {
    const [x, y] = def.position, [w, h] = meta.tile_size;
    assert(x >= 0 && y >= 0 && (x + 1) * w <= width && (y + 1) * h <= height, tile);
  }
}
for (const dir of ['up', 'down', 'right', 'left']) {
  for (const [verb, count] of [['walk', 4], ['idle', 2], ['attack', 3]]) {
    const c = kit.animations.clips.find(c => c.state === verb + '_' + dir);
    assert(c, verb + '_' + dir);
    assert.equal(c.frame_tiles.length, count);
    assert(new Set(c.frame_tiles).size >= count);
  }
}
const room = json('scenes/01_Quay.json');
const map = json('assets/tilemaps/harbour.json');
assert.deepEqual(map.size, [50, 36]);
assert.deepEqual(map.tile_size, [16, 16]);
for (const id of ['ring', 'cast', 'hurt', 'hit', 'splash']) {
  assert(existsSync(file('assets/audio/sfx/' + id + '.wav')), id);
}
assert(existsSync(file('assets/audio/music/quay.ogg')));
assert(room.rules.rules.some(
    r => r.trigger.OnKey?.key === 'Interact' &&
        r.actions.some(a => a.PlaySound?.sound_id === 'ring')));
for (const [sceneName, card] of [['02_Landing', 'second_fare'], ['03_Adrift', 'adrift']]) {
  const landing = json('scenes/' + sceneName + '.json');
  assert(
      landing.entities.some(e => e.rendering.static_object_render?.object_name === card),
      sceneName);
  assert(landing.rules.rules.some(r => r.trigger.OnKey?.key === 'Interact'), sceneName);
}
for (const {material, position: [x, y], size: [w, h]} of room.lighting.paint) {
  if (material === 'water')
    assert(x + w <= 338 || x >= 400 || y + h <= 176 || y >= 240, 'Keep the causeway and bell still');
}
const hud = json('ui/vitals.json').root.children;
const cue = hud.find(c => c.kind.tile === 'pulse');
assert(cue?.visible_if.includes('flags.pulse_in_reach'), 'Highlight the pulse key only in range');
assert(cue.visible_if.includes('flags.resonance_ready'));
assert(json('assets/sprites/skills.json').tiles.pulse, 'Provide a lit key silhouette');
console.log('Opening art, crossing, end cards and audio assets present.');

// Look for visible regressions in the shipped atlas pixels and the scene data.
import {strict as assert} from 'node:assert';
import {readFileSync as read} from 'node:fs';
import {test} from 'node:test';
import {inflateSync} from 'node:zlib';

import {palette} from './pixels.mjs';

const root = new URL('../../example_project/OneFareShort/', import.meta.url);
const file = path => read(new URL(path, root));
const json = path => JSON.parse(file(path + '.json'));
const quay = json('scenes/01_Quay');
const sprite = name => json('assets/sprites/' + name);
const kit = json('entities/kit');
const hud = json('ui/vitals').root.children;

// The source generator writes single-IDAT, unfiltered RGBA rows.
function pixels(name) {
  const {image, tile_size: [w, h], tiles} = sprite(name);
  const png = file('assets/sprites/' + image);
  const stride = 4 * png.readUInt32BE(16) + 1;
  assert.equal(png.toString('ascii', 37, 41), 'IDAT');
  const data = inflateSync(png.subarray(41, 41 + png.readUInt32BE(33)));
  return tile => {
    const [x, y] = tiles[tile].position;
    const rows = Array.from({length: h}, (_, j) => {
      const row = (y * h + j) * stride;
      assert.equal(data[row], 0);
      return data.subarray(row + 1 + x * w * 4, row + 1 + (x + 1) * w * 4);
    });
    return Buffer.concat(rows);
  };
}

function mapPixel(mapName, sheet) {
  const tile = pixels(sheet);
  const map = json('assets/tilemaps/' + mapName);
  const [columns] = map.size;
  const [size] = map.tile_size;
  const surface = map.layers[0].tiles.map(id => tile(id.split('/').at(-1)));
  function pixel(x, y) {
    const cell = surface[Math.floor(y / size) * columns + Math.floor(x / size)];
    return cell.readUInt32BE(4 * ((y % size) * size + x % size));
  }
  return pixel;
}

test('Kit faces left only once, including wind-up and recovery', () => {
  const frame = pixels('actors');
  const clips = kit.animations.clips;
  for (const verb of ['walk', 'attack', 'idle']) {
    const source = dir => clips.find(c => c.state === verb + '_' + dir).frame_tiles;
    const right = source('right');
    source('left').forEach((tile, i) => {
      assert(frame(tile).equals(frame(right[i])), tile + ' gets a horizontal flip in ToKi');
    });
  }
});
test('Every plank, hook and rope sits outside the water material', () => {
  const ferry = quay.entities.find(e => e.category === 'ferry');
  const [fx, fy] = ferry.position, [fw, fh] = ferry.size;
  for (const {material, position: [x, y], size: [w, h]} of quay.lighting.paint) {
    if (material === 'water')
      assert(x + w <= fx || fx + fw <= x || y + h <= fy || fy + fh <= y, 'Ferry displacement');
  }
});
test('Local reflected light breaks into animated patches', () => {
  const reflections = quay.entities.filter(e => e.category === 'reflection');
  assert(reflections.length >= 3);
  const names = new Set();
  for (const e of reflections) {
    const idle = e.rendering.animation_controller.clips.Idle;
    assert(new Set(idle.frame_tile_names).size >= 4);
    names.add(idle.frame_duration_ms);
  }
  assert(names.size > 1, 'Avoid synchronized bobbing');
});
test('Mist stays near the water, lamps read against the banks and graphics are accessible', () => {
  const fog = quay.atmosphere?.fog;
  assert(fog?.enabled && fog.top + fog.height <= 36 * 16 && fog.density > 0);
  assert(quay.lighting.lights.some(l => l.intensity > 1 && l.preset === 'warm_lantern'));
  assert(file('project.toml').toString().includes('open_graphics_settings'));
});
test('All three slots remain visible along the parapet without covering playable terrain', () => {
  for (const id of ['cast', 'resonance', 'dodge']) {
    const slot = hud.find(c => c.id === id);
    assert(slot && !slot.visible_if, id + ' is always visible');
    const [x, y] = slot.layout.offset, [w, h] = slot.layout.size;
    assert(y >= 164 && y + h <= 192 && x >= 106 && x + w <= 214);
    assert(sprite(slot.kind.atlas).tiles[slot.kind.tile]);
  }
});
test('Retry text uses original colours and the ending title is held for a fresh key', () => {
  assert.equal(json('scenes/03_Adrift').lighting?.style, 'original');
  const end = json('scenes/05_Fare');
  assert(end.entities.some(e => e.rendering.static_object_render?.object_name === 'title'));
  const returnRule = end.rules.rules.find(r => r.actions.some(a => a.SwitchScene?.scene_name === '00_Menu'));
  assert.equal(returnRule.trigger.OnKey.key, 'Interact');
});
test('Both pulse states use the same key position and a distinct image', () => {
  for (const tile of ['charged', 'pulse']) {
    const cue = hud.find(c => c.kind.tile === tile);
    assert.deepEqual(cue.layout, hud.find(c => c.id === 'resonance').layout);
    assert(cue.visible_if.includes('flags.resonance_ready'));
    assert.equal(cue.visible_if.includes('flags.pulse_in_reach'), tile === 'pulse');
  }
  const image = pixels('skills');
  assert(!image('resonance').equals(image('charged')));
  assert(!image('charged').equals(image('pulse')));
});
test('An arch and a sconce cast different shapes, not a row of recoloured copies', () => {
  const tile = pixels('reflections');
  const mask = key => tile(key).filter((_, i) => i % 4 === 3);
  assert(!mask('lamp0').equals(mask('vault0')));
  for (const kind of ['vault', 'lamp', 'eddy']) {
    const frames = Array.from({length: 8}, (_, i) => tile(kind + i).toString('hex'));
    assert.equal(new Set(frames).size, 8);
  }
});
test(
    'optional memories are named on discovery and shown separately from the fare and skill meters',
    () => {
      const memories = json('ui/memories');
      assert(memories.startup_visible);
      const icons = memories.root.children.filter(c => c.kind.atlas === 'memories');
      assert.equal(icons.length, 3);
      const art = pixels('memories');
      const mask = new Set();
      for (const [tile, condition] of [
               ['sleeve', 'flags.sleeve_found && !flags.boat_found'],
               ['boat', 'flags.boat_found && !flags.sleeve_found'],
               ['both', 'flags.sleeve_found && flags.boat_found']]) {
        const entry = icons.find(c => c.kind.tile === tile);
        assert.equal(entry.visible_if, condition);
        assert.equal(entry.title, 'Memories');
        const [x, y] = entry.layout.offset, [w, h] = entry.layout.size;
        // A conversation covers x=24..296, down to y=188. Keep the whole strip behind it.
        assert(x >= 24 && x + w < 106 && y >= 164 && y + h <= 188);
        mask.add(art(tile).toString('hex'));
      }
      assert.equal(mask.size, 3);
      for (const [name, item] of [['sleeve', 'yellow sleeve'], ['toy_boat', 'toy boat']]) {
        const title = json('dialogs/' + name).nodes.at(-1).speaker_name.toLowerCase();
        assert(title.includes('memory found') && title.includes(item));
      }
    });
test('the keepsakes stay visible from the centre of their approach lanes', () => {
  for (const [scene, category, x, y] of [
           ['02_WashHouse', 'basket', 152, 163], ['03_Nave', 'Toy boat', 712, 384]]) {
    const room = json('scenes/' + scene);
    const item = room.entities.find(e => e.category === category);
    const dx = Math.abs(item.position[0] + item.size[0] / 2 - x);
    const dy = Math.abs(item.position[1] + item.size[1] / 2 - y);
    assert(Math.max(dx, dy) >= 17, category + ' overlaps Kit');
    const prompts = room.rules.rules.flatMap(r => r.conditions)
                        .map(c => c.WithinRange)
                        .filter(range => range?.target.Entity === item.id);
    assert(
        prompts.length > 0 &&
        prompts.every(range => range.area.Circle.radius >= Math.hypot(dx, dy)));
  }
});

test('Nave ripples cross the tile joins in both directions', () => {
  const pixel = mapPixel('nave', 'cloister');
  const [size] = json('assets/tilemaps/nave').tile_size;

  // Check for a strip of uninterrupted base colour where two tiles meet.
  function checkJoins(left, top, width, height, bank = 0) {
    const x0 = left * size, x1 = (left + width) * size;
    const y0 = top * size + bank, y1 = (top + height) * size - bank;
    const connected = (count, sample) => {
      const shared = new Set();
      for (let i = 0; i < count; i++) {
        const [a, b] = sample(i);
        assert.equal(a & 255, 255, 'Water must stay opaque');
        assert.equal(b & 255, 255, 'Water must stay opaque');
        if (a === b) shared.add(a);
      }
      return shared.size > 1;
    };
    for (let x = x0 + size; x < x1; x += size)
      assert(
          connected(y1 - y0, i => [pixel(x - 1, y0 + i), pixel(x, y0 + i)]),
          'Vertical seam at x=' + x);
    for (let y = (top + 1) * size; y < y1; y += size)
      assert(
          connected(x1 - x0, i => [pixel(x0 + i, y - 1), pixel(x0 + i, y)]),
          'Horizontal seam at y=' + y);
  }
  checkJoins(21, 35, 19, 4, 7);
  checkJoins(18, 55, 2, 7);
  checkJoins(40, 55, 2, 7);
});

test('ferns bend at the tips and hanging vines keep their anchors', () => {
  const tile = pixels('canopy');
  const anchored = (name, x, y) => {
    const poses = Array.from({length: 8}, (_, i) => tile(name + i));
    for (const pose of poses) assert.equal(pose[4 * (y * 64 + x) + 3], 255);
    assert(new Set(poses.map(pose => pose.toString('hex'))).size >= 5);
  };
  anchored('fern', 32, 55);
  anchored('vine', 25, 0);
});

test('the Grove has no missing terrain pixels along the scrolling river', () => {
  const tile = pixels('grove');
  const cells = json('assets/tilemaps/grove').layers[0].tiles;
  for (const id of new Set(cells)) {
    const data = tile(id.split('/').at(-1));
    for (let i = 3; i < data.length; i += 4) assert.equal(data[i], 255, id);
  }
});

test('moving petals and foam never pass over a carved clue', () => {
  const {entities} = json('scenes/03b_Grove');
  const current = pixels('petals');
  const marks = entities.filter(e => e.category === 'Spillway');
  function clearOfMarks({position: [x, y]}, frame) {
    const pose = current(frame);
    for (const {position: [mx, my]} of marks) {
      for (let j = Math.max(my, y); j < Math.min(my + 16, y + 32); j++)
        for (let i = Math.max(mx, x); i < Math.min(mx + 16, x + 32); i++)
          assert.equal(
              pose[((j - y) * 32 + i - x) * 4 + 3], 0,
              frame + ' overlaps clue at ' + mx + ',' + my);
    }
  }
  for (const e of entities.filter(e => e.category === 'Current'))
    for (const frame of e.rendering.animation_controller.clips.Idle.frame_tile_names)
      clearOfMarks(e, frame);
});

function inks(keys) {
  return new Set([...keys].map(key => parseInt(palette[key] + 'ff', 16)));
}

test('Grove currents and reflections stay behind trunks, banks and water lilies', () => {
  const bg = mapPixel('grove', 'grove');
  const water = inks('rwtZTM');
  const streams =
      json('scenes/03b_Grove')
          .entities.filter(e => e.category === 'Current' || e.category === 'Reflection');
  assert(streams.length > 0);
  for (const {id, position: [x, y], size: [width], rendering} of streams) {
    const clip = rendering.animation_controller.clips.Idle;
    const frame = pixels(clip.atlas_name.split('.')[0]);
    const changes = new Set();
    for (const name of clip.frame_tile_names) {
      const pose = frame(name);
      changes.add(pose.toString('hex'));
      for (let offset = 0; offset < pose.length / 4; offset++) {
        if (!pose[4 * offset + 3]) continue;
        const column = x + offset % width, row = y + Math.floor(offset / width);
        assert(water.has(bg(column, row)), name + ' outside the water at ' + column + ',' + row);
      }
    }
    assert(changes.size >= 4, 'lost water motion at ' + id);
  }
});

// Check the finished tiles along the direction of travel. Count bright edge pixels
// across each tread so a chip or a dark joint cannot truncate its apparent width.
for (const [map, atlas, x, y, depth, east] of [
         ['quay', 'abbey', 168, 10, 24, false], ['wash', 'laundry', 872, 144, 32, false],
         ['nave', 'cloister', 792, 176, 32, false], ['grove', 'grove', 1440, 232, 48, true]]) {
  test(map + ' steps widen towards Kit and point through the exit', () => {
    const pixel = mapPixel(map, atlas);
    const sample = (u, v) => east ? pixel(x + depth - 1 - v, y + u) : pixel(x + u, y + v);
    const stone = inks('dlg'), mint = inks('hfm');
    const widths = [], marks = [];
    for (let v = 0; v < depth; v++) {
      let edge = 0, arrow = 0;
      for (let u = -14; u <= 14; u++) {
        const p = sample(u, v);
        if (stone.has(p)) edge++;
        if (mint.has(p)) arrow = Math.max(arrow, 1 + Math.abs(u));
      }
      if (arrow) marks.push(arrow);
      widths.push(edge);
    }
    assert.equal(marks.length, 8, 'two chevrons');
    for (const tip of [0, 4]) assert(marks[tip] < marks[tip + 3], 'tip faces the destination');
    const far = Math.max(...widths.slice(0, depth / 3));
    const near = Math.max(...widths.slice(-depth / 3));
    assert(far >= 8 && near > far, 'perspective should widen towards the approach');
  });
}

test('the raised road cannot draw over the bell frame or block either shoulder', () => {
  const prop = id => quay.entities.find(e => e.id === id);
  const road = prop(22);
  for (const bell of [prop(16), prop(17)]) {
    const foot = bell.rendering.grounding.footprint;
    assert(bell.position[1] + foot.offset[1] + foot.size[1] > road.position[1] + road.size[1]);
    // Allow the small overhanging beam, leaving the full left lane for Kit's feet.
    assert(bell.position[0] + bell.size[0] <= road.position[0] + 4);
  }
  assert.equal(prop(18).position[0] + 8, prop(16).position[0] + 16);
});

test('the fire is animated while both bowls remain fixed', () => {
  const embers = json('scenes/01_Cottage').entities.find(e => e.category === 'hearth');
  assert(embers);
  const clip = embers.rendering.animation_controller.clips.Idle;
  const poses = clip.frame_tile_names.map(pixels('dock'));
  const posesSeen = new Set(poses.map(frame => frame.toString('hex')));
  assert(posesSeen.size >= 6);
  assert(embers.position[1] >= 68);
});

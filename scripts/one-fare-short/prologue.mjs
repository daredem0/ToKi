// The four cutaways use ordinary tiles and animated actors. Their coordinates are local
// to one 320 × 192 viewport. A shot is five seconds at sixty simulation ticks per second.
import {Art, atlas} from './pixels.mjs';
import {belfry} from './prologue-bell.mjs';
import {rail} from './prologue-fare.mjs';
import {submerged} from './prologue-glass.mjs';
import {rooftops} from './prologue-linen.mjs';

export function paintPrologue() {
  const tracks = [];
  const sets = [submerged, rooftops, belfry, rail].map((paint, i) => {
    const start = 300 * i;
    const set = new Art(320, 192);
    const animate = (name, [x, y, size], step, layer, draw) => {
      const cels = [];
      // Guard the cut with one final cel so Once never advances out of the strip.
      for (let t = 0; t <= 300; t += step) {
        const image = new Art(320, 192);
        draw(image, t);
        cels.push(image.tile(x, y, size));
      }
      tracks.push({name, x, y, size, step, layer, start, end: start + 300, cels});
    };
    paint(set, animate);
    return set;
  });
  return {sets, tracks};
}

export function packTrack({name, x, y, size, step, layer, start, end, cels}) {
  const sheet = 'prologue_' + name;
  const tiles = {};
  const seen = new Map();
  const frames = cels.map(cel => {
    const id = cel.p.map(row => row.join('')).join('');
    if (!seen.has(id)) {
      const key = name + '_' + seen.size;
      seen.set(id, key);
      tiles[key] = cel;
    }
    return seen.get(id);
  });
  const clip = {
    name,
    x,
    y,
    size,
    layer,
    start,
    end,
    atlas: sheet,
    frames,
    ms: step * 1000 / 60,
    loop: false
  };
  return {clip, tiles};
}

function writeClip(track) {
  const {clip, tiles} = packTrack(track);
  atlas(clip.atlas, tiles, clip.size, Math.ceil(Math.sqrt(Object.keys(tiles).length)));
  return clip;
}

export function buildPrologue() {
  const {sets, tracks} = paintPrologue();
  return {sets, clips: tracks.map(writeClip)};
}

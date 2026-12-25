import {grain} from './grove-plants.mjs';
import {Art, atlas} from './pixels.mjs';
import {reflection} from './river.mjs';

const shallows = 'ZtTM', depths = 'rwtZ';
const waterInks = new Set(shallows + depths);

// Each band is drawn across the bank, independent of map cell boundaries.
export function pool(a, x, y, w, h, deep = false) {
  for (let j = 0; j < h; j++)
    for (let i = 0; i < w; i++) {
      // Neighbouring reflections have different wavelengths. The long waves
      // carry the short ones, so neither the tile grid nor a diagonal grid reads.
      const crest = Math.sin(i * .022 + j * .037);
      const lull = Math.cos(i * .051 - j * .029);
      const t = .33 * crest + .24 * lull + .65 * Math.sin(i * .116 + j * .98 + 2.9 * crest) +
          .48 * Math.cos(j * .76 - i * .069 + 2.1 * lull) + .26 * Math.sin(j * .29 + i * .47);
      const c = t > 1.3 ? 3 : t > .85 ? 2 : t < -.95 ? 0 : 1;
      a.rect(i + x, j + y, 1, 1, (deep ? depths : shallows)[c]);
    }
}
function falls(t) {
  const a = new Art(64, 64);
  for (let x = 14; x < 48; x++) {
    const s = grain(x, 31), width = Math.round(1 + s * 3);
    if (s < .17) continue;
    const len = 51 + Math.round(grain(x, 38) * 5);
    const offset = x < 28 ? -1 : 1;
    const tone = x < 18 || x > 42 ? 'T' : s < .59 ? 'V' : s < .76 ? 'U' : 'h';
    a.rect(x, 1, width, len - 15, tone);
    a.line(x, len - 15, x + offset, len, tone);
    a.rect(x + offset, len - 14, width, 15, tone);
    for (let i = 0; i < 3; i++) {
      const y = (Math.floor(grain(x, i) * 56) + t * 7) % 56;
      a.rect(x + (y > 37 ? offset : 0), y, 1, Math.min(56 - y, 3 + i * 4), s < .53 ? 'U' : 'f');
    }
  }
  a.oval(32, 57, 29, 5, 'u');
  a.oval(32, 56, 25, 4, 'U');
  for (let i = 0; i < 27; i++) {
    const x = 10 + Math.round(grain(i, 22) * 42);
    const y = 55 + Math.round(Math.sin(i + t * Math.PI / 4) * 1.5);
    a.oval(x, y, 5, 2, 'h');
    a.oval(x, y - 2, 3, 2, 'f');
  }
  for (let i = 0; i < 23; i++) {
    const q = (t + i) % 8 / 8, s = i % 2 ? 1 : -1;
    const x = 32 + s * (10 + q * 19);
    a.rect(x, 54 - Math.sin(q * Math.PI) * (5 + grain(i, 22) * 9), 1, 2, i % 3 ? 'U' : 'e');
  }
  a.rect(11, 58 + t % 4, 9, 1, 'h');
  a.rect(37, 60 - (t % 4), 12, 1, 'f');
  return a;
}
function current(t, direction) {
  const a = new Art(32, 32);
  for (let i = 0; i < 13; i++) {
    const x = (Math.round(grain(i, 22) * 32) + t * 4) % 32;
    const y = 8 + Math.round(grain(15, i) * 15);
    a.rect(x, y, 1 + i % 6, 1, i % 4 ? 'V' : 'h');
  }
  const x = 1 + t * 4;
  a.stamp(x - 2, 11 + Math.round(Math.sin(t * .78) * 2), '...Y. .YXXY XXzX. ..X..');
  a.rect(x - 6, 16, 5, 1, 'U');
  if (direction < 0)
    for (const row of a.p) row.reverse();
  return a;
}

function ripple(name) {
  const match = /^(east|west|eddy)_\d+_([0-7])$/.exec(name);
  if (!match) throw Error('Unknown Grove water frame ' + name);
  const [, flow, phase] = match;
  if (flow === 'eddy') return reflection(flow, Number(phase));
  return current(Number(phase), flow === 'east' ? 1 : -1);
}

// Use the painted shoreline as a stencil, even where a root or a lily
// occupies only part of a tile. The same stencil applies to every phase.
function clipToWater(frame, mask) {
  for (let y = 0; y < mask.h; y++)
    for (let x = 0; x < mask.w; x++)
      if (!waterInks.has(mask.p[y][x])) frame.p[y][x] = '.';
  return frame;
}

function surfaceFrames(terrain, entities) {
  const frames = {};
  for (const {position, rendering} of entities) {
    const clip = rendering?.animation_controller?.clips?.Idle;
    if (clip?.atlas_name !== 'petals.json') continue;
    const mask = terrain.tile(...position, 32);
    for (const name of clip.frame_tile_names) {
      if (frames[name]) throw Error('Each stretch of water needs its own frames: ' + name);
      frames[name] = clipToWater(ripple(name), mask);
    }
  }
  return frames;
}

export function buildStream(terrain, entities) {
  const mist = {};
  for (let i = 0; i < 8; i++) mist['falls' + i] = falls(i);
  atlas('spring', mist, 64, 4);
  atlas('petals', surfaceFrames(terrain, entities), 32, 8);
}

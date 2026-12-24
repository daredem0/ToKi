// The fifth shot uses the playable harbour and a second drawing of Kit bracing the oar.
import {Art, atlas, objects} from './pixels.mjs';
import {ferry} from './props.mjs';
import {kit} from './cast.mjs';
import {fire, ice, ink, river, wood} from './harbour-paint.mjs';
import {isHarbourWater} from './harbour.mjs';

function braces(pull) {
  const sprite = kit('left', 'idle', 0);
  const a = new Art(32, 32);
  for (let y = 0; y < 32; y++) {
    // Brace the back foot before leaning against the line. Leave both boots planted.
    const shift = Math.round(pull * Math.max(0, 19 - y) / 18);
    a.stamp(shift, y, [sprite.p[y]], true);
  }
  return a;
}

function hawser(slack) {
  const a = new Art(32, 32);
  for (let x = 0; x <= 20; x++) {
    const y = 8 + x / 10 + Math.sin(x / 20 * Math.PI) * slack;
    a.rect(x + 5, y, 1, 3, ink);
    a.rect(x + 5, y, 1, 1, wood[x % 4 ? 6 : 4]);
    a.rect(x + 5, y + 1, 1, 1, wood[3]);
  }
  return a;
}

function sign(swing) {
  const a = new Art(32, 32);
  for (const x of [8, 24]) {
    a.line(16, 0, x + swing, 12, ink);
    a.line(16, 0, x + swing, 11, wood[5]);
  }
  // An old pilchard, split through the tail, with a bright missing nail.
  for (let y = -5; y <= 5; y++) {
    const x = Math.floor(y * y / 6), left = 5 + swing + x;
    a.rect(left, y + 16, 20 - 2 * x, 1, ink);
    if (Math.abs(y) < 5) a.rect(left + 1, y + 16, 18 - 2 * x, 1, ice[y < 0 ? 2 : 4]);
    a.line(24 + swing, 16, 28 + swing, 16 + y, ice[y < 0 ? 1 : 3]);
    a.rect(21 + swing + Math.round(y / 3), 16 + y, 1, 1, ink);
  }
  a.rect(9 + swing, 14, 2, 2, ink);
  a.rect(9 + swing, 14, 1, 1, fire[6]);
  a.line(13 + swing, 19, 17 + swing, 19, ice[6]);
  return a;
}

export function buildMooring(town) {
  objects('tender', {moor: ferry(false), homeward: homeward()});
  const tiles = {};
  for (let i = 0; i <= 5; i++) {
    tiles['brace' + i] = braces(i);
    tiles['hemp' + i] = hawser(i);
    tiles['sign' + i] = sign(i - 3);
  }
  for (let i = 0; i < 8; i++) tiles['coal' + i] = hearth(i);
  atlas('dock', tiles, 32, 6);
  return glints(town);
}

// Shimmer follows the open pixels of the painted river. A 32 px square can
// straddle an irregular shore without laying a wave across a beam or a boat.
export const pools = [
  [237, 92], [565, 77], [90, 213, true], [231, 426, true], [289, 495],
  [200, 476], [396, 529], [353, 538], [557, 488], [507, 193], [491, 183],
  [309, 184], [218, 198], [541, 221], [639, 413, true], [32, 362], [173, 492],
  [117, 506], [334, 185], [76, 195], [707, 427], [60, 274], [271, 181],
];

function gleam(town, [cx, y, warm], frame, index) {
  const a = new Art(32, 32);
  for (let i = 0; i < 10; i++) {
    const angle = frame * Math.PI / 4 + i * 7.3 + index;
    const dx = (i * 13 + index * 7) % 17 - 8;
    const x = 16 + (warm ? dx * .45 : dx) + Math.sin(angle) * 3;
    const height = 2 + i * 2.8 + Math.sin(angle * 2);
    const len = 1 + Math.round((1 + Math.cos(angle)) * (i % 3 + 1));
    if (len < 2) continue;
    const tint = warm ? fire[3 + i % 3] : river[4 + (i % 3)];
    a.rect(x - len / 2, height, len, 1, tint);
  }
  for (let j = 0; j < 32; j++)
    for (let i = 0; i < 32; i++) {
      const px = cx + i - 16, py = y + j;
      const boat = px >= 240 && px < 320 && py >= 416 && py < 496;
      if (boat || !isHarbourWater(town, px, py)) a.p[j][i] = '.';
    }
  return a;
}

function glints(town) {
  const tiles = {};
  pools.forEach((pool, index) => {
    for (let i = 0; i < 8; i++) tiles['pool' + index + '_' + i] = gleam(town, pool, i, index);
  });
  atlas('tidelight', tiles, 32, 16);
}

function homeward() {
  const a = new Art(32, 32);
  a.oval(16, 23, 12, 3, ink);
  for (const x of [11, 20]) {
    a.rect(x, 6, 4, 18, ink);
    a.rect(x + 1, 7, 1, 16, wood[5]);
  }
  a.rect(3, 5, 26, 14, ink);
  a.rect(4, 6, 24, 11, wood[3]);
  a.rect(4, 6, 23, 1, wood[6]);
  a.rect(5, 12, 22, 1, wood[1]);
  a.stamp(8, 8, `
    ...g.......g...
    ..ggg......g...
    ..ggg......g...
    ..ggg....g.g.g.
    .ggggg....ggg..
    ...g.......g...
  `);
  a.rect(11, 8, 1, 1, fire[6]);
  return a;
}

// Let the flame tips move independently of the cast grate and the glowing coals.
function hearth(frame) {
  const a = new Art(32, 32);
  a.rect(6, 8, 20, 9, ink);
  for (const [x, height, phase] of [[10, 5, 0], [15, 7, 3], [20, 6, 5], [23, 3, 2]]) {
    const t = frame * Math.PI / 4 + phase;
    const h = Math.round(height + 1.6 * Math.sin(t));
    for (let j = 0; j < h; j++) {
      const offset = Math.sin(t + j * .6) * j / 4;
      const radius = Math.max(0, Math.floor(2.9 * (1 - j / h)));
      a.rect(x + offset - radius, 16 - j, 1 + 2 * radius, 1, fire[4]);
      if (radius) a.rect(x + offset + 1 - radius, 16 - j, radius * 2 - 1, 1, fire[j < 3 ? 7 : 6]);
    }
  }
  a.rect(11 + frame % 2, 15 - frame, 1, 1, fire[5]);
  return a;
}

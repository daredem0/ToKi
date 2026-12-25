import {Art, atlas} from './pixels.mjs';
import {pool} from './wash-court.mjs';
import {ice} from './harbour-paint.mjs';
import {spouts, ripples} from './wash-details.mjs';

function spring(a, i, t) {
  const d = spouts[i][2];
  for (let j = 0; j < d; j++) {
    const x = 15 + Math.round(.6 * Math.sin(i + .41 * j - t * Math.PI / 4));
    const k = (j + i * 7 - t * 2 + 16) % 8;
    a.rect(x - 1, j, 3, 1, pool[7]);
    a.rect(x, j, 1, 1, ice[k < 3 ? 5 : 7]);
    if (k === 3) a.rect(x + 1, j, 1, 2, ice[7]);
  }
  a.oval(16, d, 4, 1, ice[5]);
  for (let k = 0; k < 5; k++) {
    const phase = ((t + k * 5 + i) % 8) / 8;
    const x = 16 + (2 + 6 * phase) * (k % 2 ? 1 : -1);
    a.rect(x, d - Math.sin(Math.PI * phase) * (3 + k % 3), 1, 1, ice[7]);
  }
  a.oval(16, d, 6 + (t + i * 3) % 5, 2, ice[4], false);
}

function eddy(a, i, t) {
  for (let j = 0; j < 11; j++) {
    const u = (t + i + j * 3) % 8;
    const x = 10 + (i + j * 13) % 10 + 3 * Math.sin(u * Math.PI / 4);
    const y = 2 + j * 2.5;
    const d = [1, 4, 5, 7, 5, 2, 0, 0][u];
    if (d) a.rect(x - d, y, d * 2, 1, pool[4 + (j + i) % 4]);
  }
}

export function flowFrames(hall) {
  const frames = {};
  for (const [prefix, points, draw] of [['drip', spouts, spring], ['eddy', ripples, eddy]]) {
    for (const [i, [x, y]] of points.entries()) {
      for (let t = 0; t < 8; t++) {
        const a = new Art(32, 32);
        draw(a, i, t);
        for (let j = 0; j < 32; j++)
          for (let u = 0; u < 32; u++) {
            const v = y + j + (prefix === 'eddy' ? -16 : 8);
            if (prefix === 'drip' && j <= 6) continue;
            if (!pool.includes(hall.p[v][x - 16 + u])) a.p[j][u] = '.';
          }
        frames[prefix + i + '_' + t] = a;
      }
    }
  }
  return frames;
}

export function runningWater(hall) {
  atlas('washflow', flowFrames(hall), 32, 16);
}

// The same empty space moves from the centre of the coat to the broken pane.
// Both sets are ordinary scene tiles. The two actors start together on entry.
import {pack} from './harbour.mjs';
import {Art, atlas} from './pixels.mjs';
import {beneath, casement} from './pool-glass.mjs';
import {chamber, collapse} from './pool-iron.mjs';
import {packTrack} from './prologue.mjs';

function track(name, y, size, paint) {
  const step = 3, end = 360;
  const cels = [];
  for (let tick = 0; tick <= end; tick += step) {
    const a = new Art(size, size);
    paint(a, tick);
    cels.push(a);
  }
  return {name, x: (320 - size) / 2, y, size, layer: 1, step, start: 0, end, cels};
}

export function poolArt() {
  return {
    sets: [chamber(), casement()],
    tracks: [
      track('iron', 0, 192, (a, t) => collapse(a, Math.min(132, t))),
      track('hood', 256, 160, (a, t) => beneath(a, Math.max(0, t - 132)))
    ]
  };
}

export function buildPool() {
  const {sets, tracks} = poolArt();
  const pit = new Art(320, 432);
  pit.rect(0, 0, 320, 432, 'i');
  pit.stamp(0, 0, sets[0].p);
  pit.stamp(0, 240, sets[1].p);
  pack('pool', 'The still pool', pit, () => true);
  return tracks.map(track => {
    const {clip, tiles} = packTrack(track);
    clip.atlas = 'pool_' + clip.name;
    atlas(clip.atlas, tiles, clip.size, Math.ceil(Math.sqrt(Object.keys(tiles).length)));
    return clip;
  });
}

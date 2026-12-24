// Stack the sets in world space with six tiles of darkness between them so a
// lamp on one set never illuminates the next. Camera coordinates are pixels.
import {Art} from './pixels.mjs';
import {harbourArt, pack} from './harbour.mjs';
import {buildMooring} from './mooring.mjs';
import {buildPrologue} from './prologue.mjs';

export const rail = [216, 360];
export const spacing = 288;

export function buildOpening() {
  const village = harbourArt();
  buildMooring(village);
  const {sets, clips} = buildPrologue();
  const reel = new Art(320, spacing * 4 + 192);
  reel.rect(0, 0, reel.w, reel.h, 'i');
  sets.forEach((set, shot) => reel.stamp(0, spacing * shot, set.p));
  const [x, y] = rail;
  const landing = village.p.slice(y, y + 192).map(row => row.slice(x, x + 320));
  reel.stamp(0, 4 * spacing, landing);
  pack('lowbank', 'A year after the flood', reel, () => true);
  return clips;
}

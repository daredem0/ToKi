import {grain, tuft} from './grove-plants.mjs';
import {Art} from './pixels.mjs';

function root(a, base, lean, bark) {
  for (let x = 0; x < a.w; x++) {
    const y = base + Math.round(lean * Math.sin(.126 * x + base * .2) + Math.cos(.29 * x));
    for (const [j, color] of [...bark].entries()) a.rect(x, y + j, 1, 1, color);
    if (grain(x, base) > .65) a.rect(x, y + 3, 2, 1, 'K');
    if (grain(x, base + 5) > .74) a.rect(x, y + 1, 2, 1, 'H');
  }
}
export function roots() {
  // Cut the woven bridge into the same four sections as the rising water.
  const a = new Art(64, 32);
  a.rect(0, 4, 64, 23, 'A');
  root(a, 2, 1, 'AGqGpKkA');
  root(a, 8, 2, 'AqJpKKSkA');
  root(a, 17, -4, 'ACoJBKKSkA');
  root(a, 14, 4, 'AoJpJKSkkA');
  root(a, 22, -1, 'AHqGpKoECA');
  for (const [x, y] of [[6, 6], [24, 5], [42, 8], [54, 4], [12, 27], [31, 26], [50, 28]]) {
    tuft(a, x, y, 5, 'EFGH');
    a.stamp(x - 2, y - 4, 'h..G.. .H..H. ..G..I ...FHG ...G..');
  }
  for (const x of [6, 33, 57]) a.stamp(x - 2, 14, '..m.. .hfh. mfefm .hfh. ..m..');
  const pieces = {};
  for (let i = 0; i < 4; i++) {
    const section = new Art(16, 32);
    section.stamp(-16 * i, 0, a.p);
    pieces['root' + i] = section;
  }
  return pieces;
}

import {cord, dice, fire, ice, ink, moss, plank, post, print, river, stone, stripe, wood} from './harbour-paint.mjs';
import {flowers, ivy, lantern, reeds} from './harbour-props.mjs';
import {masonry} from './harbour-walls.mjs';

// The surviving gallery alternates empty and glazed bays. Fewer panes still
// glow as the arcade falls into the channel beside the west bell.
function bay(a, x, y, w, height, style) {
  const lip = Math.floor(w / 2);
  const mid = x + lip, shoulder = y - height + lip;
  const r = lip - 6, light = style === 'glass';
  for (let j = y - height; j <= y; j++) {
    for (let i = -lip; i <= lip; i++) {
      const dx = Math.abs(i), v = Math.min(0, j - shoulder);
      const d = Math.hypot(dx, v);
      if (d >= lip) continue;
      let c = ink;
      if (d < r - 2 && style !== 'ruin') {
        c = light ? ice[Math.max(2, 6 - Math.floor((j - shoulder + 18) / 9))] : river[1];
        if (dx % 9 < 2 || j >= shoulder && (j - shoulder) % 17 === 0)
          c = dx % 9 === 0 ? stone[1] : stone[2];
      }
      if (d >= r) {
        const seam = v === 0 ? j % 8 === 0 : Math.abs(Math.sin(Math.atan2(v, i) * 11)) < .21;
        c = seam ? stone[1] : d > lip - 1 ? stone[6] : d < r + 1 ? stone[2] : stone[4];
      }
      a.rect(mid + i, j, 1, 1, c);
    }
  }
  stripe(a, x, y, w, [stone[6], stone[4], stone[2], stone[1], ink]);
  if (light) {
    for (const side of [-1, 1]) {
      a.line(mid, shoulder - 12, mid + side * 8, shoulder - 1, stone[1]);
      a.line(mid, shoulder + 11, mid + side * 8, shoulder - 1, stone[1]);
    }
    a.oval(mid, shoulder, 3, 5, ice[7]);
    a.oval(mid, shoulder, 2, 4, fire[6], false);
  }
}

function pillar(a, x, y, h, mossy) {
  masonry(a, x - 6, y - h, 12, h);
  for (const j of [y - h, y - h + 18, y - 10]) {
    stripe(a, x - 9, j, 18, [stone[1], stone[6], stone[4], stone[3], ink]);
    a.rect(x - 7, j + 1, 4, 1, stone[7]);
  }
  if (mossy) ivy(a, x - 4, y - h + 8, Math.floor(h * .65), true);
}

function arcades(a, left, bottom, styles, h) {
  const w = styles.length * 52;
  masonry(a, left - 3, bottom - h, w + 6, h);
  stripe(a, left, bottom - h, w, [stone[5], stone[3], stone[2], ink]);
  for (let i = 0; i < styles.length; i++) {
    const x = left + i * 52;
    bay(a, x + 5, bottom - 6, 42, h - 17, styles[i]);
    pillar(a, x, bottom, h, i % 3 === 1);
  }
  pillar(a, left + w, bottom, h, false);
}

// Shallow basins catch the blue reflected light under the spouts.
function basin(a, x, y, w, depth) {
  a.rect(x - 1, y - 1, w + 2, depth + 1, ink);
  for (let j = 0; j < depth; j++) {
    const u = x - Math.round(j * .17);
    const width = w + 2 * (x - u);
    a.rect(u, y + j, width, 1, river[j < 4 ? 1 : 3]);
    for (const v of [u, u + width - 5]) {
      a.rect(v, y + j, 5, 1, stone[j % 8 ? 5 : 2]);
      a.rect(v + 1, y + j, 1, 1, stone[j % 8 ? 6 : 1]);
      a.rect(v + 4, y + j, 1, 1, stone[2]);
    }
  }
  const roll = dice(x + y);
  for (let i = 0; i < w; i++) {
    const u = x + 5 + roll(w - 13);
    a.rect(u, y + 3 + roll(depth - 4), 2 + roll(4), 1, river[2 + roll(5)]);
  }
  const d = Math.floor(depth * .17);
  stripe(a, x - d, y + depth, w + d * 2, [stone[7], stone[5], stone[3], stone[2], ink]);
}

function spout(a, x, y) {
  a.oval(x, y, 7, 7, stone[1]);
  a.oval(x, y, 6, 6, wood[5], false);
  a.oval(x, y, 4, 4, wood[3]);
  a.rect(x - 3, y, 7, 7, wood[1]);
  a.rect(x - 2, y + 1, 5, 5, wood[5]);
  a.rect(x - 2, y + 2, 1, 4, wood[7]);
  a.rect(x - 3, y + 5, 7, 3, wood[2]);
  a.rect(x - 2, y + 5, 5, 1, wood[6]);
}

function gallery(a) {
  arcades(a, 269, 268, ['glass', 'ruin', 'bars', 'glass', 'ruin', 'glass', 'bars'], 60);
  for (const x of [295, 347, 399, 451, 503, 555, 607]) {
    basin(a, x - 21, 264, 42, 17);
    spout(a, x, 256);
  }
  for (const [x, h] of [[266, 24], [326, 35], [483, 22], [593, 29]])
    ivy(a, x, 207, h, true);
  for (const x of [267, 427, 628]) flowers(a, x, 277, 10);
  // A pair of small iron masks flank the entrance. The two larger shapes
  // on the crossing wake one after the other.
  for (const x of [307, 327]) {
    post(a, x, 310, 24, true);
    print(a, x - 5, 273, `
      ....222....
      ...25432...
      ..2544432..
      .254332232.
      .253222132.
      .231111112.
      22554444522
      23412221232
      23111111132
      21123332112
      22222222222`, plank);
  }
}

function washArch(a) {
  arcades(a, 492, 619, ['ruin', 'glass'], 49);
  for (const x of [518, 570]) {
    basin(a, x - 20, 616, 40, 29);
    spout(a, x, 603);
  }
  ivy(a, 486, 586, 55, true);
  ivy(a, 593, 595, 39, true);
  for (const x of [381, 680]) {
    pillar(a, x, 716, 88, true);
    reeds(a, x - 8, 725);
  }
  // Near edge of the vault behind the player. Keep the centre open for HUD.
  for (const x of [402, 559]) {
    masonry(a, x, 732, 60, 36);
    bay(a, x + 7, 761, 46, 26, 'ruin');
    ivy(a, x + 5, 732, 29);
  }
  post(a, 386, 660, 45, true);
  cord(a, 384, 629, 402, 596, 4, 5);
  reeds(a, 477, 651);
  reeds(a, 595, 653);
}

function westCistern(a) {
  for (const y of [304, 425]) {
    masonry(a, 36, y - 77, 117, 82);
    bay(a, 45, y - 5, 43, 61, 'bars');
    bay(a, 98, y - 5, 42, 63, y === 304 ? 'glass' : 'ruin');
    for (const x of [42, 94, 146]) pillar(a, x, y + 4, 90, x === 42);
    for (const x of [67, 119]) {
      basin(a, x - 21, y, 42, 33);
      spout(a, x, y - 12);
    }
    ivy(a, 143, y - 58, 46, true);
    flowers(a, 88, y - 12, 12);
  }
  arcades(a, 263, 439, ['ruin', 'bars', 'glass', 'ruin'], 50);
  for (const x of [289, 341, 393, 445]) spout(a, x, 429);
  for (const x of [399, 461]) {
    pillar(a, x, 472, 61, true);
    reeds(a, x, 481, 18);
  }
  // Long thin strips tied through the slats, cut from good cloth.
  cord(a, 99, 478, 150, 475, 6, 6);
  for (const x of [102, 110, 125, 137]) {
    const edge = x < 128 ? 480 : 477;
    a.rect(x, edge, 3, 16 + x % 9, 'c');
    a.rect(x + 2, edge, 1, 16 + x % 9, stone[6]);
  }
  for (const x of [96, 150]) post(a, x, 516, 50, true);
  reeds(a, 146, 553, 27);
  reeds(a, 99, 530, 14);
}

function drain(a) {
  arcades(a, 793, 143, ['ruin', 'ruin', 'bars'], 81);
  bay(a, 847, 141, 50, 61, 'ruin');
  // Through the high vent a fragment of the abbey rose is visible in the mist.
  a.oval(872, 62, 33, 33, ink);
  a.oval(872, 62, 32, 32, stone[4], false);
  for (let i = 0; i < 12; i++) {
    const angle = i * Math.PI / 6;
    const dx = Math.cos(angle), dy = Math.sin(angle);
    const x = 872 + dx * 22, y = 62 + dy * 22;
    a.line(872 + 10 * dx, 62 + 10 * dy, x, y, fire[5]);
    a.oval(x, y, 4, 5, fire[i === 10 ? 2 : 5]);
    a.oval(x - 1, y - 1, 2, 3, fire[i === 10 ? 3 : 7]);
    a.line(872 + dx * 27, 62 + dy * 27, 872 + dx * 30, 62 + dy * 30, stone[5]);
  }
  a.oval(872, 62, 9, 9, stone[2]);
  a.oval(872, 62, 7, 7, fire[6]);
  a.oval(872, 62, 5, 5, fire[7]);
  ivy(a, 819, 64, 45, true);
  ivy(a, 925, 54, 74);
  pillar(a, 837, 177, 42, false);
  pillar(a, 907, 177, 42, false);
  lantern(a, 907, 158);
  reeds(a, 920, 181, 18);
  reeds(a, 800, 186);
}

export function arches(a) {
  gallery(a);
  westCistern(a);
  drain(a);
  washArch(a);
  arcades(a, 715, 268, ['ruin', 'glass'], 68);
}

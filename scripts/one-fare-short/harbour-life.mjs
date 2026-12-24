import {beam, chimney, gable, masonry, sash, slate, threshold} from './harbour-walls.mjs';
import {barrel, flowers, ivy, lantern, lanternPost, net, pot, reeds, trap} from './harbour-props.mjs';
import {cord, dice, fabric, fire, ink, moss, plank, post, print, stone, stripe, wood} from './harbour-paint.mjs';
import {shimmer} from './harbour-river.mjs';

function shutters(a, x, y) {
  a.rect(x - 11, y - 31, 22, 32, ink);
  for (let i = 0; i < 5; i++) {
    a.rect(x - 10 + 4 * i, y - 29, 3, 28, wood[3]);
    a.rect(x - 10 + 4 * i, y - 29, 1, 26, wood[4]);
  }
  for (const v of [y - 7, y - 21]) stripe(a, x - 10, v, 19, [wood[5], wood[3], ink]);
  a.line(x - 9, y - 6, x + 7, y - 20, wood[2]);
  a.line(x - 9, y - 7, x + 7, y - 21, wood[5]);
}

function chandlery(a) {
  // Slate gable at the right edge of the opening. The old door is barred.
  masonry(a, 434, 401, 112, 47);
  for (const x of [434, 469, 529]) beam(a, x, 402, 5, 46);
  sash(a, 451, 426);
  sash(a, 506, 428);
  shutters(a, 485, 447);
  slate(a, 427, 405, 117, 6);
  chimney(a, 502, 399, 3);
  gable(a, 452, 369, 18, 36);
  sash(a, 452, 392, false);
  ivy(a, 435, 405, 37, true);
  ivy(a, 468, 406, 18, true);
  ivy(a, 522, 395, 44);
  pot(a, 444, 449);
  flowers(a, 444, 432, 10);
  barrel(a, 531, 445);
  ivy(a, 435, 389, 22, true);
  flowers(a, 429, 432, 7);
  trap(a, 513, 461);
  trap(a, 533, 460);
  trap(a, 524, 449);
}

function rail(a) {
  // Lamp and fishing net sit above the three hooks carried by the ferry itself.
  lanternPost(a, 231, 385, 1, 29);
  shimmer(a, 231, 418, 38);
  post(a, 309, 420, 53, true);
  net(a, 247, 376, 62, 18);
  post(a, 324, 479, 15, true);
  post(a, 321, 495, 12);
  post(a, 313, 531, 31, true);
  cord(a, 313, 506, 321, 486, 1);
  reeds(a, 308, 540, 10);
  reeds(a, 429, 537);
}

function home(a) {
  masonry(a, 61, 386, 112, 62);
  for (const x of [62, 108, 168]) beam(a, x, 383, 6, 64);
  sash(a, 89, 419);
  sash(a, 162, 421);
  threshold(a, 136, 446);
  slate(a, 45, 396, 130, 9);
  chimney(a, 76, 377, 2);
  gable(a, 135, 344, 24, 55);
  sash(a, 135, 385);
  lantern(a, 115, 417);
  ivy(a, 100, 393, 12);
  ivy(a, 65, 392, 51, true);
  ivy(a, 164, 392, 19, true);
  ivy(a, 73, 380, 28);
  ivy(a, 53, 382, 34, true);
  barrel(a, 67, 446);
  pot(a, 101, 448);
  flowers(a, 101, 430, 11);
  pot(a, 164, 445);
  flowers(a, 167, 432, 9);
  reeds(a, 48, 449, 21);
  post(a, 67, 486, 19, true);
  post(a, 176, 511, 13);
}

function shed(a) {
  a.rect(579, 303, 148, 65, wood[1]);
  for (let i = 0; i < 18; i++) {
    a.rect(580 + 8 * i, 305, 7, 60, wood[2 + i % 2]);
    a.rect(581 + 8 * i, 311, 1, 52, wood[4]);
  }
  for (const x of [580, 616, 691, 718]) beam(a, x, 303, 7, 67);
  sash(a, 603, 342, false);
  sash(a, 704, 340, false);
  threshold(a, 664, 366);
  slate(a, 573, 316, 153, 10, -1);
  gable(a, 664, 262, 31, 54);
  lantern(a, 641, 343);
  ivy(a, 603, 301, 31);
  net(a, 586, 328, 34, 20);
  trap(a, 587, 364);
  barrel(a, 621, 363);
  barrel(a, 712, 370);
  trap(a, 685, 363);
}

export function village(a) {
  home(a);
  shed(a);
  chandlery(a);
  rail(a);
  market(a);
  loftSign(a);
  pier(a);
  landing(a);
  waterfront(a);
  marketEdges(a);
}

function canopy(a, x, y, w, cloth) {
  // A wind-torn fringe breaks the stripes across the bowed canvas.
  const roll = dice(x);
  for (let i = 0; i < w; i++) {
    const mid = Math.floor(i / 8), u = i % 8;
    const k = mid % 2 ? 3 : 5, gap = [0, 0, 1, 2, 2, 1, 0, 0][u];
    const v = y + Math.round(3 * Math.sin(i / w * Math.PI));
    const hem = 12 + gap + (i % 31 ? 0 : -3);
    const shade = k + (u === 1 ? 1 : u === 7 ? -1 : 0);
    a.rect(x + i, v, 1, hem + 4, ink);
    a.rect(x + i, v + 1, 1, hem + 2, cloth[shade - 1]);
    a.rect(x + i, v + 2, 1, 7 + roll(3), cloth[shade]);
    a.rect(x + i, v + 10, 1, 1, cloth[k + 1]);
  }
}

function counter(a, x, y, w) {
  a.rect(x, y, w, 14, ink);
  for (let j = 0; j < 3; j++) stripe(a, x + 1, y + 4 * j, w - 2, [wood[4], wood[3], wood[2]]);
  stripe(a, x - 1, y, w + 2, [wood[6], wood[4], wood[3], ink]);
  for (const i of [x + 4, x + w - 7]) a.rect(i, y + 4, 3, 10, wood[1]);
}

function market(a) {
  // The fishmonger's awning has collapsed. Only the net and sign still hang.
  post(a, 260, 317, 50, true);
  post(a, 314, 308, 49, true);
  stripe(a, 280, 260, 40, [ink, wood[6], wood[3], ink]);
  a.line(305, 264, 314, 276, wood[4]);
  a.rect(263, 272, 25, 30, wood[1]);
  net(a, 262, 278, 26, 13);
  canopy(a, 251, 260, 37, fabric);
  lantern(a, 268, 281);
  counter(a, 257, 303, 54);
  for (const x of [261, 272, 283]) {
    print(a, x, 298, '.....52..5 .46666535. 356766560. .342322.5. ....3.....', stone);
  }
  trap(a, 296, 315);
  for (const x of [437, 490]) post(a, x, 310, 50, true);
  for (let i = 0; i < 53; i++)
    a.rect(438 + i, 274, 1, 26, moss[i % 7 === 0 ? 1 : 2]);
  cord(a, 440, 281, 491, 277, 7, 6);
  canopy(a, 427, 258, 70, moss);
  counter(a, 433, 300, 58);
  pot(a, 450, 298);
  pot(a, 466, 298);
  flowers(a, 466, 280, 8);
  barrel(a, 487, 319);
  barrel(a, 440, 316);
}

function pier(a) {
  // Its tide gauge remains well above the waterline on the wrong side of town.
  post(a, 213, 491, 37, true);
  cord(a, 177, 501, 213, 467, 10);
  for (const [j, w] of [[4, 7], [9, 4], [14, 4], [19, 7]])
    a.rect(209, 457 + j, w, 1, fire[6]);
  reeds(a, 206, 499, 12);
  reeds(a, 222, 513);
  reeds(a, 98, 511, 20);
  reeds(a, 51, 494, 14);
  flowers(a, 73, 475, 8);
  cord(a, 65, 470, 95, 490, 6);
}

function landing(a) {
  // Lantern and two salt-stained oars tied to the outer pier.
  lanternPost(a, 613, 398, 1, 28);
  shimmer(a, 613, 429, 42);
  post(a, 712, 420, 26, true);
  post(a, 670, 435, 19, true);
  post(a, 552, 420, 20, true);
  cord(a, 552, 405, 627, 403, 10, 5);
  cord(a, 670, 424, 712, 401, 6, 5);
  for (const x of [735, 745]) {
    a.line(x, 380, x - 10, 330, wood[5]);
    a.line(x + 1, 380, x - 9, 330, wood[3]);
    for (let j = 0; j < 17; j++) {
      const u = x + Math.floor(j / 5) - 1;
      a.rect(u, 373 + j, 6, 1, wood[2]);
      a.rect(u, 373 + j, 3, 1, wood[j >= 10 ? 3 : 5]);
    }
  }
  reeds(a, 719, 433, 19);
  reeds(a, 554, 429, 16);
  reeds(a, 562, 433, 9);
  reeds(a, 729, 400, 18);
  cord(a, 720, 367, 747, 365, 4, 6);
}

function waterfront(a) {
  post(a, 533, 518, 34, true);
  post(a, 489, 529, 24, true);
  post(a, 450, 511, 12);
  cord(a, 449, 501, 489, 514, 4, 5);
  cord(a, 490, 511, 534, 490, 14, 5);
  reeds(a, 544, 526, 19);
  reeds(a, 555, 527);
  ivy(a, 437, 513, 15, true);
  ivy(a, 465, 515, 7);
  for (const x of [347, 447]) flowers(a, x, 531, 11);
  post(a, 365, 551, 19, true);
  post(a, 436, 550, 20, true);
  cord(a, 366, 539, 435, 540, 11);
}

function loftSign(a) {
  // The lunar ferry used to be hired from here.
  a.oval(664, 301, 14, 14, ink);
  a.oval(664, 301, 13, 13, wood[5], false);
  a.oval(664, 301, 11, 11, plank[1]);
  a.oval(664, 298, 6, 6, fabric[6]);
  a.oval(667, 295, 6, 6, plank[1]);
  for (let j = 0; j < 3; j++) a.rect(655 + j * 2, 305 + j, 19 - j * 4, 1, fabric[6 - j]);
  for (const x of [630, 687]) beam(a, x, 318, 4, 48);
  for (const x of [673, 677, 681]) a.line(x, 326, x + 1, 322, fabric[6]);
}

function marketEdges(a) {
  post(a, 181, 275, 34, true);
  post(a, 236, 280, 31, true);
  post(a, 173, 341, 21);
  cord(a, 181, 251, 236, 257, 12);
  post(a, 510, 316, 31, true);
  post(a, 556, 315, 29);
  cord(a, 510, 290, 555, 301, 5);
  reeds(a, 187, 283, 16);
  reeds(a, 240, 280, 15);
  reeds(a, 549, 315, 28);
  reeds(a, 523, 311, 12);
  flowers(a, 313, 315, 9);
}

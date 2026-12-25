import {Art, atlas, objects} from './pixels.mjs';
import {harbourArt, pack} from './harbour.mjs';
import {rail} from './opening.mjs';
import {word} from './nightboat.mjs';
import {aboard, boarding, emptyHand, oneAboard, stride, twoAboard} from './home-crew.mjs';
import {cord, fabric, fire, ice, ink, post, stripe, wood} from './harbour-paint.mjs';
import {barrel, trap} from './harbour-props.mjs';

function boots() {
  const a = new Art(32, 32);
  a.oval(16, 22, 11, 2, ink);
  for (const [x, y] of [[6, 12], [15, 13]]) {
    a.stamp(x, y, `
      ....iiiii.
      ...iyzzyyi
      ...ijjjjji
      ...izyyjji
      ...iyyyjji
      ..izyyyjji
      .izzyyyjji
      izyjjjjjji
      ijjjjkjjki
      iiiii.iii.
    `);
  }
  return a;
}

function drop(t) {
  const a = new Art(64, 64);
  emptyHand(a, 16, 16);
  stride(a, 36, 16, 0, true);
  const x = 22 + Math.round(10 * Math.min(t, 6) / 6);
  const y = 31 - Math.round(4 * Math.sin(Math.PI * Math.min(t, 6) / 6));
  if (t < 8) a.stamp(x - 2, y - 2, '..k.. .kzyk. kyeyk .kyjk ..k..');
  if (t === 6) {
    a.line(x, y - 6, x, y - 3, fire[7]);
    a.line(x - 5, y, x + 5, y, fire[7]);
  }
  return a;
}

// The fish market is shut. Keep the entrances recognisable under the furled
// awnings, with the boathouse's pots and the salt seller’s barrels underneath.
function piles(east) {
  const a = new Art(32, 48);
  barrel(a, 16, 22);
  if (east) trap(a, 3, 43);
  else barrel(a, 11, 42);
  cord(a, 5, 6, 21, 33, 2, 6);
  return a;
}

function skiff() {
  const a = new Art(32, 96);
  for (let i = 0; i < 86; i++) {
    const half = 1 + Math.round(12 * Math.sin(Math.PI * i / 86) ** .6);
    a.rect(16 - half, 5 + i, 2 * half + 1, 1, ink);
    if (half > 4) a.rect(19 - half, 5 + i, 2 * half - 5, 1, wood[1]);
    for (const sign of [-1, 1]) {
      const x = 16 + sign * (half - 1);
      a.rect(x, 5 + i, 1, 1, wood[sign === -1 ? 6 : 4]);
      a.rect(x - sign, 5 + i, 1, 1, wood[3]);
    }
  }
  for (const y of [28, 47, 66]) stripe(a, 7, y, 18, [wood[5], wood[4], wood[3], ink]);
  a.line(8, 24, 21, 65, wood[5]);
  a.line(9, 24, 22, 65, wood[6]);
  a.stamp(19, 61, '.JJJ.. .JBJ.. .KBBJ. ..KJJ. ..KJB. ..KJB. ...KBJ');
  for (const y of [6, 81]) {
    a.oval(16, y + 3, 5, 2, wood[5], false);
    cord(a, 2, y + 1, 14, y + 4, 2, 6);
  }
  return a;
}

function shutter() {
  const a = new Art(48, 96);
  const cloth = fabric;
  for (let n = 0; n < 3; n++) {
    const y = n * 25 + 22;
    a.oval(22, y + 9, 15, 3, ink);
    if (n === 1) trap(a, 11, y + 8);
    else barrel(a, 22, y + 8);
  }
  for (const y of [23, 87]) {
    post(a, 12, y, 20, true);
    post(a, 31, y, 20, true);
    cord(a, 14, y - 13, 30, y - 13, 4);
  }
  for (let i = 0; i < 69; i++) {
    const x = 14 + Math.round(2 * Math.sin(i / 11));
    const t = [ink, cloth[5], cloth[4], cloth[4], cloth[3], cloth[2], ink];
    for (const [j, c] of t.entries()) a.rect(x + j, 9 + i, 1, 1, c);
    if (i % 16 === 5) stripe(a, x - 1, i + 8, 9, [wood[6], wood[4], wood[5], ink]);
  }
  return a;
}

function credits() {
  const a = new Art(208, 64);
  const type = new Art(208, 64);
  word(type, 'ONE FARE SHORT', 104, 8, 2);
  word(type, 'MADE WITH TOKI', 104, 36, 1);
  for (const sign of [-1, 1]) {
    type.line(104 + 6 * sign, 29, 104 + 40 * sign, 29, fire[5]);
    type.rect(104 + 43 * sign, 29, 1, 1, fire[6]);
  }
  type.stamp(102, 27, '..z.. .zyz. zyeyz .zyz. ..z..');
  word(type, 'E   TITLE', 104, 53, 1);
  type.rect(74, 50, 13, 13, ink);
  for (const x of [74, 86]) type.line(x, 51, x, 61, ice[6]);
  for (const y of [50, 62]) type.line(75, y, 85, y, ice[6]);
  word(type, 'E', 80, 53, 1);
  const mask = type.p.map(row => row.map(c => c === '.' ? '.' : ink));
  for (const [x,y] of [[0,2],[0,-1],[-1,0],[1,0],[0,1]]) a.stamp(x, y, mask);
  a.stamp(0, 0, type.p);
  return a;
}

function homeRail() {
  const harbour = harbourArt();
  const [x,y] = rail;
  const a = new Art(320,192);
  a.stamp(0, 0, harbour.p.slice(y, y + a.h).map(row => row.slice(x, x + a.w)));
  pack('rail', 'The last seat', a, () => true);
}

export function buildHome() {
  homeRail();
  objects('homeward', {
    boots: boots(), salt: piles(false), traps: piles(true), skiff: skiff(), closed: shutter(), title: credits(),
  });
  const held = {}, cast = {}, coin = {};
  for (let i = 0; i < 9; i++) coin['fare' + i] = drop(i);
  for (let i = 0; i < 8; i++) {
    held['one' + i] = oneAboard(i);
    held['two' + i] = twoAboard(i);
    for (const name of ['seat', 'oar']) held[name + i] = aboard(name, i);
  }
  for (const name of ['seat', 'oar']) {
    for (let i = 0; i < 36; i++) cast[name + i] = boarding(name, i);
  }
  atlas('handover', coin, 64, 3);
  atlas('ferrymen', held, 160, 6);
  atlas('homecraft', cast, 160, 9);
}

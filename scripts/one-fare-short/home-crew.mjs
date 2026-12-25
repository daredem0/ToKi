import {Art} from './pixels.mjs';
import {ferry} from './props.mjs';
import {fire, fabric, ice, ink, river, wood} from './harbour-paint.mjs';

const swell = [0, 0, 0, 1, 1, 1, 1, 0];
const restless = [0, 1, 1, 1, 0, -1, -1, -1];

function mara(a, x, y, lean, blink) {
  a.stamp(x - 6 - lean, y, `
    ....iiiii....
    ...icfffci...
    ..iccccccfi..
    .icgfcccccci.
    .iclllggclci.
    .iglggjBjggi.
    .iggiBBjBzki.
    ..illkBkBki..
    .iggctkkki...
    .itthffhtmi..
    itumthhtmumi.
    imumhhmmtmmi.
    iumtmmuutmti.
    ittmuuuuttui.
    .ittttttttti.
    ..iiiiiiiii..
  `);
  if (blink) a.rect(x + 2 - lean, y + 6, 3, 1, 'k');
  // Folded, hemmed and tied. It has travelled all the way from the wash bench.
  a.stamp(x - 8, y + 11, `
    ..iiiiiiiiiiiii.
    .ieeeceeeeeeeeci
    iccccgcccccccgi.
    .ieeeceeeeeeeeci
    ijBccgccccccBji.
    .iiiiiiiiiiiii..
  `);
  a.rect(x - 2, y + 12, 1, 4, fabric[4]);
}

function pip(a, x, y, lean, frame) {
  const d = restless[frame];
  a.stamp(x - 6 - lean, y, `
    .....hhh....
    ...hffffhh..
    ..hfhhhhhfh.
    .hmmmmmmmmh.
    hffffffffffh
    mttttttttttm
    .mhhhhhhuum.
    .hhthhhthhm.
    .mhfhfhfhm..
    ..mhhhhhm...
    ...tmhht....
    ..umffhmu...
    .mhuuftmmu..
    .mhmutmmhm..
    .mfhmtthfm..
    ..muuuttm...
  `);
  for (const sign of [-1, 1]) {
    const x0 = x - 1 + sign * 2;
    const y0 = y + 18 + sign * d;
    a.rect(x0 - 1, y + 15, 3, y0 - y - 14, 't');
    a.rect(x0 - 1, y + 15, 2, y0 - y - 15, 'm');
    a.stamp(x0 - 2, y0, '.hhh mhhm', sign < 0);
  }
  if (frame === 2) a.rect(x - 2 - lean, y + 7, 5, 1, 'm');
}

function hood(a, x, y, sitting) {
  a.stamp(x - 6, y, `
    .....iii.....
    ....izyzi....
    ...izyyzyi...
    ..izyyyyyji..
    ..iyyyyyyji..
    .izzyyyyyjji.
    .iyiiiiiiiyi.
    ..iicinnici..
    ..iiBinnBii..
    ...iikkkii...
    ..ijjyyyjji..
    .izyyyyyyjji.
    .iyyyjyyyjji.
    ijyyyjyjyyjii
    ijjiyjyiyijji
    .iiiyyyjiiii.
    ..iyyyyjjji..
    .ijjyyjjjjji.
    .iiiiiiiiiii.
  `);
  if (!sitting) return;
  for (const s of [-1, 1]) {
    a.stamp(x + 3 * s - 2, y + 16, 'iyyji ijjji .iii.');
    a.stamp(x + 3 * s - 2, y + 19, 'ikkki iJJki .iii.');
  }
}

// Mother’s oilskin and tied hair use the same colours as her standing sprite.
// The hand stays open and empty after she gives away the fare.
export function emptyHand(a, x, y, step = 0) {
  a.stamp(x - 8, y, `
    .......iii.....
    .....iigcci....
    ....igccgcci...
    ..iiiggggggi...
    .igcillllggi...
    .igglvlllBBi...
    ..iiilllBiki...
    ....illlBzBi...
    .....ilvBki....
    ....iigcgii....
    ...iagglggai...
    ..iadggllglli..
    ..iaddllldali..
    .iaaddadddaii..
    .iaadaddbbaai..
    .iabadabbbabi..
    .ibbababbbbai..
    iabbababbabbaai
    ibbbababbabbabi
    ivvbbbbbbbbvvvi
    iivvvvvvvvvvvii
    ..iiiiiiiiiii..
  `);
  a.stamp(x + 1, y + 13, '...iii. iigglgi lgliBzi liiBBi. i..ii..');
  if (step) a.rect(x - 2 + step * 2, y + 21, 4, 2, ink);
}

function oar(a, x, y, pull, water = true) {
  const blade = x - 10 + pull * 2;
  for (let d = -1; d <= 1; d++) a.line(x + 8 + d, y + 6, blade + d, y + 32, ink);
  a.line(x + 8, y + 6, blade, y + 32, 'c');
  a.stamp(blade - 4, y + 27, '....ii. ...ieei ..ieeci .ieeci. .icci.. icci... .ii....');
  a.stamp(x - 2, y + 16, '.ii. izBi iBBi .ii.');
  if (water) a.oval(blade, y + 35, 3 + pull, 1, river[6], false);
}

function light(a, x, y, frame) {
  a.stamp(x - 4, y - 5, `
    ...igi...
    ..iBgBi..
    .iJzzzJi.
    iJyyzyyJi
    .iJeeeyi.
    .iBeeeyi.
    .iByzzyi.
    .ikyyyki.
    iJBBBBBJi
    .iiiiiii.
  `);
  a.rect(x + restless[frame], y - 2, 1, 3, fire[7]);
}

function boat(a, frame, course, done, passengers = 2) {
  const hull = ferry(false);
  // Pull the chains up six links so the passengers' heads clear the glass.
  hull.rect(14, 19, 50, 16, '.');
  for (const x of [22, 39, 56]) {
    hull.rect(x, 19, 1, 4, 'g');
    if (x === 22 || (x === 39 && passengers === 2) || (course === 'seat' && done))
      light(hull, x, 26, frame);
    else if (!done)
      hull.stamp(x - 3, 21, '...g... ..igi.. .iaaai. iaaaadi .isvsi. .ivvvi. .ivvvi. iaaaadi .iiiii.');
    else
      hull.stamp(x - 1, 21, 'g.. g.g .g.');
  }
  const bob = swell[frame], left = 8, top = 40 + bob;
  a.stamp(left, top, hull.p);
  for (const x of [22, 39, 56]) {
    if (x === 39 && passengers === 1) continue;
    if (x === 56 && (!done || course === 'oar')) continue;
    for (let n = 0; n < 7; n++) {
      const t = (frame + n * 3 + x) % 8;
      const len = 2 + swell[t] + restless[(t + 2) % 8];
      a.rect(left + x - 2 + restless[t] * 2, top + 69 + n * 2, len, 1, n < 3 ? fire[3 + t % 3] : river[5]);
    }
  }
  const lean = course === 'oar' && done ? 2 : 0;
  mara(a, left + 22, top + 34, lean, frame === 6);
  if (passengers === 2) pip(a, left + 55, top + 36, lean, frame);
  return top;
}

function pilot(a, x, y, frame, seat) {
  if (seat) emptyHand(a, x, y);
  else hood(a, x, y, false);
  oar(a, x, y, restless[frame]);
}

// The left edge of this window is 16 px into the opening rail, its top 16 px
// down. The moving figures use the same coordinates before and after the cut.
export function aboard(course, frame) {
  const a = new Art(160, 160);
  const seat = course === 'seat';
  const surface = boat(a, frame, course, true);
  if (seat) {
    hood(a, 47, surface + 32, true);
  } else {
    emptyHand(a, 143, 94);
    light(a, 153, 114, frame);
    a.line(151, 110, 150, 108, ice[5]);
  }
  pilot(a, 14, surface + 31, frame, seat);
  return a;
}

export function oneAboard(frame) {
  const a = new Art(160, 160);
  boat(a, frame, '', false, 1);
  return a;
}

export function twoAboard(frame) {
  const a = new Art(160, 160);
  boat(a, frame, '', false);
  return a;
}

// The lowered blade stays behind Kit from the handoff to the gunwale.
// Switch weight between feet and clear the bottom of the coat on lift.
export function stride(a, x, y, step, carry) {
  const high = Number(step === 1 || step === 3);
  const reach = [0, -2, 0, 2][step];
  if (carry) {
    a.line(x + 1, y + 20, x + 18, y + 2 - high, ink);
    a.line(x + 2, y + 20, x + 19, y + 2 - high, ice[7]);
    a.stamp(x + 16, y - high, '...iee. ..ieei. .ieei.. .ici...');
  }
  a.stamp(x - 8, y + 1 - high, `
    ......iii......
    .....izyzi.....
    ....izyyzyi....
    ...izyyyyyji...
    ..izyyyyyyji...
    ..iyyyyyyyjyi..
    ..iiiiiyyyjji..
    ..iiniciyyyji..
    ...iniBjyyji...
    ....ikkjjjji...
    ....iiyyyyi....
    .....iyyzyji...
    ...iiiyyjyyji..
    ..iyyyyyjyyji..
    .iyyyjjjijjji..
    izyjijiiyyjii..
    iyyiiiyyjyji...
    .ii.ijyyjjjji..
    ....iiiijjiii..
  `);
  for (const sign of [-1, 1]) {
    const foot = x - 3 + sign * (3 + reach);
    a.stamp(foot, y + 19 - high - Number(reach * sign < 0), '.iaji ijyyi iiiii');
  }
}

function ease(t) {
  const f = Math.max(0, Math.min(1, t));
  return f * f * (3 - 2 * f);
}

export function boarding(course, frame) {
  const a = new Art(160, 160);
  const seat = course === 'seat';
  const surface = boat(a, frame % 8, course, false);
  const walk = frame % 4;
  const walkOn = ease((frame - 3) / (seat ? 17 : 24));
  const cross = ease((frame - 10) / 22);
  const hem = walk % 2, hand = walk === 1 ? 1 : walk === 3 ? -1 : 0;
  const mx = Math.round(112 + ((seat ? 14 : 143) - 112) * cross);
  const my = Math.round(80 + ((seat ? surface + 31 : 94) - 80) * cross);
  if (seat && cross === 1)
    pilot(a, mx, my, frame % 8, true);
  else if (seat && cross > 0) {
    const mother = new Art(16, 24);
    emptyHand(mother, 8, hem, hand);
    a.stamp(mx - 8, my, mother.p, true);
  } else {
    emptyHand(a, mx, my + (cross > 0 && cross < 1 ? hem : 0), cross < 1 ? hand : 0);
  }
  const kx = Math.round(132 + ((seat ? 47 : 14) - 132) * walkOn);
  const ky = Math.round(80 - Math.sin(Math.PI * walkOn) * 3 + (surface - 48) * walkOn);
  if (walkOn === 1) {
    if (seat) hood(a, kx, surface + 32, true);
    else pilot(a, kx, surface + 31, frame % 8, false);
  } else {
    stride(a, kx, ky, walkOn === 0 ? 0 : walk, !seat || frame < 2);
  }
  if (seat && frame >= 2 && cross < 1) oar(a, mx, my, hand, false);
  return a;
}

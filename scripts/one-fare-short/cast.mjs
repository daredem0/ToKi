import {Art, atlas} from './pixels.mjs';

const faces = {
  down: `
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
    ...iiiiiii...
  `,
  up: `
    .....iii.....
    ....izyyi....
    ...izyyyyi...
    ..izyyyyyji..
    ..iyyyyyyji..
    .izyyyyyyjji.
    .iyyyyyyyjji.
    ..ijyyyyyji..
    ..ijjyyjjji..
    ...ijjjjji...
    ...iiiiiii...
  `,
  right: `
    ....iii......
    ...izyzi.....
    ..izyyyyi....
    .izyyyyyyi...
    .izyyyyyyji..
    .iyyyyyyyjyi.
    .iyyyyjjiiiii
    .ijyyyjicinii
    ..ijyjjiBini.
    ...ijjjikki..
    ...iiiiiii...
  `,
};
const slicker = `
    ...ijyyyjji..
    ..izyyyyyyji.
    .izyyyyyyyji.
    .iyyyjyyyjji.
    ijyjyyyyyjiyi
    ijjiyyjyyijji
    .iiyyyyyyji..
    .iyyyjyyjjji.
    ijjyyjjjjiji.
    iiiiijjiiiiii
    .....ii......
  `;
export function kit(direction, action, frame) {
  const a = new Art(32, 32), side = ['right', 'left'].includes(direction);
  const bob = action === 'walk' ? frame % 2 : action === 'idle' ? frame : 0;
  const wind = action === 'attack' ? [-1, 1, 0][frame] : 0;
  const x = 10 + (side ? wind : 0), y = 1 + bob + (direction === 'down' ? wind : -wind);
  a.oval(16, 21, 8, 2, 'n');
  for (const s of [-1, 1]) {
    const step = action === 'walk' ? [1, 0, -1, 0][frame] * s : 0;
    a.stamp(
        14 + 3 * s + (side ? step * 2 : 0), 19 + (side ? 0 : step), 'iiii. iaai. ijyyi iiiii',
        s < 0);
  }
  a.stamp(x, 10 + bob, slicker);
  a.stamp(x, y, faces[side ? 'right' : direction]);
  if (direction !== 'up') {
    a.rect(x + 6 + Number(side) * 2, y + 11, 1, 5, 'j');
    a.rect(x + 6 + Number(side) * 2, y + 12, 1, 1, 'z');
  }
  const release = action === 'attack' && frame === 1;
  const [hx, hy, tx, ty] = release ? side ? [12, 12, 29, 12] :
          direction === 'up'              ? [19, 16, 19, 2] :
                                            [13, 10, 16, 26] :
      wind < 0                     ? [20, 17, 7, 3] :
      side                         ? [11, 20 + bob, 28, 4 + bob] :
                                     [9, 20 + bob, 25, 4 + bob];
  for (let k = -1; k <= 1; k++)
    for (let j = -1; j <= 1; j++) a.line(hx + k, hy + j, tx + k, ty + j, 'i');
  a.line(hx, hy, tx, ty, 'c');
  if (release) {
    a.oval(tx, ty, 2, 2, 'e');
    for (let j = -8; j <= 8; j++) {
      const h = Math.round(Math.sqrt(100 - j * j));
      if (side)
        a.rect(20 + h, 12 + j, 1, 1, 'f');
      else
        a.rect(16 + j, direction === 'up' ? 11 - h : 17 + h, 1, 1, 'f');
    }
  } else {
    a.stamp(tx - 3, ty - 3, '....ii. ...ieei ..ieeci .ieeci. ieeci.. icci... .ii....', wind < 0);
  }
  a.stamp(release && side ? 20 : side ? 17 : 14, 12 + bob, '.ii. iyyi ijji .ii.');
  // ToKi flips left-facing frames at draw time.
  return a;
}
function drowned(pose) {
  const a = new Art(32, 32);
  a.oval(16, 20, 11, 3, 'r');
  a.rect(6, 22, 6, 1, 'u');
  a.rect(22, 21, 6, 1, 'm');
  if (pose < 2) {
    a.stamp(5, 10, `
    ........aaaaaa........
    ......aavvvvvna.......
    .....avvvvvvvvna......
    ....avvvnnnnnnnnn.....
    ...avvnnniiiiinnnn....
    ..avvnnniiiiiiiinnna..
    ..vvnniiiiiiiiiiinvn..
    .avnniiiiiiiiiiiinnnn.
    nnniiinnniiiinnniiinnn
    ..iirriiiirriiirrii...
  `);
    if (pose === 1) a.stamp(12, 14, '..xxxxx.. xxxxxeexx ..xxxxx..');
  } else {
    const x = 9 + (pose === 3 ? 1 : 0), y = pose % 2 + 1;
    a.stamp(x, y, `
    .....aaaa.....
    ...aavvvva....
    ..avvvvvvva...
    .avvvvnnnvna..
    .avvnnnnnnnna.
    avvniiiiiiiin.
    avnniiiiiiiin.
    avniiiiiiiiin.
    .nniiiiiiiinn.
    .avvniiiiinnn.
    ..avnniinnnna.
    .anavnnnnvnnn.
    avnnavnnvnnnna
    avninnvvnnninv
    vnninnvrnnninr
    rniiniivnniinr
    riinvinnnniin.
    .ianiiiinnnia.
    .nniiirrininn.
    nniniir.iin.rr
    .rir.ir..ir.r.
  `);
    a.stamp(x + 3, y + 5, '.xxxxxxx. xxxeeexxx .xxxxxxx.');
    for (let i = 0; i < 5; i++) {
      const h = (i + pose) % 4;
      a.rect(x + i * 3, 19, 1, 2 + h, 'n');
      a.rect(x + 3 * i, 22 + h, 1, 1, 'u');
    }
  }
  return a;
}
function mother(t) {
  const a = new Art(32, 32);
  a.oval(16, 21, 10, 2, 'n');
  a.stamp(8, 0, `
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
  a.stamp(17, 12, '....iii. iiiizzzi lgliByyi liiBBBi. i..iii..');
  a.rect(21 + t, 14, 2, 1, 'B');
  if (t === 1) a.stamp(20, 10, '.z. zez .z.');
  return a;
}
export function buildCast() {
  const tiles = {};
  for (const dir of ['up', 'right', 'down', 'left'])
    for (const [verb, count] of [['idle', 2], ['walk', 4], ['attack', 3]]) {
      for (let i = 0; i < count; i++) tiles[verb + '_' + dir + i] = kit(dir, verb, i);
    }
  for (let i = 0; i < 6; i++) tiles['hood' + i] = drowned(i);
  for (let i = 0; i < 2; i++) tiles['mother' + i] = mother(i);
  atlas('actors', tiles, 32, 9);
}

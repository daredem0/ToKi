import {Art, atlas} from './pixels.mjs';

function rusher(pose, frame) {
  const a = new Art(32, 32);
  const rush = pose === 'rush', rest = pose === 'fallen', low = pose === 'coil';
  const sway = [0, 1, 0, -1][frame];
  const y = rest ? 12 : low ? 8 : rush ? 6 : 3 + Math.abs(sway);
  a.oval(16, 23, 13, 3, 'n');
  for (const sign of [-1, 1]) {
    const x = 16 + sign * 9;
    const dy = rush ? 4 * sign * sway : 0;
    a.oval(x, 17 + dy, 5, 6, 'i');
    a.oval(x, 17 + dy, 4, 5, 'k');
    a.oval(x, 16 + dy, 3, 3, 'B', false);
    for (let j = 0; j < 3; j++) {
      const fx = x + j * 2 - 2;
      a.rect(fx, 20 + dy, 2, 5 - j % 2, 'i');
      a.rect(fx, 20 + dy, 1, 4 - j % 2, 'q');
    }
    const tip = rush ? 0 : rest ? 21 : y + 2;
    a.line(x, 14, x + sign * 5, tip, 'i');
    a.line(x, 13, x + sign * 5, tip - 1, 'J');
    if (rush) a.line(x - 2, 8, x - 2, 2 + frame, 'x');
  }
  a.stamp(
      6, y,
      `
    .........ii.........
    ........iBBi........
    ......iiBqqBii......
    ....iiqppqqppqii....
    ...iqppooiiooppqi...
    ..iqpoiivvsviiopqi..
    .iqpoiisvaavviiopqi.
    .iqpoiissiivviiopqi.
    iqpoiiiiiiiiiiiiopqi
    iooiiixxxxxxxxiiiopi
    ipiiixeeeyyyyzxiiiop
    .ioiiixxxxxxxxiiiio.
    ..iiiioiiiiioiiiii..
    ...ikipopqpoopiki...
    ....ikpqqqqqqpki....
    .....iikppppkii.....
    .......iiiiii.......
  `.replace(
          /[xyz]/g,
          rest    ? 'k' :
              low ? 'e' :
                    'x')
          .replaceAll('e', rest ? 'i' : 'e'));
  if (rest) {
    a.stamp(10 + sway, 6, '.h......m. hfh....hfh .h......m.');
    a.rect(10, 22, 13, 1, 'x');
  }
  if (low) a.stamp(14, 0, '.xxx. .xex. .xex. .xxx. ..... ..e..');
  return a;
}

export function boat(a, x, y) {
  a.stamp(x, y, `
    ............i........
    ...........zy........
    ..........zzJ........
    .........zezyi.......
    ........zeezyi.......
    .......zeeeyyi.......
    ......zeeezyzi.......
    .....zeeeezyzi.......
    ....zzzzzzzzzi.....B.
    ...........KJi....yyi
    iBBBBBBBBBBJBBBBBByyi
    .iJJJyyyyyyyJJJJJyyi.
    ..iKyKyyKyyyKKyyJyi..
    ....ikkkkkkkkkkki....
  `);
}
function passenger(frame) {
  const a = new Art(32, 32);
  const y = [2, 2, 1, 1][frame];
  a.oval(15, 25, 11, 2, 'n');
  a.stamp(6, y, `
    .......hhhhh......
    .....hhfffffhh....
    ....hffhhhhhffh...
    ....hhmmmmmmmmmh..
    ...hffffffffffffh.
    ...mtttttttttttm..
    ...mtuuhhhhhhum...
    ....mhhthhthhhhh..
    ....mhhtfhthhhm...
    .....mhhhfhhhm....
    ......ttmhhtt.....
    ....mumffhhmuu....
    ...mhmutfftummu...
    ...mhmmuuutmmhm...
    ...mhhhmmtthhhm...
    ....mffhhthffm....
    .....muuuuttm.....
    ...mffhmmmmhffm...
    ...huumttttmuuh...
    ...mhfhtttthmhm...
    ....ut......um....
    ..mmhh......hhmm..
  `);
  a.rect(5 + frame, 22, 4, 1, 't');
  a.rect(15 - frame, 26, 7, 1, 'm');

  return a;
}
function skiff(i) {
  const a = new Art(32, 32);
  const y = i < 2 ? 5 : 4;
  for (let j = 0; j < 5; j++) {
    a.rect(8 + (j + i) % 4, 20 + j * 2, 12 - j * 2, 1, j ? 'u' : 'p');
  }
  a.rect(i, 20, 6, 1, 'h');
  a.rect(22 - i, 19, 7, 1, 'm');
  boat(a, 5, y);
  return a;
}
// Falling shards of old mortar. Each column disintegrates at a
// different height before it vanishes into the wet stone.
function dust(i) {
  const a = new Art(32, 32);
  for (let j = 0; j < 14; j++) {
    const x = 1 + (j * 17 + Math.floor(i * .6)) % 28;
    const y = i * (3 + j % 3) - (j * 7) % 13;
    if (y < 0 || y > 26) continue;
    a.rect(x, y, i > 5 ? 1 : 2, j % 2 + 1, 'gcelle'[j % 6]);
  }
  return a;
}

function drip(i) {
  const a = new Art(32, 32);
  if (i < 4) a.rect(16, 1 + i * i * 2, 1, 3, 'g');
  if (i === 4) a.stamp(12, 17, 'g.......g .l..c..l. ....g.... ...g.g...');
  if (i > 3 && i < 11)
    a.oval(16, 22, 2 * (i - 2) - 1, 1 + Math.floor((i - 3) / 3), i < 8 ? 'l' : 'T', false);
  return a;
}

function moth(i) {
  const a = new Art(32, 32);
  const x = Math.round(14 + Math.cos(i * Math.PI / 6) * 10);
  const y = Math.round(14 + Math.sin(i * Math.PI / 3) * 8);
  a.stamp(x, y, i % 2 ? 'z.z .e.' : 'z...z .zez.');
  return a;
}

function ember(i) {
  const a = new Art(32, 32);
  for (let k = 0; k < 4; k++) {
    const t = (i + 3 * k) % 12;
    const dx = Math.round(3 * Math.sin((7 * k + i) * .3));
    if (t < 10) a.rect(9 + 4 * k + dx, 25 - 2 * t, 1, 1, 'zyJyyJJJKJ'[t]);
  }
  return a;
}

export function buildChoir() {
  const frames = {};
  for (let i = 0; i < 4; i++) {
    for (const state of ['wait', 'coil', 'rush', 'fallen']) frames[state + i] = rusher(state, i);
    frames['boy' + i] = passenger(i);
    frames['boat' + i] = skiff(i);
  }
  for (let i = 0; i < 8; i++) frames['dust' + i] = dust(i);
  for (let i = 0; i < 12; i++) {
    frames['drip' + i] = drip(i);
    frames['ember' + i] = ember(i);
    frames['moth' + i] = moth(i);
  }
  atlas('choir', frames, 32, 4);
}

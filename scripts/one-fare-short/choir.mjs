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

function boat(a, x, y) {
  a.stamp(x, y, `
    ..........k....
    .........zk....
    ........zzk....
    .......zezk....
    ......zeeek....
    .........Bk...B
    iBBBBBBBBBBByyi
    .iJJJyyyJJJJBi.
    ..ikkkkkkkki...
  `);
}
function passenger(frame) {
  const a = new Art(32, 32);
  const y = [2, 2, 1, 1][frame];
  a.oval(15, 25, 11, 2, 'w');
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
    ....mhhmmmmhhu....
    ....umhmttmmhm....
    ....umu....mht....
    ...mmht.....hhm...
    ...hhtu.....muhu..
  `);
  a.rect(5 + frame, 22, 4, 1, 't');
  a.rect(15 - frame, 26, 7, 1, 'm');
  boat(a, 15, 10 + y);
  return a;
}
function skiff(i) {
  const a = new Art(32, 32);
  const y = i < 2 ? 10 : 9;
  for (let j = 0; j < 5; j++) {
    a.rect(8 + (j + i) % 4, 20 + j * 2, 12 - j * 2, 1, j ? 'u' : 'p');
  }
  a.rect(i, 20, 6, 1, 'h');
  a.rect(22 - i, 19, 7, 1, 'm');
  boat(a, 8, y);
  return a;
}
export function buildChoir() {
  const frames = {};
  for (let i = 0; i < 4; i++) {
    for (const state of ['wait', 'coil', 'rush', 'fallen']) frames[state + i] = rusher(state, i);
    frames['boy' + i] = passenger(i);
    frames['boat' + i] = skiff(i);
  }
  atlas('choir', frames, 32, 4);
}

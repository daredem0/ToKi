import {Art, atlas, objects} from './pixels.mjs';

function laundress(frame) {
  const a = new Art(32, 32);
  a.oval(16, 26, 10, 2, 'n');
  a.stamp(6, 2, `
       .......iiiiii......
       ......icffffci.....
       .....iccccccfci....
       ....icffcccccci....
       ...icffcilcccci....
       ...iccclllllgci....
       ....iBmgggggici....
       ....ijBijbiBigci...
       .....ijBBjjigggi...
       ......ikkkiicii....
       ....iitchhiccti....
       ...ittucfchhttti...
       ...iummiimmhuuui...
       ..iumumiimmhuuuii..
       ..itmumimmhhuutui..
       ..ituumimhhuuutti..
       ..ittuumhhuuuutwi..
       ...iutuumhuuutti...
       ...ittuutmuuutwii..
       ..itutuuttuuuttwi..
       ..ituututuututtti..
       .itttutuuutuuutwti.
       .itwttwttwttwtttti.
       .iiiiiiiiiiiiiiiii.
  `);
  a.stamp(8, 9, frame === 3 ? 'kk.....' : 'ei.....');
  const y = 13 + (frame === 2 ? 1 : 0);
  a.stamp(3, y, `
       ...iiiiiiiiiiii....
       ..ieeeeeeeeeeeci...
       ..icccccccccccci...
       .iiiiiiiiiiiiiiii..
       icfffffffffffffhhi.
       igcccccccccgggggi..
       .iiiiiiiiiiiiiiiii.
       .ieeeeeeeeeeeeeeeci
       .iccccccccgggggggci
       ..iijBziiiiiijBzii.
       ....ikki.....ikk...
  `);
  return a;
}
function wailer(frame) {
  const a = new Art(32, 32), bob = [1, 0, 0, 1][frame];
  a.oval(16, 24, 12, 2, 'r');
  a.oval(16, 24, 10, 1, 't', false);
  a.stamp(7, 2 + bob, `
    .......iiii.......
    .....iigccgii.....
    ....igcffffcgi....
    ...igcffhhffcgi...
    ...icfhiiiihfci...
    ..igfhinnnnihfgi..
    ..ichinvvvvnihci..
    .igchiniiiinihcgi.
    .ichiixxxxxxiiici.
    .igliixxffxxiilgi.
    .igliiiiiiiiiilgi.
    .igliiiibbiililci.
    .iclgiibbbbiigcli.
    .ilgccibssbiccgli.
    iglgchhiiiihhcglli
    iglhhfgbbbbgfhhlgi
    igchfgbbssbbgfhcgi
    ichfgbbsbbsbbgfhci
    icfgbbsbssbsbbgfci
    ifgbbsbssssbsbbgfi
    igbbssbssssbssbbgi
    .bbsss......sssbb.
  `);
  for (const s of [-1, 1]) {
    const x = 16 + s * 10;
    a.line(x, 15 + bob, x + s * (2 + bob), 21, 'g');
    a.rect(x + s * (2 + bob), 22 + frame, 1, 2, 'h');
  }
  return a;
}
function lifted(frame) {
  const a = new Art(32, 32);
  for (const s of [-1, 1])
    for (let i = 0; i < 5; i++) {
      const x = 16 + s * (9 + i);
      a.line(x, 14 + i, x + s * 2, 4 + i + frame % 2, i % 2 ? 'f' : 'h');
    }
  a.oval(16, 5, 11, 3, frame % 2 ? 'e' : 'x', false);
  a.stamp(13, 0, '...x... ..xex.. .xxexx. ...x...');
  return a;
}
function panel(a, x, y, width, length, phase, patched) {
  // The lifted hem bows more deeply than the line fixed between both pegs.
  for (let j = 0; j < length; j++) {
    const t = j / length;
    for (let i = 0; i < width; i++) {
      const centre = Math.abs(i / (width - 1) - .5) * 2;
      const wind = Math.sin(phase + j * .09 + i * .12);
      const shift = Math.round(t * (-2 + Math.sin(phase + .16 * j) * 3));
      const fall = (1 - centre * centre) * (1 + t * 1.8);
      const row = y + j + Math.round(fall + t * wind);
      const crease = Math.abs(i - width * .5) + j * .57;
      const shade = Math.cos(crease * .57) + Math.sin(i * 1.3) * .45;
      let c = shade > .8 ? 'e' : shade < -.6 ? 'g' : 'c';
      if (j === length - 3) c = patched ? 'B' : 'l';
      if (i === 0 || i === width - 1) c = 'g';
      if (j === length - 1) c = 'e';
      a.rect(x + i + shift, row, 1, 2, c);
    }
  }
  for (const i of [1, width - 2]) {
    a.rect(x + i, y - 2, 2, 5, 'K');
    a.rect(x + i, y - 2, 2, 3, 'B');
  }
  if (patched) {
    const u = x + width - 3 + Math.round(Math.sin(phase + .16 * length) * 3);
    a.stamp(u - 4, y + length, 'ccgc gccg .ee. .gc. cc.g c..c');
  }
}

function cloth(frame, patch) {
  const a = new Art(64, 64);
  for (const x of [3, 58]) {
    a.rect(x - 2, 46, 8, 2, 's');
    a.rect(x - 1, 12, 5, 35, 'i');
    a.rect(x, 13, 3, 33, 'k');
    a.rect(x, 14, 1, 32, 'B');
    for (const y of [16, 18, 40]) a.rect(x - 1, y, 5, 1, 'q');
  }
  for (let x = 0; x < 64; x++) {
    const y = 16 + Math.round(2 * Math.sin(x / 20));
    a.rect(x, y, 1, 2, 'k');
    a.rect(x, y, 1, 1, 'q');
  }
  const phase = frame * Math.PI / 3;
  if (patch) {
    panel(a, 12, 17, 38, 22, phase, true);
  } else {
    panel(a, 10, 17, 16, 16, phase + 1, false);
    panel(a, 31, 18, 20, 21, phase, false);
  }
  return a;
}
function basket(filled) {
  const a = new Art(32, 32);
  a.oval(16, 21, 13, 3, 'v');
  a.oval(16, 16, 11, 6, 'k');
  a.oval(16, 14, 11, 4, 'B');
  a.oval(16, 14, 10, 3, 'i');
  for (let i = 0; i < 3; i++)
    for (let j = 0; j < 5; j++) a.rect(7 + j * 4 + (i % 2), 17 + i * 2, 3, 1, 'B');
  if (filled)
    a.stamp(8, 8, `
    ....iiiiii.......
    ..iiyzzzyyii.....
    .iyzyyyyyyyyii...
    .izyyyyjjyyyyyi..
    iyyyyjjjijyyyyyi.
    ijjjjjjjijzyyyji.
    ....iiiiijykyyji.
    .........iycycji.
    .........iykyyji.
    .........izzzzyi.
    .........ijjjjji.
    ..........iiiii..
 `);
  return a;
}
export function buildLinen() {
  const people = {};
  for (let i = 0; i < 4; i++) {
    people['linen' + i] = laundress(i);
    people['veil' + i] = wailer(i);
    people['arms' + i] = lifted(i);
  }
  atlas('washfolk', people, 32, 4);
  const lines = {};
  for (let i = 0; i < 6; i++)
    for (const type of ['hem', 'sheet']) lines[type + i] = cloth(i, type === 'hem');
  atlas('clothesline', lines, 64, 6);
  objects('launder', {basket: basket(true), empty: basket(false)});
}

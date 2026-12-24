import {Art, atlas, json, objects} from './pixels.mjs';
function slab(foam) {
  const a = new Art(48, 16);
  for (let i = 0; i < 3; i++) {
    const x = i * 16;
    a.rect(x, 0, 16, 16, 'r');
    a.rect(x + 1, 0, 15, 14, foam ? 'h' : 'm');
    a.rect(x + 2, 1, 13, 11, foam ? 'f' : 'h');
    a.rect(x + 2, 0, 12, 1, 'f');
    a.rect(x + 1, 2, 1, 8, 'f');
    a.rect(x + 1, 13, 14, 1, 'u');
    a.rect(x + 3 + i * 2, 13, 1, 3, 'm');
    a.rect(x + 9, 13, 1, 2, 'h');
    a.rect(x + 11, 11, 4, 2, 'm');
    if (i === 1)
      a.stamp(x + 5, 4, '..m.. .m.m. m.f.m .m.m. ..m..');
    else
      a.stamp(x + 4, 3, 'mm... .m... .mm.. ..mmm ...m.', i === 0);
  }
  if (foam)
    for (let i = 0; i < 48; i += 2) {
      a.rect(i, 9 + (i * 7 % 5), 2, 3, 'f');
      a.rect(i, 2 + i % 7, 1, 2, 'e');
    }
  return a;
}
export function bell(tilt) {
  const a = new Art(32, 48);
  for (let x of [3, 25]) {
    a.rect(x, 11, 5, 34, 'i');
    a.rect(x + 1, 11, 3, 33, 'k');
    a.rect(x + 1, 12, 1, 31, 'B');
    a.rect(x - 1, 40, 7, 5, 'v');
    a.rect(x - 1, 40, 6, 2, 'd');
    for (const y of [15, 17, 34]) a.rect(x, y, 5, 1, 'g');
  }
  a.rect(0, 13, 32, 5, 'i');
  a.rect(1, 14, 30, 2, 'S');
  a.rect(2, 14, 27, 1, 'B');
  a.stamp(12, 9, '...iii... ..ipqpi.. .ipiiipi. .ipiiipi. .ippqppi.');
  const head = `
    .......iiiii.......
    ......ipqqqpi......
    ....iipggppopii....
    ...ipqzzByypooii...
    ...iqyBpppppoooi...
    ...ipBppqqpppooi...
    ...ipippiiippiii...
    ...ipipippiippoi...
    ..iqqBppppppppooi..
    ..iqBppppoooppooi..
    .ipqBpppooooppppoi.
    .iqqyBpppppppqqpoi.
    iqzzzyyyBqqqqppppoi
    ipBppppooooooooppoi
    iiiiiiiiiiiiiiiiiii
  `;
  head.trim().split(/\s+/).forEach(
      (row, i) => a.stamp(7 + (tilt ? Math.round((i - 2) / 3) : 0), 18 + i, row));
  a.stamp(14 + (tilt ? 6 : 0), 33, 'iiiii iByBi .iji. ..i..');
  for (let i = 0; i < 19; i++) a.rect(23 + i % 2, 16 + i, 1, 1, i < 11 ? 'j' : 'q');
  a.stamp(22, 28, 'zzzz jjjj zzzz .... .jj. .jj. j..j j..j .jj.');
  return a;
}
export function ferry(tied = true) {
  const a = new Art(80, 80);
  for (let i = 0; i < 12; i++) {
    const x = i * 13 % 65;
    a.rect(x, 70 + i % 6, 8 + i % 6, 1, i % 4 ? 'w' : 'u');
  }
  for (let i = 0; i <= 19; i++) {
    const inset = Math.floor(i * i / 16);
    a.rect(5 + inset, 49 + i, 69 - 2 * inset, 1, 'i');
    if (i === 8 || i === 13) a.rect(8 + inset, 49 + i, 61 - inset * 2, 1, 'v');
  }
  for (const [rx, ry, c] of [[34, 10, 'i'], [32, 9, 'S'], [31, 8, 'n'], [28, 6, 'i']])
    a.oval(39, 49, rx, ry, c);
  for (const x of [22, 37, 52]) {
    a.rect(x, 43, 5, 12, 'k');
    a.rect(x, 44, 4, 1, 'B');
    a.rect(x, 53, 4, 2, 'S');
  }
  for (let x of [9, 65]) {
    a.rect(x, 13, 4, 38, 'i');
    a.rect(x + 1, 13, 1, 37, 'S');
    a.rect(x + 2, 15, 1, 34, 'k');
    for (let y of [18, 20, 43, 45]) a.rect(x, y, 4, 1, 'p');
  }
  a.rect(4, 15, 69, 4, 'i');
  a.rect(5, 15, 67, 1, 'B');
  a.rect(6, 16, 66, 1, 'S');
  for (let x of [22, 39, 56]) {
    for (let y = 18; y < 26; y += 3) a.stamp(x - 1, y, 'g. a.a .a');
    a.stamp(x - 4, 25, `
    ...igi...
    ..igigi..
    .igaaaai.
    iaaaadaai
    .ivvvvvi.
    .ivisivi.
    .ivisivi.
    .ivvvvvi.
    iaaaaaaai
    .iiiiiii.
  `);
  }
  a.stamp(0, 34, `
    iii.......
    igai......
    .idai.....
    .iaai.....
    ..iaai....
    ..ibaai...
    ...iaaai..
    ...ibbaai.
    ....ibbbaai
    .....ibbbbaai
    ......ibbbaai
    .......ibbai.
  `);
  a.line(6, 47, 19, 55, 'p');
  a.line(19, 55, 49, 56, 'p');
  a.line(50, 56, 70, 50, 'p');
  if (tied) a.line(64, 51, 79, 56, 'q');
  if (tied) a.line(64, 52, 79, 57, 'o');
  a.rect(22, 58, 24, 1, 's');
  a.rect(50, 57, 9, 1, 's');
  a.rect(16, 66, 45, 2, 'r');
  a.rect(19, 67, 12, 1, 'u');
  return a;
}
function chain() {
  const a = new Art(16, 32);
  for (let j = 0; j < 5; j++) a.stamp(6, j * 6, 'igia i.ai iai. .ai. .gi. igai');
  return a;
}
function rail() {
  const a = new Art(16, 48);
  a.rect(0, 5, 16, 43, 'n');
  a.rect(3, 5, 12, 43, 'b');
  for (const y of [5, 23, 41]) {
    a.rect(1, y, 15, 8, 'i');
    a.rect(2, y + 1, 13, 5, 'a');
    a.rect(3, y + 1, 9, 1, 'g');
    a.rect(4, y + 3, 6, 1, 'd');
  }
  a.rect(1, 16, 14, 2, 'q');
  a.rect(2, 19, 13, 1, 'p');
  for (let i = 0; i < 3; i++) a.stamp(3 + i * 4, 24, '.yy. yzzz Byyj .jj.');
  return a;
}
function ripple(i) {
  const a = new Art(128, 48);
  a.oval(64, 24, 8 + i * 9, 3 + i * 3, i === 6 ? 'u' : 'h', false);
  a.oval(64, 24, 3 + i * 9, 1 + i * 3, i > 4 ? 'u' : 'f', false);
  for (let k = 0; k < 8; k++) a.rect(16 + 13 * k, 8 + 7 * k % 31, 8, 2, '.');
  return a;
}
function icon(mask) {
  const a = new Art(16, 16);
  a.stamp(1, 1, mask);
  return a;
}
export function buildProps() {
  buildSkills();
  buildMemories();
  const heart = `
    ..iii...iii..
    .ixxxi.ixxxi.
    ixzzxxixxxxxi
    ixzxxxxxxxxxi
    ixxxxxxxxxxji
    .ixxxxxxxxji.
    ..ixxxxxxji..
    ...ixxxxji...
    ....ixxji....
    .....iji.....
    ......i......
  `;
  const lamp = `
    .....iii.....
    ....igigi....
    ...igaaagi...
    ..igaaaaagi..
    .igggggggggi.
    ..iaiiiiiai..
    ..iaivvviai..
    ..iaivsviai..
    ..iaivvviai..
    ..iaiiiiiai..
    .igaaaaaaagi.
    ..iiiiiiiii..
  `;
  const crescent = icon(`
    ......ee....
    ....ee......
    ...ee.......
    ..eee.......
    ..ee........
    .eee........
    .eee........
    .eee........
    ..ee........
    ..eee.......
    ...ee.......
    ....ee......
    ......ee....
  `);
  const prompt = icon(`
    .iiiiiiiiiii.
    iaaaaaaaaaaai
    iaiifffffiiai
    iaiifiiiiiiai
    iaiifiiiiiiai
    iaiiffffiiiai
    iaiifiiiiiiai
    iaiifiiiiiiai
    iaiifffffiiai
    iaaaaaaaaaaai
    .iiiiiiiiiii.
    .....iai.....
    ......i......
  `);
  atlas('relics', {
    heart: icon(heart),
    empty: icon(heart.replace(/[xzj]/g, 'a')),
    lamp: icon(lamp),
    glow: icon(lamp.replaceAll('v', 'y')),
    talk: prompt
  });
  const props = {
    sconce: icon(
        '.....i..... ....iBi.... ...ijyji... ..ijzzzyi.. .iBBBBBBBi. .iKyyyzyKi. .ijzzezyji. .ijzeezyji. .ijzeeezji. .iKyyyyyKi. ..iBjBjBi.. ...iiKii... .....i.....'),
    first_fare: card(1, lamp),
    adrift: card(0),
    ferry: ferry(),
    rail: rail(),
    bell: bell(false),
    strike: bell(true),
    chain: chain(),
    road: slab(false),
    foam: slab(true),
    crescent,
    talk: prompt
  };
  for (let i = 0; i < 7; i++) props['ripple' + i] = ripple(i);
  props.second_fare = card(2, lamp);
  objects('quay', props);
}

// Hand-lettered end cards for the preview and quick retry.
const letters = {
  '1': '0206020207',
  '2': '0601020407',
  A: '0205070505',
  B: '0605070506',
  C: '0304040403',
  D: '0605050506',
  E: '0704060407',
  F: '0704060404',
  G: '0304050503',
  H: '0505070505',
  I: '0702020207',
  K: '0505060505',
  L: '0404040407',
  N: '0507070705',
  O: '0205050502',
  P: '0605060404',
  R: '0605060505',
  S: '0304020106',
  T: '0702020202',
  U: '0505050507',
  V: '0505050502',
  W: '0505050705',
  Y: '0505020202',
  ' ': '0000000000',
};
function label(a, text, y, scale, t) {
  const x = (a.w - (text.length * 4 - 1) * scale) / 2;
  for (const [i, c] of [...text].entries())
    for (let j = 0; j < 5; j++) {
      const bits = Number(letters[c].slice(2 * j, 2 * j + 2));
      for (let k = 0; k < 3; k++)
        if (bits & (4 >> k)) a.rect(x + (4 * i + k) * scale, y + j * scale, scale, scale, t);
    }
}
function card(fares, lamp) {
  const a = new Art(176, 80);
  a.rect(0, 0, 176, 80, 'i');
  a.rect(2, 2, 172, 76, 'a');
  a.rect(3, 3, 170, 74, 'n');
  for (let s of [-1, 1]) {
    const x = 88 + s * 79;
    a.stamp(x - 2, 7, '..g.. .g.g. g...g .g.g. ..g..');
    a.stamp(x - 2, 69, '..g.. .g.g. g...g .g.g. ..g..');
  }
  a.rect(46, 45, 84, 1, 'a');
  a.rect(79, 44, 18, 3, 'n');
  a.stamp(82, 42, `
    ......h......
    .....hfh.....
    ...hhfffhh...
    mhhhhfffhhhhm
    ...hhfffhh...
    .....hfh.....
    ......h......
  `);
  if (fares) {
    a.rect(60, 39, 56, 14, 'n');
    for (let i = 0; i < 3; i++)
      a.stamp(
          64 + i * 18, 39,
          i < fares ? lamp.replaceAll('v', 'y').replaceAll('a', 'B').replaceAll('g', 'z') : lamp);
  }
  label(a, 'ONE FARE SHORT', 11, 1, 'g');
  label(a, ['OVERBOARD', 'ONE FARE ABOARD', 'TWO FARES ABOARD'][fares], 24, 2, fares ? 'f' : 'z');
  label(a, fares ? 'E   PLAY AGAIN' : 'E   RETRY', 58, 1, 'c');
  return a;
}

// Keycaps stay high contrast even while the pulse itself is empty.
function slot(key, rim, background) {
  const a = new Art(26, 26);
  a.rect(1, 1, 24, 24, 'i');
  a.rect(0, 3, 26, 20, 'i');
  a.rect(3, 0, 20, 26, 'i');
  a.rect(1, 3, 24, 20, rim);
  a.rect(3, 1, 20, 24, rim);
  a.rect(2, 3, 22, 20, 'i');
  a.rect(3, 2, 20, 22, 'i');
  a.rect(3, 3, 20, 13, background);
  a.rect(4, 4, 18, 3, 'n');
  for (const x of [2, 23]) {
    a.rect(x, 2, 1, 1, 'z');
    a.rect(x, 23, 1, 1, 'B');
  }
  label(a, key, 18, 1, 'e');
  return a;
}
function buildSkills() {
  const cast = slot('1', 'B', 's');
  cast.stamp(
      5, 3,
      '..........zzze.. .......yyy..ze.. .....yy....zee.. ....y.....zeee.. ...y......zee... ..j......zeee... ..j.....zzez.... .j.....zz....... .j....zz........ .....zz......... ....zz.......... ...zz........... ..zz............');
  const dodge = slot('SPACE', 'B', 's');
  dodge.stamp(
      4, 4,
      '........zyyyyy... .........zBBj.... .........zjBj.... ...B..y.zBBj..... ..B..y..zjBj..... .B..y..zyBBj..... B..y...eyyyz..... .B..y..eeezee.... ..B..y.zejjjzeee. ...B..yzzzyyyyyye .......jjj.jjjjjj');
  const tiles = {cast, dodge};
  for (const [id, rim, mid, high] of [
           ['resonance', 'a', 'd', 'g'], ['charged', 'm', 'h', 'f'], ['pulse', 'f', 'm', 'f']]) {
    const ready = id === 'pulse';
    const a = slot('2', rim, ready ? 't' : 's');
    a.oval(12, 10, 8, 4, mid, false);
    a.oval(12, 10, 4, 2, high, false);
    a.rect(11, 4, 3, 7, ready ? 't' : 's');
    a.stamp(
        10, 3, ['..X..', '.XXX.', 'XXXXX', '.XXX.', '..X..'].map(row => row.replaceAll('X', high)));
    if (ready) {
      a.rect(3, 17, 20, 6, 'h');
      label(a, '2', 18, 1, 'i');
      for (const x of [4, 20]) a.stamp(x, 4, '.f. fff .f.');
    }
    tiles[id] = a;
  }
  atlas('skills', tiles, 26, 5);
}

// Keep the found objects next to their name even if the sleeve was missed.
function buildMemories() {
  const sleeve = `
 ....zzzyy...
 ..zzyyyyyy..
 .zyyyyyjjyy.
 zyyyjjjkyyyj
 yyyyjj.kzyyj
 jjjj...kyyyj
 .......kyyyj
 .......jeyej
 .......kByBj
 .......yzzzy
 .......jjjjj`;
  const boat = `
 ......z......
 .....fyh.....
 ....ffyhh....
 ...fffy.hh...
 ..ffffy.hhh..
 .eeeeey.hhhh.
 ......y......
 zzzzzzzzzzzzz
 .BBBBBBBByyj.
 ..jjjKKjjjj..
 ...mmmmmmm...`;
  const width = 76, height = 16;
  const sheet = new Art(width, 3 * height);
  const tiles = {};
  const heading = new Art(40, height);
  heading.rect(0, 0, 40, height, 'n');
  const glyphs = {M: [17, 27, 21, 17, 17]};
  let x = 2;
  for (const letter of 'MEMORIES') {
    const wide = letter === 'M';
    const width = wide ? 5 : 3;
    const rows = wide ? glyphs.M : letters[letter].match(/../g).map(Number);
    rows.forEach((bits, y) => {
      for (let i = 0; i < width; i++)
        if (bits & (1 << (width - i - 1))) heading.rect(x + i, 5 + y, 1, 1, 'z');
    });
    x += width + 1;
  }
  const variants = {sleeve: [sleeve], boat: [boat], both: [sleeve, boat]};
  Object.entries(variants).forEach(([name, items], row) => {
    const panel = new Art(width, height);
    const end = 44 + 15 * items.length;
    panel.rect(1, 0, end - 2, height, 'i');
    panel.rect(0, 1, end, height - 2, 'i');
    panel.rect(2, 1, end - 4, height - 2, 'n');
    panel.stamp(2, 0, heading.p);
    panel.rect(42, 3, 1, 10, 'a');
    for (const [index, item] of items.entries()) panel.stamp(45 + index * 15, 2, item);
    sheet.stamp(0, row * height, panel.p);
    tiles[name] = {position: [0, row], properties: {solid: false, trigger: false}};
  });
  json('memories', {image: 'memories.png', tile_size: [width, height], tiles});
  sheet.write('memories');
}

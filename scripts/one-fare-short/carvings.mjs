import {boat} from './choir.mjs';
import {Art, objects} from './pixels.mjs';
import {bell} from './props.mjs';

const glyphs = {
  moon:
      '....zzz.... ..zze...... .zze....... .zz........ zze........ zze........ zze.......e .zze.....ez .zzze...ezz ..zzzeeezz. ....zzzz...',
  fish:
      '....z...... ....zz..... ..zzzzzz..z .zeezzzzz.z zziierrzzz. zziiezzzzz. .zeezzzzz.z ..zzzzzz..z ....zz..... ....z......',
  reed:
      '.....z..... ....zzz..z. .z..zzz..z. zzz.zzz.zzz zzz..z..zzz .z...z...z. .z...z...z. .zz..z..zz. ..zz.z.zz.. ...zzzzz... .zzzzzzzzz.'
};
export function plaque(name, lit) {
  const a = new Art(16, 16);
  a.rect(0, 0, 16, 16, lit ? 'f' : 'i');
  a.rect(1, 1, 14, 14, lit ? 'm' : 'd');
  a.rect(2, 2, 12, 12, lit ? 't' : 'n');
  a.stamp(2, 3, lit ? glyphs[name].replaceAll('z', 'f') : glyphs[name]);
  return a;
}
function relief() {
  const a = new Art(80, 16);
  a.rect(0, 0, 80, 16, 'i');
  a.rect(2, 1, 76, 14, 'b');
  a.rect(3, 1, 74, 1, 'l');
  a.rect(3, 14, 74, 1, 's');
  ['fish', 'reed', 'moon'].forEach((name, j) => a.stamp(6 + 26 * j, 0, plaque(name, false).p));
  for (const x of [23, 49]) a.stamp(x, 5, '....g.. .....c. cccccce .....c. ....g..');
  return a;
}
function belfry(name, tilt) {
  const a = bell(tilt);
  a.stamp(8, 0, plaque(name, tilt).p);
  return a;
}
function ripple(name, size) {
  const a = new Art(64, 32);
  const x = 32, y = 16;
  const r = [13, 22, 30][size], h = [6, 10, 14][size];
  if (name === 'moon') {
    a.oval(x, y, r, h, 'h', false);
    a.oval(x, y, r - 4, h - 2, 'f', false);
    a.rect(x - r, y - h, r * 2 + 1, h - 1, '.');
    for (const sign of [-1, 1]) a.stamp(x - 1 + sign * r, y - 2, '.f. fff .f.');
  } else if (name === 'fish') {
    for (const sign of [-1, 1]) {
      a.line(x, y - h, x + sign * r, y, 'm');
      a.line(x, y + h, x + sign * r, y, 'f');
      a.line(x + sign * r, y, x + sign * (r - 5), y - 5, 'h');
      a.line(x + sign * r, y, x + sign * (r - 5), y + 5, 'h');
    }
  } else {
    for (const sign of [-1, 1])
      for (let j = 0; j < 3; j++) {
        const dx = (r - j * 5) * sign;
        a.line(x + dx, y + h - j * 2, x + dx * .72, y - h + j, 'h');
        a.stamp(x + dx * .72 - 1, y - h + j - 1, '.f. fff .f.');
      }
  }
  return a;
}
function stripe(tight, north = false) {
  const a = new Art(32, 96);
  for (const x of [1, 29]) {
    a.rect(x - 1, 0, 3, 96, 'i');
    a.rect(x, 0, 1, 96, tight ? 'e' : 'x');
    for (let y = 0; y < 96; y += 6) a.rect(x, y, 1, 3, tight ? 'x' : 'B');
  }
  for (let y = tight ? 12 : 4; y < 94; y += 16) {
    for (const sign of [-1, 1]) {
      a.line(16, y + 3, 16 + 7 * sign, y - 1, 'k');
      a.line(16, y + 2, 16 + 7 * sign, y - 2, 'x');
      a.line(16, y + 1, 16 + 7 * sign, y - 3, tight ? 'e' : 'x');
    }
  }
  if (north) a.p.reverse();
  return a;
}
function screen(open) {
  const a = new Art(48, 48);
  for (const sign of [-1, 1]) {
    const side = sign < 0 ? 0 : 47;
    const pos = n => side - n * sign;
    const width = open ? 5 : 24;
    for (let i = 0; i < width; i++) {
      const x = pos(i);
      if (i % 5 <= 1) a.rect(x, 12, 1, 33, i % 5 ? 'J' : 'i');
      a.rect(x, 12 - Math.round(Math.sin(Math.PI * i / width) * 5), 1, 6, 'K');
      for (const y of [17, 26, 42]) {
        a.rect(x, y, 1, 4, 'n');
        a.rect(x, y, 1, 2, i % 6 ? 'K' : 'z');
        a.rect(x, y, 1, 1, 'J');
      }
    }
    for (const n of [1, width - 2]) {
      a.rect(pos(n), 9, 1, 36, 'J');
      a.rect(pos(n + 1), 9, 1, 36, 'i');
      a.stamp(pos(n) - 1, 4, '.z. JyJ ByB .J. .K.');
    }
  }
  if (!open)
    a.stamp(20, 22, '...zz... ..zyyz.. .zyJJyz. zyykkyyz zyykkyyz .zyJJyz. ..zyyz.. ...zz...');
  return a;
}

export function buildCarvings() {
  const items = {
    frieze: relief(),
    toy: new Art(32, 32),
    screen: screen(false),
    open_screen: screen(true),
    rope: stripe(false),
    taut: stripe(true),
    recoil: stripe(false, true),
    tighten: stripe(true, true)
  };
  boat(items.toy, 5, 6);
  for (const name of Object.keys(glyphs)) {
    items[name] = belfry(name, false);
    items[name + '_strike'] = belfry(name, true);
    items[name + '_lit'] = plaque(name, true);
    ['drop', 'wave', 'wake'].forEach((stage, i) => items[name + '_' + stage] = ripple(name, i));
  }
  objects('carvings', items);
}

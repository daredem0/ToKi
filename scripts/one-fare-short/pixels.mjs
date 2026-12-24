// Original pixel art for One Fare Short. No external images or fonts.
import {mkdirSync, writeFileSync} from 'node:fs';
import {crc32, deflateSync} from 'node:zlib';

const directory = new URL('../../example_project/OneFareShort/assets/sprites/', import.meta.url);
mkdirSync(directory, {recursive: true});
const bytes = n => {
  const a = Buffer.alloc(4);
  a.writeUInt32BE(n);
  return a
};
function chunk(id, body) {
  const payload = Buffer.concat([Buffer.from(id), body]);
  return Buffer.concat([bytes(body.length), payload, bytes(crc32(payload))]);
}
export const palette = {
  i: '090d1c',
  n: '10172b',
  v: '191c33',
  s: '24243b',
  b: '30334e',
  a: '414561',
  d: '515873',
  l: '666f88',
  g: '979ba1',
  c: 'c7c9bd',
  e: 'fff6d8',
  r: '0b202c',
  w: '123745',
  t: '195061',
  u: '24606a',
  m: '42988b',
  h: '88dab4',
  f: 'd9f6ce',
  o: '394944',
  p: '62816b',
  q: '9ba679',
  k: '552e28',
  j: '945022',
  y: 'f3ab32',
  z: 'ffe3a0',
  x: 'db514b',
  B: 'ba7040',
  S: '5c3833',
  L: '0c2531',
  R: '0d2b37',
  W: '153f4d',
  T: '245469',
  M: '337b83',
  D: '262f3c',
  K: '69472f',
  J: 'b5763c',
  // Grove canopy, sky and flowing water.
  A: '071f28',
  C: '0c3333',
  E: '10483c',
  F: '1d6241',
  G: '388253',
  H: '77ab51',
  I: 'aec855',
  N: 'e2e58d',
  O: '507d7d',
  P: '70a591',
  Q: 'aed7ae',
  U: '80c9ce',
  V: '499bab',
  X: 'f69767',
  Y: 'd96958',
  Z: '194c55',
};
export class Art {
  constructor(w, h) {
    this.w = w;
    this.h = h;
    this.p = Array.from({length: h}, () => Array(w).fill('.'));
  }
  rect(x, y, w, h, t) {
    x = Math.round(x);
    y = Math.round(y);
    for (let j = Math.max(0, y); j < Math.min(this.h, y + h); j++) {
      if (x + w > 0) this.p[j].fill(t, Math.max(x, 0), x + w);
    }
  }
  line(x, y, a, b, t) {
    const d = Math.max(1, Math.abs(a - x), Math.abs(b - y));
    for (let j = 0; j <= d; j++) this.rect(x + (a - x) * j / d, y + (b - y) * j / d, 1, 1, t);
  }
  oval(x, y, rx, ry, t, fill = true) {
    for (let j = -ry; j <= ry; j++) {
      const w = Math.round(rx * Math.sqrt(1 - j * j / (ry * ry)));
      if (fill)
        this.rect(x - w, y + j, 2 * w + 1, 1, t);
      else
        for (const s of [-1, 1]) this.rect(x + s * w, y + j, 1, 1, t);
    }
    if (!fill)
      for (let i = -rx; i <= rx; i++) {
        const h = Math.round(ry * Math.sqrt(1 - i * i / (rx * rx)));
        for (const s of [-1, 1]) this.rect(x + i, y + s * h, 1, 1, t);
      }
  }
  stamp(x, y, rows, flip = false) {
    if (typeof rows === 'string') rows = rows.trim().split(/\s+/);
    rows.forEach((row, j) => [...row].forEach((t, i) => {
      if (t !== '.') this.rect(x + (flip ? row.length - 1 - i : i), y + j, 1, 1, t);
    }));
  }
  tile(x, y, size = 16) {
    const a = new Art(size, size);
    a.p = this.p.slice(y, y + size).map(row => row.slice(x, x + size));
    return a;
  }
  write(name) {
    const data = Buffer.alloc((this.w * 4 + 1) * this.h);
    for (const [j, row] of this.p.entries())
      for (const [i, t] of row.entries()) {
        if (t === '.') continue;
        if (!palette[t]) throw Error('Missing pigment ' + t);
        data.writeUInt32BE(
            Number.parseInt(palette[t] + 'ff', 16), j * (this.w * 4 + 1) + 1 + 4 * i);
      }
    writeFileSync(new URL(name + '.png', directory), Buffer.concat([
      Buffer.from('89504e470d0a1a0a', 'hex'),
      chunk('IHDR', Buffer.concat([bytes(this.w), bytes(this.h), Buffer.from([8, 6, 0, 0, 0])])),
      chunk('IDAT', deflateSync(data, {level: 9})),
      chunk('IEND', Buffer.alloc(0)),
    ]));
  }
}
export function json(path, value) {
  const url = new URL(path + '.json', directory);
  mkdirSync(new URL('.', url), {recursive: true});
  writeFileSync(url, JSON.stringify(value, null, 2) + '\n');
}
export function atlas(name, tiles, size = 16, cols = 8) {
  const images = Object.entries(tiles);
  const sheet = new Art(cols * size, Math.ceil(images.length / cols) * size);
  const meta = {image: name + '.png', tile_size: [size, size], tiles: {}};
  images.forEach(([key, art], i) => {
    const x = i % cols, y = Math.floor(i / cols);
    if (art.w !== size || art.h !== size) throw Error(key);
    sheet.stamp(x * size, y * size, art.p);
    meta.tiles[key] = {position: [x, y], properties: {solid: !!art.solid, trigger: false}};
  });
  json(name, meta);
  sheet.write(name);
}
export function objects(name, images) {
  const sheet = new Art(
      Math.max(...Object.values(images).map(a => a.w)),
      Object.values(images).reduce((s, a) => s + a.h, 0));
  const meta = {sheet_type: 'objects', image: name + '.png', tile_size: [16, 16], objects: {}};
  let y = 0;
  for (const [key, art] of Object.entries(images)) {
    sheet.stamp(0, y, art.p);
    meta.objects[key] = {position: [0, y / 16], size_tiles: [art.w / 16, art.h / 16]};
    y += art.h;
  }
  json(name, meta);
  sheet.write(name);
}

import {palette} from './pixels.mjs';

// Each ramp runs from the shadow side of a material to the last catch of light.
// Private-use characters keep the symbols in the other sheets independent.
let pigment = 0xe300;
function tones(hex) {
  return hex.split(' ').map(value => {
    const key = String.fromCharCode(pigment++);
    palette[key] = value;
    return key;
  });
}
export const river = tones('081727 0d2032 112638 153146 1b394b 244658 355a68 477282');
export const stone = tones('131d31 202d41 2a3a50 394959 4a5967 5d6b77 7c8790 a3aba7');
export const roof = tones('10192a 1c293f 293650 374762 485873 5c6e86 84909b a4afae');
export const moss = tones('122533 1e3439 2c4946 436058 60745b 899057 b2ad6c dbcd8e');
export const wood = tones('110f1e 221f2b 332b34 4c3a39 695045 94684c c18a5c eeb578');
export const fire = tones('352437 5d3633 843b2d b65832 dd7540 e9a55b ffc983 fff1bd');
export const fabric = tones('272536 4b3640 633643 94403d b85f49 c68361 d6ad86 e9d2a4');
export const plank = tones('132031 202b3c 2e3948 3d4856 505562 635f60 7f736c a18a77');
export const ice = tones('16344d 254861 3a647a 548398 73a0ad 9db9bf bdd1cf e0dfc7');
export const ink = 'i';

// Local sequences keep adding detail to one window from changing the next.
export function dice(seed) {
  let state = Math.imul(seed, 2654435761);
  return n => {
    state = Math.imul(state, 1664525) + 1013904223 >>> 0;
    return Math.floor(n * state / 4294967296);
  };
}

export function print(a, x, y, rows, ramp, flip = false) {
  a.stamp(x, y, rows.trim().split(/\s+/).map(row => [...row].map(c => ramp[c] ?? c)), flip);
}

export function stripe(a, x, y, width, colors) {
  colors.forEach((c, i) => a.rect(x, y + i, width, 1, c));
}

export function post(a, x, y, height, rope = false) {
  const top = y - height;
  a.rect(x - 4, top, 8, height, ink);
  for (const [i, t] of [5, 3, 4, 3, 2, 1].entries())
    a.rect(x - 3 + i, top, 1, height - 1, wood[t]);
  a.oval(x - 1, top, 4, 2, wood[1]);
  a.oval(x - 1, top - 1, 3, 1, wood[5]);
  a.rect(x - 2, top - 1, 4, 1, wood[3]);
  a.rect(x - 3, top - 2, 4, 1, wood[7]);
  if (rope) {
    for (const d of [4, 6, 8]) {
      a.rect(x - 5, top + d, 10, 2, wood[1]);
      a.line(x - 4, top + d + 1, x + 3, top + d, wood[5]);
      a.rect(x - 2, top + d, 2, 1, wood[7]);
    }
  }
}

export function cord(a, x, y, u, v, sag, light = 5) {
  for (let i = 0; i <= u - x; i++) {
    const k = i / (u - x);
    const h = (1 - k) * y + k * v + 4 * k * (1 - k) * sag;
    a.rect(x + i, h + 1, 1, 1, wood[1]);
    a.rect(x + i, h, 1, 1, wood[i % 4 === 1 ? light - 2 : light]);
  }
}

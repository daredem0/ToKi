import {Art} from './pixels.mjs';

// Draw from the shadow at the far end back towards the wide, lit landing.
function flight(width, depth, far, near) {
  const a = new Art(width, depth);
  const mid = Math.floor(width / 2);
  a.rect(0, 0, width, depth, 'i');
  for (let i = 0; i < 6; i++) {
    const half = far + Math.round((near - far) * i / 5);
    const y = Math.floor(i * depth / 6);
    const height = Math.floor((i + 1) * depth / 6) - y;
    const left = mid - half;
    a.rect(left, y, 2 * half + 1, height - 1, 'ssbbaa'[i]);
    a.rect(left, y + 1, 2 * half + 1, 1, 'ddllgg'[i]);
    a.rect(left + 1, y + 2, 2 * half - 1, 1, 'bbaadd'[i]);
    a.rect(left + (i % 2 ? 3 : 2 * half - 3), y + 1, 1, 2, 's');
  }
  for (const dy of [-5, 1]) {
    const y = Math.floor(depth / 2) + dy;
    a.stamp(mid - 5, y, '.....f..... ...hh.hh... .hh.....hh. m.........m');
    a.stamp(mid - 5, y + 1, '.....t..... ...tt.tt... .tt.....tt. t.........t');
  }
  return a;
}

export function archSteps() {
  return flight(31, 24, 9, 14);
}

function parapets(a, near, far) {
  const mid = a.w / 2;
  for (const side of [-1, 1]) {
    for (let y = 0; y < a.h; y++) {
      const offset = Math.round(far + (near - far) * y / (a.h - 1));
      const x = mid + side * offset;
      a.rect(x - 2, y, 5, 1, 's');
      a.rect(x - 1, y, 3, 1, y % 8 ? 'a' : 'b');
      a.rect(x - 1, y, 1, 1, y % 8 ? 'l' : 'd');
    }
    const post = mid + side * near;
    a.rect(post - 3, a.h - 6, 7, 6, 'n');
    a.rect(post - 2, a.h - 5, 5, 4, 'd');
    a.rect(post - 2, a.h - 5, 5, 1, 'c');
  }
}

export function northSteps() {
  const a = flight(48, 32, 10, 17);
  parapets(a, 20, 13);
  return a;
}

export function eastSteps() {
  // At the Grove the bridge meets the stairs from the left.
  const a = flight(32, 48, 6, 10);
  parapets(a, 13, 9);
  const exit = new Art(a.h, a.w);
  for (let y = 0; y < a.h; y++)
    for (let x = 0; x < a.w; x++) exit.p[x][a.h - y - 1] = a.p[y][x];
  return exit;
}

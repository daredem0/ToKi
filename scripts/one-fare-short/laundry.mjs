// Five bridges, the centre one opening an extra recess to the north.
import {Art, objects} from './pixels.mjs';
import {ledge} from './abbey.mjs';
import {buildLinen} from './linen.mjs';
import {saveWashHouse, washHouse} from './wash-court.mjs';
import {washDetails} from './wash-details.mjs';
import {runningWater} from './wash-flow.mjs';

function bridge(surf) {
  const a = new Art(64, 48);
  for (let x = 0; x < 64; x += 16)
    for (let y = 0; y < 48; y += 16) {
      a.rect(x, y, 16, 16, 'w');
      a.rect(x + 1, y + 1, 15, 13, surf ? 'f' : y === 16 ? 'm' : 'u');
      a.rect(x + 1, y + 1, 14, 11, surf ? 'h' : y === 16 ? 'h' : 'm');
      a.rect(x + 2, y, 12, 1, surf ? 'f' : 'h');
      a.stamp(
          x + 5, y + 3,
          y === 16 ? '..m.. .m.m. m.f.m .m.m. ..m..' : '...u. ..u.. .u... .u.u. ..u..');
      if (surf)
        for (let j = 0; j < 8; j++) a.rect(x + j * 2, y + ((x + 3 * j) % 13), 1, 3, 'f');
    }
  for (const y of [0, 45])
    for (let x = 0; x < 64; x += 8) {
      a.rect(x, y, 7, 3, 't');
      a.rect(x, y, 6, 1, 'h');
    }
  return a;
}
// The north side step surfaces on the same beat as its span.
function refuge() {
  const a = new Art(64, 80);
  a.stamp(0, 32, bridge(false).p);
  for (let i = 0; i < 4; i++) {
    a.stamp(i * 16, 0, ledge(true, i % 3).p);
    a.stamp(i * 16, 16, ledge(false, i % 3).p);
  }
  return a;
}
function warning(stage) {
  const a = new Art(48, 48);
  const radius = [22, 16, 10, 20][stage];
  for (let j = 0; j < 8; j++) {
    const ang = j * Math.PI / 4;
    const x = 24 + 20 * Math.cos(ang), y = 24 + 20 * Math.sin(ang);
    a.rect(x - 1, y - 1, 3, 3, 'i');
    a.rect(x, y, 1, 1, 'z');
  }
  if (stage === 3) {
    for (let i = 0; i < 12; i++) {
      const ang = i * Math.PI / 6;
      for (const k of [6, 14]) {
        const x = 24 + k * Math.cos(ang), y = 24 + k * Math.sin(ang);
        a.line(x, y, x + 7 * Math.cos(ang), y + 7 * Math.sin(ang), 'x');
        a.line(x - 1, y - 1, x + 6 * Math.cos(ang), y + 6 * Math.sin(ang), 'e');
      }
    }
  } else {
    a.oval(24, 24, 21, 21, 'k', false);
    a.oval(24, 24, 20, 20, 'x', false);
    a.oval(24, 24, radius, radius, 'e', false);
    a.oval(24, 24, radius - 1, radius - 1, 'x', false);
    for (const j of [-1, 1]) a.stamp(21, 22 + 16 * j, '...x... ..xxx.. .xxzxx. xxxxxx.', false);
  }
  return a;
}
export function buildLaundry() {
  const hall = washHouse();
  saveWashHouse(hall);
  washDetails();
  runningWater(hall);
  objects('weir', {
    span: bridge(false),
    surf: bridge(true),
    refuge: refuge(),
    wide: warning(0),
    close: warning(1),
    last: warning(2),
    burst: warning(3)
  });
  buildLinen();
}

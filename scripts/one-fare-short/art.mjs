// Rebuild the original sprite sheets, tileset and tilemap in the example project.
import {buildOpening} from './opening.mjs';
import {buildHarbour} from './harbour.mjs';
import {buildGrove} from './grove.mjs';
import {buildNave} from './nave.mjs';
import {buildReflections} from './river.mjs';
import {buildAbbey} from './abbey.mjs';
import {buildCast} from './cast.mjs';
import {buildLaundry} from './laundry.mjs';
import {buildProps} from './props.mjs';

buildAbbey();
buildCast();
buildProps();
buildReflections();
buildLaundry();
buildNave();
buildGrove();
buildHarbour();
buildOpening();

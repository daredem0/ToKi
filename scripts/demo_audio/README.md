# Bellwake and Ashfall demo sounds

These original sound effects were generated for ToKi with OpenAI Sound. The
five recordings were trimmed and levelled for gameplay, then encoded as
stereo Ogg Vorbis at 48 kHz. The four loops use overlapping, crossfaded ends.

| Source | Clips |
| --- | --- |
| Rain | `bw_rain`, `bw_downpour` |
| Wind | `bw_breeze`, `bw_gust` |
| Thunder | `bw_thunder_near`, `bw_thunder_far` |
| Blade | `bw_swing_a`, `bw_swing_b`, `bw_strike`, `bw_metal` |
| Creature | `bw_growl`, `bw_bark`, `bw_yelp`, `bw_fall` |

Git LFS stores the Ogg files. The generator also refers to Bellwake’s own
project effects by their existing clip names. Run it from the repository root
with `python3 -B scripts/lighting_demo.py --weather target/sound-demo` and
choose a new destination for each run.

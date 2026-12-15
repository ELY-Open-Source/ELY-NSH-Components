# ELY NSH UI — v0.2 update film

60 s, 1920 x 1080, 60 fps, the launch film's look and engine (`SPEC.md`, `assets/lib/film.js`): one vermilion dot, flat geometry on one canvas, one shot. `update.html` → `compositions/update.html` → `assets/lib/update.js`.

Music: "Riptide" (Kevin MacLeod, incompetech.com, CC BY 4.0), cut by `python video/tools/music.py update` to 32 bars: source bars 0–7, 125–136 and 162 to the track's own ending (final hit 58.15 s), mastered to −14 LUFS. Credit as in `SPEC.md`.

| act | bars | s | picture |
| --- | --- | --- | --- |
| BEAT | 0–1 | 0–3.8 | The dot hops on the beat. |
| FIELD | 2–7 | 3.8–15.0 | 360 base tiles spring out; bar 4 the 2,280 restored domain tiles fill the 66 x 40 field; bar 6 the dot lands on each digit of `2640`. |
| CRATES | 8–11 | 15.0–22.5 | The slam packs the field into 22 crates (`ely-nsh-base`, `ely-nsh-ui`, twenty domains); each landing shows its count. |
| COPY | 12–19 | 22.5–37.5 | The finance crate opens into AlgoOrderPanel; `DomainCopy` switches its copy EN → 中 → EN → 中 on the downbeats while the `{qty}` value stays; Start runs the progress; bar 17 the dot drags the panel to a phone width and it reflows; bar 19 it packs back. |
| PUBLISH | 20–26 | 37.5–50.6 | On ink the dot lands on each crate and it flips to published; `CRATES.IO` drops in; `cargo add ely-nsh-base` types on with the dot as caret. |
| BRAND | 27–31 | 50.6–60 | Paper floods back; the dot plots the mark, lands at its foot; `ELY NSH UI`, `v0.2.1`, `ELYNSH.ELYDORA.COM`. |

Build: `python video/tools/assets.py fonts`, `python video/tools/music.py update`, then from `video/`: `npx --yes hyperframes@0.10.40 render -c update.html --quality delivery --output renders/ely-nsh-ui-v0.2.1-update.mp4`.

# ELY NSH UI — launch film

GOAL: a designer or engineer who watches it opens elynsh.elydora.com to drag a knob, sure that 2,640 components drawn as one system run on six targets inside the frame budget.

OUTPUT: HyperFrames 1920 x 1080, 60 fps, MP4 (H.264, yuv420p), stereo 48 kHz.

TIME: 300 s x 60 = 18,000 frames. 120 BPM: beat 0.5 s = 30 frames, bar 2 s = 120 frames, 150 bars. `assets/lib/film.js` is the clock: `FILM.at(bar, beat)` gives film seconds, `FILM.chapter(id)` the chapter. Every chapter starts on a bar line; every change of layout lands on a beat.

## LOOK — an engineering drawing set, plotted live, and a flip-dot board

- **paper**: `#EAE9E4`, flat. No texture, grain, vignette, gradient, shadow, blur or glow anywhere in the film.
- **night**: `#111111`, the same palette's dark sheet (`FILM.palette("orthographic", "dark")`: ink `#F7F6F2`, accent `#FF4400`, muted `#2D2C2A`, dim `#B6B5B0`).
- **ink**: `#111111` carries every word and every structural line. Line weights: 1 px construction and dimension lines, 2 px object outlines, 4 px the one line that matters in a shot. No other weights.
- **sheet**: `#F7F6F2` only as the face of a drawn object (a knob face, a row, a key), never as a panel behind content.
- **accent**: `#F74200` (night: `#FF4400`): one focus per frame — the value, the lit step, the live number. Never two groups at once.
- **dots**: the flip-dot disc. Paper: on `#111111`, off `#D2D1CC`. Night: on `#F7F6F2`, off `#2D2C2A`. `assets/lib/dots.js` holds the site's 5x7 font, `compose()` and the seekable `board()` renderer.
- **type**: Inter 700 display, uppercase, tracking -0.045em, line-height 0.8: hero 240–320 px, title 120 px. ELY Mono 500 for data, uppercase, tracking +0.04em: 28–40 px. Doto 900 for dot numerals. Nothing under 28 px is meant to be read.
- **grid**: 12 columns, 96 px margins, 24 px gutter, 122 px column, 8 px baseline (`FILM.GRID`). Everything aligns to it. Left-aligned by default; centred only for the mark and the end card.
- **camera**: orthographic. Translate and uniform scale only. No rotation of the camera, no perspective, no 3D tilt, no skew. A drawn object may rotate about its own centre (a knob turns).
- Hierarchy comes from size, weight, alignment and space — never from boxes, cards, dividers or explanatory words.

## OBJECTS — real, from the repo

Everything that claims to be the product is the product: rebuild only the piece a shot uses, from its source, at 1.6–2x real size, and compare it with its snapshot before you keep it.

- Knob 0301 (`crates/ely-base/src/styled/knob.rs`, snapshot `.nsh/snapshots/web/orthographic-light/0301.png`): sheet face, 2 px outline, accent value arc from the minimum to the pointer, accent rectangular pointer, radial ticks outside, centre `+`.
- Fader 0305, StepSequencer 0331, Oscilloscope 0344, DataTable 0141, VirtualList 0147: their `crates/ely-base/src/styled/*.rs` and snapshots.
- The mark (the site header's logo) in `assets/lib/mark.js`: `MARK.draw(ctx, x, y, size, p, ink, accent)` plots it centred at (x, y) to progress p (outline, ring, hub, accent dot); the mark chapter and the finale use it.
- The site's own drawings: flip-dot hero (`site/js/hero.js`), third-angle projection (`site/js/projection.js`), groovebox (`site/js/instruments.js`), 2,640-dot domain board (`site/js/domains.js`), hue dial and halftone dissolve (`site/js/themes.js`), frame budget (`site/js/budget.js`), targets (`site/js/targets.js`).
- Real renders: `.nsh/snapshots/<ios|android|macos|windows|linux|web>/orthographic-light/NNNN.png`, and web in all 20 palettes `.nsh/snapshots/web/<theme>-<light|dark>/NNNN.png`. Atlases of all 2,640 web demos per palette: `video/assets/atlas/<theme>-<mode>.webp` (66 x 40 tiles of 48 px; tile n at column n % 66, row n // 66, cropped from the page at 0,196–390,586). Thumbnails and originals: `python video/tools/assets.py thumbs|full ...`.
- Real data: `manifest.json` (number, name, domain, dependencies), `ELY-NSH组件清单-2640.txt`, `themes/*.json`, `perf/results/*.json` (e.g. Windows `0141 DataTable scroll 100k`: max 5.08 ms, 0 dropped of 1,313 frames; `omarchy-themes.json`: switch times 21–40 ms).

## WORDS

Only these: strings in `site/copy.json` verbatim (section names, view names, target names, `{value} MS` …), component numbers and names from `manifest.json`, theme names from `themes/index.json`, numbers read from the repo files above, and `ELYNSH.ELYDORA.COM`. No taglines, subtitles, secondary labels, explanatory or descriptive text; a number may carry at most its one word from `site/copy.json`. Need another word: ask the lead, who asks the writer.

## MOTION — how a plotter and a flip-dot board move

- **pen**: lines are plotted, never faded: the stroke grows at a constant pen speed (2,000 px/s for 2 px outlines, 3,000 px/s for 1 px lines), arcs in one stroke, the pen lifted between strokes.
- **dots**: a flip lasts 4 frames and shows the disc edge-on at mid-turn; a sweep crosses one column per frame, left to right.
- **sheet feed**: a new world arrives on a bar line by a hard cut or by the paper feed — the whole sheet moves on one axis in 24 frames, `FILM.EASE.camera`.
- **type**: words land whole on a beat or are wiped in by a 1 px vertical rule crossing them in 12 frames. Never fade, slide up or scale in. Text never moves while it is read.
- **numbers** roll by flipping dots and land on a downbeat.
- **eases**: enter `expo.out`, move `power3.inOut`, exit `power2.in`, camera `expo.inOut`. No springs, no overshoot.
- **durations**: small moves 12 frames, object moves 24–36, camera 24–48; staggers 1–2 frames.
- One hero move per shot; secondary moves travel 50–70% as far and start 6–12 frames later; everything else holds still. Something new every 1–2 beats; a new layout at least every 2 bars.

## SOUND

The score is played by the library's own groovebox (`site/js/instruments.js`: kick, snare, hat, synth; 16 steps; scale [0,3,5,7,10,12,15,17] over 110 Hz), rendered offline at 120 BPM into `assets/audio/score.wav` by `video/score/`. `assets/lib/score.js` is the one source of what plays when: any scene that shows a step, a knob value or a waveform reads it, so what is seen is what is heard. The CUTOFF knob's value is `FILM.cutoff(t)` (bars 28–67); its pointer angle is `FILM.knobAngle(value)`; the knob in projection and instruments and the filter in the score all read that one function. Arrangement by bar:

| bars | chapter | score |
| --- | --- | --- |
| 0–7 | open | hat 16ths, the flip-dot sweeps |
| 8–19 | list | + low synth pulse, filter closed, rising |
| 20–27 | mark | kick enters on bar 20's downbeat |
| 28–47 | projection | kick, hat, synth arpeggio; snare from bar 36; cutoff follows the knob on screen |
| 48–67 | instruments | the groovebox on screen plays; breakdown 60–63, drop on 64 |
| 68–87 | domains | driving; the synth pattern changes with each domain |
| 88–107 | themes | the synth wave changes with each palette, on the bar |
| 108–123 | budget | half-time, snare on 3 |
| 124–137 | targets | double-time hats, a six-step motif |
| 138–149 | finale | riser 138–141, impact on 142's downbeat, outro; last hit on 148, ring-out |

Effects: only the bundled HyperFrames SFX, only on a visible cause (a sheet feed), 3–6 dB over the bed. Mix −14 LUFS, true peak ≤ −3 dBTP (the renderer's delivery ceiling).

## SHOTS — ten chapters, each enters from the last one's final frame

Each chapter is `compositions/<id>.html`. Its first frame equals the previous chapter's handoff; its last frame is its own handoff, exactly as written here (centre = 960, 540).

| chapter | bars | film s | ground | the hero | handoff at its last frame |
| --- | --- | --- | --- | --- | --- |
| open | 0–7 | 0–16 | paper | Frame 0 is the flip-dot board mid-sweep, full bleed: the 66 x 40 field of 2,640 dots (pitch 24 px, radius 6, origin 168, 60) writes 2640, then the counts that matter, each landing on a downbeat. | The whole field on (`#111111`), dot 0301 (row 4, column 36) in accent. |
| list | 8–19 | 16–40 | paper | The dots unfold into the closed list: 2,640 rows (number + name, ELY Mono 32 px), a recycling list that runs 0001→2640 faster and faster, then brakes and stops with 0301 KNOB on the centre line. | Paper and one 2 px ink rule, x 96–1824, y 540. |
| mark | 20–27 | 40–56 | paper | The rule becomes a baseline; the mark is plotted stroke by stroke and the wordmark ELY NSH UI wiped in on bar 20's downbeat with the kick. | Paper and one accent disc, Ø 24, at the centre. |
| projection | 28–47 | 56–96 | paper | Knob 0301 in third-angle projection: the front view is plotted from the disc, construction lines carry it to TOP and SIDE; the knob turns and all three views follow; it comes apart into the base parts it is drawn from, which then build the composed components that use it (`manifest.json` dependencies). | Paper and one 2 px ink circle, Ø 480, at the centre. |
| instruments | 48–67 | 96–136 | night | The circle becomes the CUTOFF knob of the groovebox; step grid, fader, VU and oscilloscope assemble; the playhead, the lit steps, the knob and the scope trace are the score you hear. | Night and one accent square, 24 x 24, at the centre. |
| domains | 68–87 | 136–176 | night → paper | The lit step multiplies into the 2,640-dot board of 22 domains; each domain lights with its real count; the camera dives into one domain, dots become real renders, then into 0301's render. | Paper and the web render of 0301 (`orthographic-light/0301.png`) at height 1080, centred (x 710.5–1209.5). |
| themes | 88–107 | 176–216 | paper | The render pulls back; the same component in all 20 palettes, one per bar, through the halftone dissolve; the hue dial turns; then a terminal line `omarchy theme set <name>` and the UI recolours with its measured time. | Night and one 2 px accent rule, x 96–1824, y 540. |
| budget | 108–123 | 216–248 | night | The rule is 8.33 MS; real frame times trace under it; DataTable 0141 scrolls 100,000 rows with its row slots recycling in view; Windows' measured 5.08 MS lands. | Paper and one 2 px ink rule, x 96–1824, y 540. |
| targets | 124–137 | 248–276 | paper | The rule splits into six columns, one per target; on every beat the next component appears on all six at once (real snapshots, one baseline), 56 beats. | Paper and one 48 x 48 atlas tile of 0301 (orthographic-light) at the centre. |
| finale | 138–149 | 276–300 | paper | The tile multiplies into the mosaic of all 2,640 real renders; on 142's downbeat a sweep carries it through all 20 palettes; the tiles flip like dots into the mark and ELY NSH UI; ELYNSH.ELYDORA.COM types in under it on bar 146 and holds. | The end card, held to 300 s. |

## BANNED

A dark void with small things floating; glow, bloom, particles; gradients, glass, blur, shadows, grain, vignettes; perspective, 3D tilt, camera rotation, skew; fades or slide-ups on text; scale-in titles; springs or overshoot; nested boxes or cards, frame borders, extra dividers, corner labels, corner brackets, HUD readouts; taglines, subtitles, secondary labels, explanatory text; three cards in a row; KPI grids; a title over a dimmed screenshot; the logo docked in a corner; everything centred; everything fading in at once; text that moves while it is read; invented UI or numbers; `Math.random` (use `FILM.rng(seed)`), `Date.now`, timers.

## QA

Every handoff frame and the frame after it; one frame per bar; the payoff (bar 142); the end card (299 s). Each must read as a finished drawing: aligned to the grid, one accent focus, nothing clipped or overlapping, no banned item.

## BUILD

The generated images, fonts, audio and `assets/lib/scope.js` are not in git. From the repo root, once `.nsh/snapshots` holds every target:

    python video/tools/assets.py palettes
    python video/tools/assets.py data
    python video/tools/assets.py fonts
    python video/tools/assets.py atlas
    python video/tools/assets.py domains
    python video/tools/assets.py full ios 1313
    python video/tools/targets.py

Then from `video/`: `node score/render.mjs` (the score and `assets/lib/scope.js`), `python score/measure.py`, `npm run check`, and `npm run render`. `render.mjs` reads `assets/sfx/whoosh.mp3`, Pixabay's whoosh (Pixabay Content License) from the media-use skill's `audio/assets/sfx/`; it is not in git.

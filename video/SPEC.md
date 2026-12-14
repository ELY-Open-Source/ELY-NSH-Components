# ELY NSH UI — launch film: One dot

GOAL: a designer or engineer who watches it has seen one vermilion dot bounce to a rock track and become every control, one machine, 2640 components, every screen, twenty palettes and twenty industries, then the ELY NSH UI mark, and opens elynsh.elydora.com.

OUTPUT: HyperFrames 1920 x 1080, 60 fps, MP4 (H.264, yuv420p), stereo 48 kHz AAC.

TIME: 300 s x 60 = 18,000 frames. Music at 128 BPM: first beat T0 = 0.0239 s, beat 0.468753 s (28.125 frames), bar 1.875012 s (112.5 frames), 160 bars. Bar n starts at T0 + n x bar. Every event is timed in seconds on this grid (`window.MUSIC`), never rounded to frames. `assets/lib/film.js` is the clock. The grid is fitted; the attacks sit a median 9.4 ms before it (`tools/music.py` measures it over the 448 beats with a clear attack), so the picture's beat sits at the attack less half a frame and each landing shows on the frame nearest its sound.

## THE RULES OF THIS FILM

- **Pure geometry.** Every shape is a flat fill or a flat stroke drawn on one canvas from film time: dots, rings, squares, pills, bars, lines, arcs, the mark's trapezoid. No footage, recordings, screenshots, atlases, images, icons or product UI captures.
- **One shot.** One scene, one canvas, one camera, zero cuts. The camera pans and zooms (orthographic, no rotation, perspective or skew). The ground changes colour only when a shape grows past the frame.
- **The dot.** One vermilion dot is the protagonist from frame 0 to frame 17,999. It is never duplicated, hidden or replaced; everything else is made by its landings.
- **Bounce and rhythm tell the story.** The dot lands on beats; each landing makes a part spring into place or a control change state. Springs overshoot (回弹). Nothing fades: shapes appear by springing from zero size, by a wipe or by a growing shape.

## LOOK

- **ground**: orthographic light paper `#EAE9E4`; ink `#111111`; sheet `#F7F6F2`; muted `#D2D1CC`; dim `#5C5A54`. The dot is the palette's accent: `#F74200` on paper, `#FF4400` on ink. In RECOLOURS each palette's own ground, ink and accent (`assets/lib/palettes.js`, from `themes/*.json`).
- **strokes**: ink, 4 px at camera scale 1 (the token border 2 at 2x); hairline 2 px. Radii 0, 24 (standard 12 at 2x) and pill. Shadow 0, gradient 0, blur 0, grain 0, vignette 0, opacity 1 everywhere (style rule R5).
- **scale**: at camera scale 1 the dot is 64 px across; a control is 96–480 px; the 66 x 40 tile field is 29 px a cell on the frame.
- **type** (the film's only words): `ELY NSH UI` in Inter 700, 136 px, tracking -0.045em; `ELYNSH.ELYDORA.COM` in ELY Mono 500, 44 px, tracking +0.04em; `2640` drawn in lit cells of the 66 x 40 field with the site's 5 x 7 dot font (`assets/lib/dots.js`).

## OBJECTS

The controls are the library's base components as flat geometry: Button 0001, Switch 0043, Checkbox 0041, Slider 0051, Knob 0301 (270° sweep, 10° ticks), SegmentedControl 0033, Fader 0305, VuMeter 0320, ProgressRing 0078, Tabs 0166, Rating 0054, BarChart 0213. The machine adds StepSequencer 0331, Waveform 0343 and VirtualList 0147. The mark is the site header's (`assets/lib/mark.js`): trapezoid, ring, hub, and the dot at its foot.

## MOTION

- **springs** (closed form, a damped cosine from the event time): pop ζ 0.40 at 3.4 Hz (25 % overshoot, settles in a beat); snap ζ 0.50 at 4 Hz (16 %); settle ζ 0.65 at 3 Hz (7 %); squash ζ 0.30 at 5 Hz; slam ζ 0.25 at 2.5 Hz. A size or corner radius that springs to 0 stops at 0.
- **the dot's flight**: a parabola between two landings under one gravity, 8,738 px/s² at scale 1 (a one-beat hop rises 240 px, an eighth 60 px, a bar 3,840 px); horizontal speed constant through a hop. Landing squash 1.35 x 0.65 (area kept), springing back; in flight it stretches along its velocity, at most 1.15.
- **camera**: keyed moves, centre linear and zoom in log space, eased expo.inOut over 1–4 beats; it arrives before a landing and holds through it.
- **music-driven parts**: meters, faders, knobs and charts read the track's own energy per beat in eight bands (`assets/lib/music-data.js`), each new value reached with the snap spring; the waveform reads the track's envelope at 100 Hz.
- Every frame is drawn from t alone: no state kept between frames, no integrators, no `Math.random`, `Date.now` or timers.

## ACTS

Bars are the track's; times in seconds. Each act starts on the frame the last one ends.

| act | bars | s | music | picture |
| --- | --- | --- | --- | --- |
| BEAT | 0–1 | 0–3.8 | riff from the first beat | Frame 0: the dot squashed on the first beat at the frame's centre; it rebounds and hops in place on every beat. |
| BECOMES | 2–13 | 3.8–26.3 | riff | Each downbeat it lands in a new control that springs up around it, plays it for the bar, and hops on; the camera pans with it. Button, Switch, Checkbox, Slider, Knob, SegmentedControl, Fader, VuMeter, ProgressRing, Tabs, Rating, BarChart, each left behind at rest in ink. |
| LINES UP | 14–19 | 26.3–37.5 | riff, then the softer B and its stop on bar 19 | The camera pulls back to the row of twelve; they spring into a 4 x 3 block; on bar 19 the dot leaps out of the top of the frame. |
| BUILDS | 20–38 | 37.5–73.1 | riff returns; softer C from bar 35 | Bar 20: the dot slams into the block and the twelve burst into a console; knobs, faders, meters, a step sequencer and a waveform spring in by bar 30 and play the track; the dot lands on a part each beat. From bar 35 the camera pulls back until the console is small. |
| MULTIPLIES | 39–47 | 73.1–90.0 | breakdown, hits on bars 39, 43, 47 | Bar 39: the console snaps into one tile. Bar 43: 360 tiles spring out (24 x 15). Bar 47: 2,280 more fill the 66 x 40 field. |
| 2640 | 48–49 | 90.0–93.8 | the second riff | The cells of `2640` flip to the accent, column by column. |
| ADAPTS | 50–63 | 93.8–120.0 | second riff, dip at 62 | The field streams into one desktop window's layout; the dot grabs its corner each two bars and drags it through six screens (macOS, Windows, Linux, web, iOS, Android), the layout reflowing; bars 62–63 the six stand in a row. |
| RECOLOURS | 64–85 | 120.0–161.3 | two hits, then the guitar section | The six close up; from bar 65 each downbeat landing floods the next palette from the dot, ten light then ten dark, ending on orthographic dark. |
| PLAYS | 86–105 | 161.3–198.8 | the loudest chorus | On ink the screens fold back into the console, bigger: sequencer on sixteenths, meters, the waveform under its playhead, an XY pad, and a 100,000-row list flung to its end and rubber-banding back. |
| BREATHES | 106–110 | 198.8–208.2 | breakdown | Every part drops out of the frame; the dot keeps hopping, slow and low, as the camera closes in; it winds up on bar 110. |
| INDUSTRIES | 111–137 | 208.2–258.8 | the long riff | Bar 111: paper floods back from the dot. Bars 112–131: twenty industries, one a bar, each a machine of the same parts that springs up where the dot lands and does its one task. Bars 132–137: the camera pulls back over all twenty working at once. |
| RETURNS | 138–140 | 258.8–264.4 | the drop | Every part breaks into the 2,640 tiles, which settle into the field around the dot; each of its five small landings sends a ring of squashes out through the tiles. |
| DRAWS | 141–148 | 264.4–279.4 | half-time | The tiles stream onto the mark's trapezoid and ring as the dot runs the stroke like a plotter pen; the hub pops; the tiles fuse into solid strokes. |
| BRAND | 149–159 | 279.4–300 | the last riff, final hit at 298.15 | Bar 149: the dot lands in its place at the mark's foot. ELY NSH UI drops in letter by letter (bar 151), the URL types on (bar 153). The dot's hops shrink each bar; on the final hit it lands and stops. |

## SOUND

"Riptide" by Kevin MacLeod: two-guitar rock (guitar, bass, drum kit) at 128 BPM, edited by `tools/music.py`: bars 46–59 of the original (86.24–112.49 s) removed on the beat grid with a 20 ms equal-power crossfade, so the track's own ending lands at 298.15 s; mastered to −14 LUFS under a −2 dBTP ceiling (−1.6 dBTP after AAC). Music only: no effects, no voice. The credit, from the track's incompetech page, goes with every copy of the film, followed by "Edited: shortened and mastered.":

```
"Riptide" Kevin MacLeod (incompetech.com)
Licensed under Creative Commons: By Attribution 4.0 License
http://creativecommons.org/licenses/by/4.0/
```

## WORDS

Only `ELY NSH UI`, `ELYNSH.ELYDORA.COM` and `2640`. No taglines, labels, captions, chapter names, numbers that do not trace to the repo, or frame-time claims.

## BANNED

Footage, recordings, screenshots, atlases, images; cuts; shadows, gradients, glass, blur, glow, grain, vignettes, opacity fades; perspective, tilt, camera rotation, skew; frames around frames, nested cards, dividers, corner labels, HUD readouts; a second dot of the accent colour; anything static for more than one bar; the same act twice; text other than WORDS.

## QA

One frame per bar; every act's first and last frame (continuity: nothing jumps); the dot present in every frame; each landing's frame against its beat; `2640` legible; the six screens; each of the twenty palettes; the mark and lockup at 299 s. Sound: loudness −14 LUFS ± 1, true peak ≤ −1 dBTP after AAC, picture-to-sound offset within one frame at 0.02 s, 208.15 s and 298.15 s.

## BUILD

From the repo root: `python video/tools/assets.py palettes` and `fonts`; `python video/tools/music.py` (downloads the track into `video/assets/audio/`, not in git). Then from `video/`: `npm run check`, `npm run render -- --quality delivery --output renders/ely-nsh-ui.mp4`.

// The film's clock, chapters and shared helpers; every scene takes its time and colours from here.
(function () {
  const FPS = 60, BPM = 120, BEAT = 60 / BPM, BAR = 4 * BEAT, W = 1920, H = 1080;
  const CHAPTERS = [
    ["open", 0, 8], ["list", 8, 12], ["mark", 20, 8], ["projection", 28, 20], ["instruments", 48, 20],
    ["domains", 68, 20], ["themes", 88, 20], ["budget", 108, 16], ["targets", 124, 14], ["finale", 138, 12],
  ].map(([id, bar, bars]) => ({ id, bar, bars, start: bar * BAR, duration: bars * BAR }));
  const byId = Object.fromEntries(CHAPTERS.map((c) => [c.id, c]));
  const CUTOFF = [[28, 0], [30, 0.5], [36, 0.5], [38, 0.62], [44, 0.62], [46, 1], [48, 0.62], [56, 0.62], [60, 0.1], [64, 1], [68, 0.62]];
  const clamp = (x, a = 0, b = 1) => Math.min(b, Math.max(a, x));
  const ease = {
    enter: (x) => (x >= 1 ? 1 : 1 - Math.pow(2, -10 * x)),
    move: (x) => (x < 0.5 ? 4 * x * x * x : 1 - Math.pow(-2 * x + 2, 3) / 2),
    exit: (x) => x * x,
    camera: (x) => (x <= 0 ? 0 : x >= 1 ? 1 : x < 0.5 ? Math.pow(2, 20 * x - 10) / 2 : (2 - Math.pow(2, -20 * x + 10)) / 2),
  };
  const palette = (id, mode) => window.PALETTES.find((p) => p.id === id)[mode];
  const rng = (seed) => () => { seed = (seed + 0x6d2b79f5) | 0; let x = Math.imul(seed ^ (seed >>> 15), 1 | seed); x = (x + Math.imul(x ^ (x >>> 7), 61 | x)) ^ x; return ((x ^ (x >>> 14)) >>> 0) / 4294967296; };

  /** Calls draw(local, global) with chapter-local and film seconds on every seek; the runtime sends film time. */
  function onSeek(id, draw) {
    const start = byId[id].start;
    window.addEventListener("hf-seek", (e) => draw(e.detail.time - start, e.detail.time));
    draw(0, start);
  }

  /** The CUTOFF knob's value (0–1) at film time t: the knob on screen and the filter in the score both read it. */
  function cutoff(t) {
    const bar = t / BAR, k = CUTOFF.findIndex(([b]) => b > bar);
    if (k <= 0) return k === 0 ? CUTOFF[0][1] : CUTOFF[CUTOFF.length - 1][1];
    const [b0, v0] = CUTOFF[k - 1], [b1, v1] = CUTOFF[k];
    return v0 + (v1 - v0) * ease.move((bar - b0) / (b1 - b0));
  }

  window.FILM = {
    cutoff, knobAngle: (v) => (-135 + 270 * v) * Math.PI / 180,
    FPS, BPM, BEAT, BAR, W, H, CHAPTERS, ease, clamp, palette, rng, onSeek,
    EASE: { enter: "expo.out", move: "power3.inOut", exit: "power2.in", camera: "expo.inOut" },
    GRID: { margin: 96, gutter: 24, columns: 12, column: 122, baseline: 8 },
    chapter: (id) => byId[id],
    at: (bar, beat = 0) => bar * BAR + beat * BEAT,
    beats: (t) => t / BEAT,
    span: (t, a, b) => clamp((t - a) / (b - a)),
    frame: (t) => Math.round(t * FPS),
  };
})();

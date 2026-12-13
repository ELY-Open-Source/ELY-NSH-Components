// The film's score as data: what the site's groovebox plays in each of the 150 bars, and queries for the scenes that show it.
(function () {
  const STEPS = 16, BARS = 150, STEP = 0.125, BAR = 2;
  const SCALE = [0, 3, 5, 7, 10, 12, 15, 17], ROOT = 110;
  const ROWS = ["kick", "snare", "hat", "synth"];
  const WAVES = ["sine", "square", "saw"];
  // "x" full, "o" ghost (0.55), "." rest.
  const vel = (s) => [...s].map((c) => (c === "x" ? 1 : c === "o" ? 0.55 : 0));
  const SITE = { kick: "x...x...x...x...", snare: "....x.......x...", hat: "..x...x...x...x.", synth: "x..x..x.x.xx..x." };
  const SITE_PITCH = [0, 0, 0, 2, 0, 0, 4, 0, 3, 0, 1, 2, 0, 0, 5, 0];
  const NONE = "................", FOUR = "x...x...x...x...";
  const ARPS = [
    [0, 2, 3, 4, 5, 4, 3, 2, 0, 2, 3, 4, 6, 5, 4, 2],
    [0, 2, 4, 5, 7, 5, 4, 2, 1, 3, 4, 5, 6, 5, 3, 1],
    [3, 4, 5, 7, 5, 4, 3, 1, 0, 1, 3, 4, 5, 4, 3, 1],
    [0, 3, 5, 7, 6, 5, 3, 2, 0, 3, 5, 7, 7, 6, 5, 4],
  ];
  const RHYTHMS = ["x..x..x.x.xx..x.", "x.xx..x.x..x.xx.", "x..x.x..xx.x..x.", ".xx..x.xx..x.x.x"];
  const MOTIF = [0, 3, 5, 4, 2, 7];
  // The mix: each row's level against the site's voices, so the bed is not all kick on a phone speaker.
  const MIX = { kick: 0.6, snare: 1.1, hat: 1.3, synth: 1.6 };
  // The filter knob's value (0–1) where FILM.cutoff does not set it: [bar, value], eased like FILM's.
  const CURVE = [[0, 0.2], [8, 0.2], [19, 0.5], [24, 0.55], [26, 0.55], [28, 0], [68, 0.62], [88, 0.62], [90, 0.68], [108, 0.68], [110, 0.5], [124, 0.5], [125, 0.7], [138, 0.3], [142, 1], [143, 0.62], [148, 0.8], [150, 0.8]];
  // Master gain in dB: [bar, dB], each change eased over 12 frames from its bar line.
  const GAIN = [[0, -3], [64, 0], [68, -3]];

  function bar(n) {
    const b = { kick: NONE, snare: NONE, hat: NONE, synth: NONE, pitch: Array(STEPS).fill(0), oct: 0, len: 1, wave: "saw", reso: 4.1, mix: { kick: 1, snare: 1, hat: 1, synth: 1 } };
    const set = (o) => Object.assign(b, o);
    if (n < 8) set({ hat: n < 4 ? "xoooxoooxoooxooo" : "xoxoxoxoxoxoxoxo", mix: { kick: 1, snare: 1, hat: 2.4, synth: 1 } });
    else if (n < 20) set({ hat: "xoxoxoxoxoxoxoxo", synth: n < 14 ? "x.x.x.x.x.x.x.x." : n < 18 ? "xxxxxxxxxxxxxxxx" : FOUR, oct: -1, len: n < 14 ? 2 : 1, mix: { kick: 1, snare: 1, hat: 1, synth: 1.3 } });
    else if (n < 28) set({ kick: FOUR, hat: "ooxoooxoooxoooxo", synth: "x.x.x.x.x.x.x.x.", oct: -1, len: 2, pitch: [0, 0, 5, 0, 0, 0, 5, 0, 0, 0, 5, 0, 0, 0, 5, 0] });
    else if (n < 48) set({
      kick: FOUR, snare: n < 36 ? NONE : n === 47 ? "....x.......x.xx" : SITE.snare,
      hat: n < 36 ? "..x...x...x...x." : "o.x.o.x.o.x.o.xo", synth: "xxxxxxxxxxxxxxxx", pitch: ARPS[((n - 28) >> 2) % 4],
    });
    else if (n < 68) {
      const drop = n >= 64;
      set({ kick: SITE.kick, snare: SITE.snare, hat: SITE.hat, synth: SITE.synth, pitch: SITE_PITCH });
      if (n < 53) set({ kick: NONE, len: 2, mix: { kick: 1, snare: 1, hat: 1, synth: n < 51 ? 1.6 : 1.3 } });
      if (n < 52) set({ snare: NONE });
      if (n < 51) set({ hat: NONE });
      if (n >= 56 && n < 60) set({ hat: "o.x.o.x.o.x.o.xo" });
      if (n === 58 || n === 59) set({ synth: "x..x..x.x.xx.xx.", pitch: [0, 0, 0, 2, 0, 0, 4, 0, 3, 0, 1, 2, 0, 5, 7, 0] });
      if (n === 59) set({ snare: "....x.......x.xx" });
      if (n >= 60 && n < 64) set({ kick: NONE, snare: n === 62 ? FOUR : n === 63 ? "x.x.x.x.xxxxxxxx" : NONE, hat: n < 62 ? NONE : SITE.hat, len: 2, mix: { kick: 1, snare: 1, hat: 1, synth: 1.6 } });
      if (drop) set({ hat: "o.x.o.x.o.x.o.xo", synth: "x..x..x.x.xx..xx", pitch: [0, 0, 0, 2, 0, 0, 4, 0, 3, 0, 1, 2, 0, 0, 5, 7] });
    } else if (n < 88) {
      const i = n - 68;
      set({ kick: FOUR, snare: SITE.snare, hat: "oxxooxxooxxooxxo", synth: RHYTHMS[i % 4], pitch: ARPS[(i >> 2) % 4].map((d) => (d + (i % 3)) % 8) });
    } else if (n < 108) set({ kick: FOUR, snare: SITE.snare, hat: "o.x.o.x.o.x.o.xo", synth: "x.xx.xx.x.xx.xx.", pitch: ARPS[((n - 88) >> 2) % 4], wave: WAVES[(n - 88) % 3] });
    else if (n < 124) set({ kick: "x.........x.....", snare: "........x.......", hat: "x.o.x.o.x.o.x.o.", synth: "x.......x.....x.", pitch: [0, 0, 0, 0, 0, 0, 0, 0, n & 1 ? 3 : 2, 0, 0, 0, 0, 0, 1, 0], len: 4, wave: "square" });
    else if (n < 138) set({ kick: FOUR, snare: SITE.snare, hat: "xxxxxxxxxxxxxxxx", synth: "xxxxxxxxxxxxxxxx", pitch: Array.from({ length: STEPS }, (_, s) => MOTIF[((n - 124) * STEPS + s) % 6]), wave: "square" });
    else if (n < 142) set({
      kick: n < 140 ? FOUR : NONE, snare: [FOUR, "x.x.x.x.x.x.x.x.", "xxxxxxxxxxxxxxxx", "xxxxxxxxxxxxxxxx"][n - 138],
      hat: "xxxxxxxxxxxxxxxx", synth: "xxxxxxxxxxxxxxxx", pitch: Array.from({ length: STEPS }, (_, s) => Math.min(7, ((n - 138) * 2 + (s >> 3)))), oct: n < 140 ? 0 : 1,
      mix: { kick: 1, snare: n === 141 ? 1 : 0.7, hat: 1, synth: 1 },
    });
    else if (n === 142) set({ kick: SITE.kick, snare: "x...x.......x...", hat: SITE.hat, synth: "x...............", pitch: SITE_PITCH, len: 8 });
    else if (n < 148) set({ kick: SITE.kick, snare: SITE.snare, hat: SITE.hat, synth: SITE.synth, pitch: SITE_PITCH });
    else if (n === 148) set({ kick: "x...............", synth: "x...............", len: 16 });
    const level = Object.fromEntries(ROWS.map((r) => [r, b.mix[r] * MIX[r]]));
    return { n, wave: b.wave, oct: b.oct, len: b.len, reso: b.reso, pitch: b.pitch, level, kick: vel(b.kick), snare: vel(b.snare), hat: vel(b.hat), synth: vel(b.synth) };
  }
  const TABLE = Array.from({ length: BARS }, (_, n) => bar(n));

  const ease = (x) => (x < 0.5 ? 4 * x * x * x : 1 - Math.pow(-2 * x + 2, 3) / 2);
  function curve(points, at) {
    const k = points.findIndex(([b]) => b > at);
    if (k <= 0) return points[k === 0 ? 0 : points.length - 1][1];
    const [b0, v0] = points[k - 1], [b1, v1] = points[k];
    return v0 + (v1 - v0) * ease((at - b0) / (b1 - b0));
  }
  /** The CUTOFF knob's value 0–1 at film time t: FILM.cutoff for bars 28–67, the arrangement elsewhere. */
  function knob(t) {
    const at = t / BAR;
    return at >= 28 && at < 68 ? window.FILM.cutoff(t) : curve(CURVE, at);
  }
  /** Master gain in dB at film time t (the GAIN fader). */
  function gain(t) {
    const at = t / BAR;
    let k = GAIN.length - 1;
    while (k > 0 && GAIN[k][0] > at) k--;
    if (!k) return GAIN[0][1];
    const from = GAIN[k - 1][1], to = GAIN[k][1];
    return from + (to - from) * ease(Math.min(1, (t - GAIN[k][0] * BAR) / 0.2));
  }
  const at = (t) => {
    const index = Math.max(0, Math.floor(t / STEP + 1e-6));
    return { bar: Math.min(BARS - 1, Math.floor(index / STEPS)), step: index % STEPS, index, frac: t / STEP - index };
  };
  const freq = (degree, oct) => ROOT * Math.pow(2, (SCALE[degree] + 12 * oct) / 12);

  /** Every note of the film in time order: {t, row, vel, level, degree, oct, freq, wave, len} (len in seconds, level the mix gain). */
  function events() {
    const out = [];
    for (const b of TABLE) for (let s = 0; s < STEPS; s++) for (const row of ROWS) {
      const v = b[row][s];
      if (!v) continue;
      const e = { t: (b.n * STEPS + s) * STEP, row, vel: v, level: b.level[row] };
      if (row === "synth") Object.assign(e, { degree: b.pitch[s], oct: b.oct, freq: freq(b.pitch[s], b.oct), wave: b.wave, len: b.len * STEP });
      out.push(e);
    }
    return out;
  }
  /** The synth note sounding at t (started at or before t, its gate still open): {degree, oct, freq, wave, t, len} or null. */
  function note(t) {
    const p = at(t);
    for (let i = p.index; i >= Math.max(0, p.index - 16); i--) {
      const b = TABLE[Math.floor(i / STEPS)], s = i % STEPS;
      if (!b || !b.synth[s]) continue;
      const start = i * STEP, len = b.len * STEP;
      return t < start + len ? { degree: b.pitch[s], oct: b.oct, freq: freq(b.pitch[s], b.oct), wave: b.wave, t: start, len } : null;
    }
    return null;
  }

  window.SCORE = {
    STEPS, BARS, STEP, BAR, SCALE, ROOT, ROWS, WAVES,
    bar: (n) => TABLE[Math.max(0, Math.min(BARS - 1, n))],
    at,
    /** The bar playing at t with the step now sounding: {bar, step, ...pattern rows, pitch, wave}. */
    steps: (t) => { const p = at(t); return { ...TABLE[p.bar], bar: p.bar, step: p.step }; },
    /** Velocity (0–1) of `row` on the step sounding at t. */
    hit: (t, row) => { const p = at(t); return TABLE[p.bar][row][p.step]; },
    note,
    knob,
    /** The synth filter's cutoff in Hz at t (the site's CUTOFF map: 80 × 150^value). */
    cutoff: (t) => Math.round(80 * Math.pow(150, knob(t))),
    reso: (t) => TABLE[at(t).bar].reso,
    wave: (t) => TABLE[at(t).bar].wave,
    gain,
    events,
  };
})();

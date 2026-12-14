// Acts PLAYS and BREATHES (bars 86-110): on ink the screens fold into a bigger machine the dot plays (XY pad, four-track sequencer, waveform, meters, a 100,000-row list); then every part falls away and the dot winds up alone.
(function () {
  const F = window.FILM, PT = window.PARTS, S = F.shape, B = F.BEAT, at = F.at, SC = window.SCREENS_ACT;
  const FOLD = SC.FOLD, DROP = at(106), WIND = at(110), RISE = at(111), SIX = F.BAR / 16;
  const [MX, MY] = SC.LAST;
  const XY = { x: MX - 1100, y: MY, size: 640, reach: 260 };
  const SEQ = { x: MX + 64, y: MY - 220, pitch: 88, cell: 72 };
  const WAVE = { x: MX + 64, y: MY + 230, w: 1408, amp: 120, n: 128 };
  const METER = { x: MX + 900, y: MY - 20, pitch: 72, n: 6 };
  const LIST = { x: MX + 1560, y: MY, w: 360, h: 900, row: 50, rows: 100000 };
  const END = LIST.rows - LIST.h / LIST.row;
  const TRACK = { x: LIST.x + LIST.w / 2 - 36, top: LIST.y - LIST.h / 2 + 52, bottom: LIST.y + LIST.h / 2 - 52 };
  const BIRTH = { xy: FOLD, seq: FOLD + B / 2, wave: FOLD + B, meter: FOLD + 1.5 * B, list: FOLD + 2 * B };
  const range = (n) => [...Array(n).keys()];
  const seqX = (c) => SEQ.x + (c - 7.5) * SEQ.pitch, seqY = (r) => SEQ.y + (r - 1.5) * SEQ.pitch;
  const lit = new Set([0, 4, 8, 12, 18, 26, 34, 36, 38, 42, 44, 46]);
  const struck = new Map();
  const strike = (c, r, t) => { const k = r * 16 + c; if (!struck.has(k)) struck.set(k, []); struck.get(k).push(t); };

  // Bars 86-89 the dot is the XY pad's puck, springing to a new point on every beat.
  const PUCK = [[0, 0], [-0.6, -0.6], [0.6, -0.6], [0.6, 0.6], [-0.6, 0.6], [0, -0.85], [0.85, 0], [0, 0.85], [-0.85, 0], [-0.3, -0.3], [0.3, -0.3], [0.3, 0.3], [-0.3, 0.3], [0, 0], [0.7, -0.7], [-0.7, 0.7]];
  const PX = PUCK.map(([x], n) => [at(86, n), XY.x + XY.reach * x]), PY = PUCK.map(([, y], n) => [at(86, n), XY.y + XY.reach * y]);
  const puck = (t) => [F.steps(PX, t, "snap"), F.steps(PY, t, "snap")];
  F.hops([[at(85, 3), MX, MY], [FOLD, ...puck(FOLD)]], { squash: 0.5 });
  F.ride(FOLD, at(89, 3), (t) => { const [x, y] = puck(t); return { x, y }; });

  // Bars 90-95 and 102-105 it lands with the sequencer's playhead, adding a step on each beat.
  const ROWS = [0, 1, 0, 2, 0, 1, 3, 2];
  const seqHops = (bar, beats) => range(beats).map((n) => { const t = at(bar, n), c = (n * 4) % 16, r = ROWS[n % 8]; strike(c, r, t); return [t, seqX(c), seqY(r)]; });
  const first = seqHops(90, 24);
  F.hops([[at(89, 3), ...puck(at(89, 3))], ...first]);

  // Bars 96-99 it is the list's scroll thumb: a short drag, a fling to row 100,000 that rubber-bands, and a fling back.
  const GRAB = at(96), PULL = at(96, 2), FLING = at(97), BACK = at(99), TRAVEL = 1.2;
  function scroll(t) {
    if (t < PULL) return 0;
    if (t < FLING) return 4 * F.ease.inOut(F.span(t, PULL, FLING));
    if (t < BACK) return 4 + (END - 4) * (1 - Math.pow(1 - F.span(t, FLING, FLING + TRAVEL), 4));
    return END * Math.pow(1 - F.span(t, BACK, BACK + TRAVEL), 4);
  }
  // Past either end the rows run on and spring back: a damped sine from the moment the scroll stops.
  const rubber = (tau) => (tau <= 0 ? 0 : Math.exp(-4 * tau) * Math.sin(2 * Math.PI * 2.5 * tau));
  const band = (t) => 160 * (rubber(t - (FLING + TRAVEL)) - rubber(t - (BACK + TRAVEL)));
  const pulled = (t) => 60 * (t < BACK ? F.ease.inOut(F.span(t, PULL, FLING)) : 1 - F.ease.inOut(F.span(t, BACK, BACK + TRAVEL)));
  const thumbY = (t) => TRACK.top + pulled(t) + (TRACK.bottom - TRACK.top - pulled(t)) * F.clamp(scroll(t) / END);
  const lastSeq = first[first.length - 1];
  F.hops([lastSeq, [GRAB, TRACK.x, TRACK.top]]);
  F.ride(GRAB, at(99, 3), (t) => ({ x: TRACK.x, y: thumbY(t) }));
  F.land(FLING + TRAVEL, 0.45);
  F.land(BACK + TRAVEL, 0.45);

  // Bars 100-101 it hops along the meters' levels; bars 102-105 back on the sequencer.
  const meterTop = (k, t) => METER.y + 188 - 384 * level(k, t) - 36;
  const level = (k, t) => 0.15 + 0.8 * F.band(k + 1, t);
  const meters = range(8).map((n) => { const k = n < 6 ? n : 10 - n, t = at(100, n); return [t, METER.x + k * METER.pitch, meterTop(k, t)]; });
  const second = seqHops(102, 16);
  F.hops([[at(99, 3), TRACK.x, TRACK.top], ...meters, ...second]);

  // Bars 106-110: every part falls away; the dot floats low and slow as the camera closes in, then winds up for bar 111.
  const BX = seqX(7.5), BY = MY + 30;
  const lastHop = second[second.length - 1];
  F.hops([lastHop, [DROP, BX, BY]], { squash: 0.4 });
  F.hops([DROP, at(106, 2), at(107), at(107, 2), at(108), at(108, 2), at(109), at(109, 2)].map((t) => [t, BX, BY]), { gravity: 0.12, squash: 0.2 });
  F.hops([[at(109, 2), BX, BY], [WIND, BX, BY]], { gravity: 0.12, squash: 0 });
  F.ride(WIND, RISE, (t) => { const q = 0.5 * F.ease.inOut(F.span(t, WIND, RISE - B / 2)), sy = 1 - q; return { x: BX, y: BY + F.R * q, sx: 1 / sy, sy }; });

  F.move(at(85, 3), FOLD, XY.x, XY.y, 0.85);
  F.move(at(89, 3), at(90), SEQ.x, SEQ.y + 120, 0.68);
  F.move(at(95, 3), GRAB, LIST.x - 260, LIST.y, 0.8);
  F.move(at(99, 3), at(100), METER.x + 160, METER.y - 40, 0.8);
  F.move(at(101, 3), at(102), MX + 160, MY - 20, 0.5);
  F.move(DROP, RISE, BX, BY - 60, 2.6, F.ease.inOut);

  const pop = (t0, t) => F.spring(t - t0, "pop");
  const fall = (k, t) => (t < DROP ? 0 : 0.5 * F.GRAVITY * Math.pow(Math.max(0, t - DROP - k * B * 0.25), 2));
  function part(g, t, born, order, x, y, draw) {
    const k = pop(born, t), dy = fall(order, t);
    if (k <= 0 || dy > 3000) return;
    g.save();
    g.translate(0, dy);
    F.scaled(g, x, y, k, draw);
    g.restore();
  }
  function xy(g, t, P) {
    const h = XY.size / 2, [px, py] = t < at(89, 3) ? puck(t) : [XY.x, XY.y];
    S.frame(g, XY.x, XY.y, XY.size, XY.size, 4, P.ink);
    for (let i = 1; i < 8; i++) {
      const o = -h + (i * XY.size) / 8;
      S.line(g, XY.x + o, XY.y + h - 4, XY.x + o, XY.y + h - 24, 2, P.ink);
      S.line(g, XY.x - h + 4, XY.y + o, XY.x - h + 24, XY.y + o, 2, P.ink);
    }
    S.line(g, px, XY.y - h, px, XY.y + h, 2, P.dim);
    S.line(g, XY.x - h, py, XY.x + h, py, 2, P.dim);
    if (t < at(89, 3)) S.path(g, range(24).map((i) => puck(t - (i * 0.4) / 24)), 6, P.accent);
  }
  function seq(g, t, P) {
    const s = Math.floor((t - F.T0) / SIX), col = ((s % 16) + 16) % 16;
    S.box(g, seqX(col), SEQ.y, SEQ.pitch, 4 * SEQ.pitch + 8, P.muted);
    for (let r = 0; r < 4; r++) for (let c = 0; c < 16; c++) {
      const k = r * 16 + c, hits = struck.get(k), on = lit.has(k) || (hits && hits[0] <= t);
      const q = hits ? Math.max(0, hits.reduce((a, p) => a + (t >= p && t - p < 0.6 ? F.swing(t - p, "squash") : 0), 0)) : 0;
      const size = SEQ.cell * (1 - 0.15 * q) * (on && c === col ? 1.08 : 1);
      S.box(g, seqX(c), seqY(r), size, size, on ? P.ink : P.sheet, 6);
      if (!on) S.frame(g, seqX(c), seqY(r), size, size, 3, P.dim, 6);
    }
  }
  function wave(g, t, P) {
    const w = WAVE.w / WAVE.n, span = 2 * F.BAR, t0 = Math.floor((t - F.T0) / span) * span + F.T0, head = (t - t0) / span;
    for (let i = 0; i < WAVE.n; i++) {
      const ti = t0 + (i / WAVE.n) * span, h = Math.max(3, WAVE.amp * F.envelope(ti)), x = WAVE.x - WAVE.w / 2 + (i + 0.5) * w;
      S.box(g, x, WAVE.y, w - 4, 2 * h, i / WAVE.n < head ? P.ink : P.muted);
    }
    S.line(g, WAVE.x - WAVE.w / 2 + head * WAVE.w, WAVE.y - WAVE.amp - 20, WAVE.x - WAVE.w / 2 + head * WAVE.w, WAVE.y + WAVE.amp + 20, 4, P.ink);
  }
  function meterRow(g, t, P) {
    for (let k = 0; k < METER.n; k++) PT.meter(g, METER.x + k * METER.pitch, METER.y, 12, level(k, t), P, 48, P.ink);
  }
  function list(g, t, P) {
    const top = LIST.y - LIST.h / 2, s = scroll(t), off = band(t), first = Math.floor(s);
    S.frame(g, LIST.x, LIST.y, LIST.w, LIST.h, 4, P.ink, 16);
    g.save();
    g.beginPath();
    g.roundRect(LIST.x - LIST.w / 2, top, LIST.w, LIST.h, 16);
    g.clip();
    for (let i = -1; i < LIST.h / LIST.row + 1; i++) {
      const n = first + i, y = top + (i - (s - first) + 0.5) * LIST.row - off;
      if (n < 0 || n >= LIST.rows) continue;
      const a = ((n * 2654435761) >>> 0) % 1000 / 1000;
      S.box(g, LIST.x - LIST.w / 2 + 40, y, 28, 14, P.ink, 3);
      S.box(g, LIST.x - LIST.w / 2 + 70 + (130 + 90 * a) / 2, y, 130 + 90 * a, 14, P.muted, 3);
    }
    g.restore();
    S.line(g, TRACK.x, TRACK.top, TRACK.x, TRACK.bottom, 4, P.muted);
  }

  F.act(FOLD, RISE + B, (g, t, P) => {
    part(g, t, BIRTH.xy, 0, XY.x, XY.y, () => xy(g, t, P));
    part(g, t, BIRTH.seq, 1, SEQ.x, SEQ.y, () => seq(g, t, P));
    part(g, t, BIRTH.wave, 2, WAVE.x, WAVE.y, () => wave(g, t, P));
    part(g, t, BIRTH.meter, 3, METER.x + 180, METER.y, () => meterRow(g, t, P));
    part(g, t, BIRTH.list, 4, LIST.x, LIST.y, () => list(g, t, P));
  });

  F.flood(RISE, BX, BY, F.palette("orthographic", "light"), B);
  window.PLAYS = { RISE, HERE: [BX, BY] };
})();

// Acts BEAT, BECOMES and LINES UP (bars 0-19): the dot hops on the beat, becomes twelve base controls one a bar, and the twelve line up into a block.
(function () {
  const F = window.FILM, PT = window.PARTS, B = F.BEAT, at = F.at, R = F.R;
  const PITCH = 720, CAM_Y = -110, CAM_S = 1.3, BLOCK = { x: 3960, y: -120, dx: 720, dy: 520 };
  const TOUR = at(16), SLAM = at(20);
  const near = (times, t, kind) => times.reduce((q, p) => q + (t >= p && t - p < 0.6 ? F.swing(t - p, kind) : 0), 0);
  const slot = (i) => [BLOCK.x + ((i % 4) - 1.5) * BLOCK.dx, BLOCK.y + (Math.floor(i / 4) - 1) * BLOCK.dy];
  const gather = (i) => at(15) + (i * B) / 4;

  const C = [];
  const add = (c) => { c.i = C.length; c.A = at(2 + c.i); c.x0 = PITCH * c.i; c.y0 = c.y0 || 0; C.push(c); c.init(); return c; };
  /** A control the dot drives along path(t) from its landing for three beats. */
  const rides = (c) => {
    c.enter = c.path(c.A);
    c.exit = c.path(c.A + 3 * B);
    c.play = () => F.ride(c.A, c.A + 3 * B, (t) => { const [x, y] = c.path(t); return Object.assign({ x, y }, c.shape ? c.shape(t) : {}); });
  };
  /** A control the dot hops across: marks are [t, x, y] in its row place. */
  const hopsOn = (c) => {
    c.enter = c.marks[0].slice(1);
    c.exit = c.marks[c.marks.length - 1].slice(1);
    c.play = () => F.hops(c.marks);
  };

  const cell = (x0, k) => x0 + (k - 1.5) * 128, tab = (x0, k) => x0 + (k - 1.5) * 160, star = (x0, k) => x0 + (k - 2) * 112, bar = (x0, k) => x0 + (k - 2.5) * 96;
  const level = (t) => 0.2 + 0.75 * F.band(1, t);
  const onMeter = (t) => 160 - 384 * level(t);
  const heights = (t) => [0, 1, 2, 3, 4, 5].map((k) => 72 + 280 * F.band(k, t));
  const onBar = (t, k) => 160 - heights(t)[k] - R - 2;
  const KR = 120, KP = 72;

  add({ // Button 0001: pressed by each landing on its top.
    y0: 96,
    init() { this.presses = [0, 1, 2, 3].map((k) => this.A + k * B); this.marks = this.presses.map((p) => [p, this.x0, 0]); hopsOn(this); },
    touchAt: () => [0, -96],
    touch(t) { this.presses.push(t); },
    draw(g, x, y, t, P) {
      const h = 128 * (1 - 0.14 * Math.max(0, near(this.presses, t, "squash")));
      PT.button(g, x, y + (128 - h) / 2, 320, h, this.presses.some((p) => t >= p && t - p < 0.16), P);
    },
  });
  add({ // Switch 0043: the dot is its thumb.
    init() { const A = this.A; this.keys = [[A, 0], [A + B, 1], [A + 2 * B, 0], [A + 2.5 * B, 1]]; this.path = (t) => [this.x0 - 64 + 128 * F.steps(this.keys, t), 0]; rides(this); },
    touchAt: () => [64, 0],
    touch(t) { this.keys.push([t, 0]); },
    draw(g, x, y, t, P, driven) { PT.toggle(g, x, y, 256, 128, F.steps(this.keys, t), P, driven ? null : P.ink); },
  });
  add({ // Checkbox 0041: the dot squares into its fill while the check draws over it.
    init() {
      const A = this.A;
      this.m0 = A + 0.5 * B; this.m1 = A + 2.5 * B; this.off = Infinity;
      this.morph = (t) => F.spring(t - this.m0, "snap") - F.spring(t - this.m1, "snap");
      this.path = () => [this.x0, 0];
      this.shape = (t) => { const m = this.morph(t); return { r: R + 12 * m, round: 1 - 0.82 * m }; };
      rides(this);
    },
    touchAt: () => [0, 0],
    touch(t) { this.off = t; },
    draw(g, x, y, t, P) {
      PT.checkbox(g, x, y, 128, false, P);
      const k = t >= this.m1 ? 1 - F.spring(t - this.off, "snap") : 0;
      if (k > 0) { F.shape.box(g, x, y, 88 * k, 88 * k, P.ink, 8 * k); PT.check(g, x, y, 88 * k, P.sheet, 1); }
    },
    over(g, t, P) { if (t >= this.A + B && t < this.m1) PT.check(g, this.x0, 0, 88, P.sheet, F.ease.out(F.span(t, this.A + B, this.A + 1.5 * B))); },
  });
  add({ // Slider 0051: the dot is its thumb.
    init() { const A = this.A; this.keys = [[A, 0], [A + B, 0.35], [A + 2 * B, 0.7], [A + 2.5 * B, 1]]; this.path = (t) => [this.x0 - 240 + 480 * F.steps(this.keys, t), 0]; rides(this); },
    touchAt: () => [240, 0],
    touch(t) { this.keys.push([t, 0.25]); },
    draw(g, x, y, t, P, driven) { PT.slider(g, x, y, 480, F.clamp(F.steps(this.keys, t), 0, 1.2), P, driven ? null : P.ink, driven ? P.accent : P.ink); },
  });
  add({ // Knob 0301: the dot is its pointer.
    init() {
      const A = this.A;
      this.keys = [[A, 0], [A + B, 0.4], [A + 2 * B, 0.75], [A + 2.5 * B, 1]];
      this.path = (t) => { const a = PT.knobAngle(F.steps(this.keys, t)); return [this.x0 + KP * Math.cos(a), KP * Math.sin(a)]; };
      rides(this);
    },
    touchAt: () => { const a = PT.knobAngle(1); return [KP * Math.cos(a), KP * Math.sin(a)]; },
    touch(t) { this.keys.push([t, 0.15]); },
    draw(g, x, y, t, P, driven) { PT.knob(g, x, y, KR, F.steps(this.keys, t), P, driven ? null : P.ink, driven ? P.accent : P.ink); },
  });
  add({ // SegmentedControl 0033: the dot selects the cell it lands in.
    init() { const A = this.A; this.sel = [[A, 0], [A + B, 1], [A + 1.5 * B, 2], [A + 2 * B, 3], [A + 2.5 * B, 3], [A + 3 * B, 3]]; this.marks = this.sel.map(([p, k]) => [p, cell(this.x0, k), 0]); hopsOn(this); },
    touchAt: () => [cell(0, 0), 0],
    touch(t) { this.sel.push([t, 0]); },
    draw(g, x, y, t, P, driven) { let s = -1; for (const [p, k] of this.sel) if (p <= t) s = k; PT.segmented(g, x, y, 128, 4, s, P, driven ? null : P.sheet); },
  });
  add({ // Fader 0305: the dot is its cap.
    init() { const A = this.A; this.keys = [[A, 0], [A + B, 0.45], [A + 2 * B, 0.8], [A + 2.5 * B, 1]]; this.path = (t) => [this.x0, 200 - 400 * F.steps(this.keys, t)]; rides(this); },
    touchAt: () => [0, -200],
    touch(t) { this.keys.push([t, 0.35]); },
    draw(g, x, y, t, P, driven) { PT.fader(g, x, y, 400, F.steps(this.keys, t), P, driven ? null : P.ink, driven ? P.accent : P.ink); },
  });
  add({ // VuMeter 0320: the dot rides the track's level.
    init() { this.path = (t) => [this.x0, onMeter(t)]; rides(this); },
    touchAt: (t) => [0, onMeter(t)],
    touch() {},
    draw(g, x, y, t, P, driven) { PT.meter(g, x, y, 12, level(t), P, 56, driven ? P.accent : P.ink); },
  });
  add({ // ProgressRing 0078: the dot is the progress head.
    init() {
      const A = this.A;
      this.keys = [[A, 0], [A + B, 0.25], [A + 1.5 * B, 0.5], [A + 2 * B, 0.75], [A + 2.5 * B, 1]];
      this.path = (t) => { const a = -Math.PI / 2 + 2 * Math.PI * F.steps(this.keys, t); return [this.x0 + 120 * Math.cos(a), 120 * Math.sin(a)]; };
      rides(this);
    },
    touchAt: () => [0, -120],
    touch(t) { this.keys.push([t, 0], [t + B, 0.5], [t + 2 * B, 1]); },
    draw(g, x, y, t, P, driven) { PT.progress(g, x, y, 120, F.clamp(F.steps(this.keys, t), 0, 1), P, 16, driven ? P.accent : P.ink); },
  });
  add({ // Tabs 0166: the dot hops along the labels and the indicator follows.
    init() { const A = this.A; this.sel = [[A, 0], [A + B, 1], [A + 2 * B, 2], [A + 2.5 * B, 3], [A + 3 * B, 3]]; this.marks = this.sel.map(([p, k]) => [p, tab(this.x0, k), -40]); hopsOn(this); },
    touchAt: () => [tab(0, 1), -40],
    touch(t) { this.sel.push([t, 1]); },
    draw(g, x, y, t, P, driven) { PT.tabs(g, x, y, 4, 160, F.steps(this.sel, t), P, driven ? P.accent : P.ink); },
  });
  add({ // Rating 0054: each ring the dot lands in fills.
    init() {
      const A = this.A;
      this.sel = [[A, 0], [A + 0.5 * B, 1], [A + B, 2], [A + 1.5 * B, 3], [A + 2 * B, 4], [A + 2.5 * B, 4], [A + 3 * B, 4]];
      this.marks = this.sel.map(([p, k]) => [p, star(this.x0, k), 0]);
      this.cut = Infinity;
      hopsOn(this);
    },
    touchAt: () => [star(0, 2), 0],
    touch(t) { this.cut = t; },
    draw(g, x, y, t, P) { PT.rating(g, x, y, 5, 112, [0, 1, 2, 3, 4].map((k) => this.sel.some(([p, j]) => j === k && p <= t) && !(t >= this.cut && k > 2)), P); },
  });
  add({ // BarChart 0213: the dot hops along the tops of bars that read the track.
    init() { const A = this.A; this.marks = [0, 1, 2, 3, 4, 5, 5].map((k, n) => { const p = A + (Math.min(n, 5) / 2 + (n > 5 ? 0.5 : 0)) * B; return [p, bar(this.x0, k), onBar(p, k)]; }); hopsOn(this); },
    touchAt: (t) => [bar(0, 2), onBar(t, 2)],
    touch() {},
    draw(g, x, y, t, P) { PT.bars(g, x, y + 160, heights(t), 96, P); },
  });

  function centre(c, t) {
    const [sx, sy] = slot(c.i), u = F.spring(t - gather(c.i), "settle");
    let x = F.lerp(c.x0, sx, u), y = F.lerp(c.y0, sy, u);
    if (t >= SLAM) {
      const k = F.ease.out(F.span(t, SLAM, SLAM + B)), dx = sx - BLOCK.x, dy = sy - BLOCK.y, d = Math.hypot(dx, dy) || 1;
      x += (dx / d) * 2400 * k;
      y += (dy / d) * 2400 * k;
    }
    return [x, y];
  }
  const size = (c, t) => F.spring(t - c.A, "pop") * (t >= SLAM ? Math.pow(1 - F.span(t, SLAM, SLAM + B), 2) : 1);

  // The dot: eight beats in place, then a bar in each control, a leap on each fourth beat.
  F.setHome({ x: 0, y: 0, s: 1.6 });
  F.ride(0, F.T0, () => ({ x: 0, y: 0 }));
  F.land(F.T0, 0.45);
  F.hops([0, 1, 2, 3, 4, 5, 6, 7].map((k) => [at(0, k), 0, 0]).concat([[C[0].A, ...C[0].enter]]));
  C.forEach((c, i) => {
    c.play();
    if (C[i + 1]) F.hops([[c.A + 3 * B, ...c.exit], [C[i + 1].A, ...C[i + 1].enter]]);
  });

  // Bar 14 the camera pulls back over the row; bar 15 the dot arcs to the middle as the twelve gather into a block; bars 16-18 it touches each in turn.
  const SIDE = [8480, 128], last = C[11];
  F.hops([[last.A + 3 * B, ...last.exit], [at(14), ...SIDE], [at(14, 1), ...SIDE], [at(14, 2), ...SIDE], [at(14, 3), ...SIDE], [at(15), ...SIDE], [at(15, 2), BLOCK.x, BLOCK.y]]);
  const stops = [0, 1, 2, 3, 7, 6, 5, 4, 8, 9, 10, 11].map((i, k) => {
    const c = C[i], t = TOUR + k * B, [sx, sy] = slot(i), [dx, dy] = c.touchAt(t);
    c.touch(t);
    return [t, sx + dx, sy + dy];
  });
  const [ex, ey] = slot(11), stay = [at(19), ex + bar(0, 2), ey + onBar(at(19), 2)];
  F.hops([[at(15, 2), BLOCK.x, BLOCK.y], ...stops, stay]);

  // Bar 19 the track stops: the dot leaps a whole bar and the camera rises and falls with it.
  F.hops([stay, [SLAM, BLOCK.x, BLOCK.y]], { squash: 0.55 });
  const apex = (stay[2] + BLOCK.y) / 2 - (F.GRAVITY * F.BAR * F.BAR) / 8;

  F.move(F.T0, C[0].A, 0, CAM_Y, CAM_S, F.ease.inOut);
  C.forEach((c, i) => { if (i) F.move(c.A - B, c.A, c.x0, CAM_Y, CAM_S); });
  F.move(at(14), at(15), 4240, -600, 0.2);
  F.move(at(15, 2), TOUR, BLOCK.x, BLOCK.y + 40, 0.5);
  F.move(at(19), at(19, 2), BLOCK.x, apex + 400, 0.5, (u) => 1 - (1 - u) * (1 - u));
  F.move(at(19, 2), SLAM, BLOCK.x, BLOCK.y + 40, 0.5, (u) => u * u);

  F.act(0, SLAM + B, (g, t, P) => {
    for (const c of C) {
      const k = size(c, t);
      if (k <= 0) continue;
      const [x, y] = centre(c, t);
      F.scaled(g, x, y, k, () => c.draw(g, x, y, t, P, t >= c.A && t < c.A + 3 * B));
    }
  }, (g, t, P) => { for (const c of C) if (c.over) c.over(g, t, P); });

  window.CONTROLS = { BLOCK, SLAM };
})();

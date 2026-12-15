// The film's clock on the track's beat grid, its springs, the dot, the camera, palette floods and flat drawing helpers.
(function () {
  const M = window.MUSIC, W = 1920, H = 1080, FPS = 60, DURATION = (window.FILM_CONFIG && window.FILM_CONFIG.duration) || 300;
  // The picture's beat sits half a frame before each attack, so a landing shows on the frame nearest its sound.
  const T0 = M.t0 + M.attack - 0.5 / FPS, BAR = M.bar, BEAT = BAR / 4;
  const R = 32, GRAVITY = (8 * 240) / (BEAT * BEAT);
  const at = (bar, beat = 0) => T0 + bar * BAR + beat * BEAT;
  const clamp = (x, a = 0, b = 1) => Math.min(b, Math.max(a, x));
  const lerp = (a, b, u) => a + (b - a) * u;
  const span = (t, a, b) => clamp((t - a) / (b - a));
  const ease = {
    inOut: (x) => (x < 0.5 ? 4 * x * x * x : 1 - Math.pow(-2 * x + 2, 3) / 2),
    out: (x) => 1 - Math.pow(1 - x, 3),
    in: (x) => x * x * x,
    camera: (x) => (x < 0.5 ? 16 * Math.pow(x, 5) : 1 - Math.pow(-2 * x + 2, 5) / 2),
  };
  const SPRINGS = { pop: [0.4, 3.4], snap: [0.5, 4], squash: [0.3, 5], slam: [0.25, 2.5], settle: [0.65, 3] };

  /** A damped spring's step response tau seconds after the step: 0 to 1, overshooting. */
  function spring(tau, kind = "snap") {
    if (tau <= 0) return 0;
    const [z, hz] = SPRINGS[kind], w = 2 * Math.PI * hz, wd = w * Math.sqrt(1 - z * z), d = Math.exp(-z * w * tau);
    return d === 0 ? 1 : 1 - d * (Math.cos(wd * tau) + ((z * w) / wd) * Math.sin(wd * tau));
  }
  /** A spring released from 1 at tau = 0: decays through 0 and back. */
  function swing(tau, kind = "squash") {
    if (tau < 0) return 0;
    const [z, hz] = SPRINGS[kind], w = 2 * Math.PI * hz, wd = w * Math.sqrt(1 - z * z), d = Math.exp(-z * w * tau);
    return d === 0 ? 0 : d * Math.cos(wd * tau);
  }
  /** A value that springs to each key's value from its time; keys are [[t, v], ...] by time, the first value held before. */
  function steps(keys, t, kind = "snap") {
    let v = keys[0][1];
    for (let i = 1; i < keys.length && keys[i][0] <= t; i++) v += (keys[i][1] - keys[i - 1][1]) * spring(t - keys[i][0], kind);
    return v;
  }
  /** The track's energy in band b (0-7), springing to each beat's value. */
  function band(b, t, kind = "snap") {
    const k = Math.floor((t - T0) / BEAT), at0 = (i) => T0 + i * BEAT, e = (i) => M.bands[clamp(i, 0, M.beats - 1)][b];
    let v = e(k - 6);
    for (let i = k - 5; i <= k; i++) v += (e(i) - e(i - 1)) * spring(t - at0(i), kind);
    return v;
  }
  /** The track's envelope (0-1) at film time t. */
  const envelope = (t) => M.env[clamp(Math.floor(t * M.envRate), 0, M.env.length - 1)];

  const PALETTES = Object.fromEntries(window.PALETTES.map((p) => [p.id, p]));
  /** A palette's colours; value is what readouts fill with: ink, or the accent once the palettes start to flood. */
  const palette = (id, mode, value = "ink") => {
    const p = PALETTES[id][mode];
    return { id, mode, ground: p.background, ink: p.foreground, sheet: p.card, muted: p.muted, dim: p["muted-foreground"], accent: p.accent, value: value === "accent" ? p.accent : p.foreground };
  };

  // The dot: segments in time order, each giving its pose; a hop's landing squashes it.
  const segments = [];
  const landings = [];
  /** Adds hops between landings [[t, x, y], ...]: parabolas under one gravity, each landing squashing the dot; r(t) sets its radius. */
  function hops(list, { squash = 0.35, gravity = 1, r = () => R } = {}) {
    for (let i = 0; i + 1 < list.length; i++) {
      const [t0, x0, y0] = list[i], [t1, x1, y1] = list[i + 1], d = t1 - t0, g = GRAVITY * gravity;
      segments.push({ t0, t1, pose: (t) => {
        const u = (t - t0) / d, vy = (y1 - y0) / d - (g * d) / 2 + g * (t - t0), vx = (x1 - x0) / d;
        const speed = Math.hypot(vx, vy), s = 1 + Math.min(0.15, speed * 0.000075);
        return { x: lerp(x0, x1, u), y: y0 + (y1 - y0) * u - ((g * d * d) / 2) * u * (1 - u), sx: 1 / s, sy: s, a: Math.atan2(vy, vx) - Math.PI / 2, r: r(t) };
      } });
      if (squash) landings.push([t1, squash]);
    }
  }
  /** Adds a segment where the dot follows pose(t) from t0 to t1. */
  const ride = (t0, t1, pose) => segments.push({ t0, t1, pose });
  /** Marks a landing at t that squashes the dot by amount. */
  const land = (t, amount = 0.35) => landings.push([t, amount]);

  function dot(t) {
    let seg = segments[0];
    for (const s of segments) { if (s.t0 <= t) seg = s; else break; }
    const p = Object.assign({ sx: 1, sy: 1, a: 0, r: R, round: 1 }, seg.pose(Math.min(t, seg.t1)));
    if (t >= seg.t1) Object.assign(p, { sx: 1, sy: 1, a: 0 });
    let q = 0;
    for (const [tl, amount] of landings) if (tl <= t && t - tl < 0.6) q += amount * swing(t - tl);
    if (q !== 0) {
      const sy = 1 - q;
      p.y += p.r * (1 - sy);
      p.sx = 1 / sy;
      p.sy = sy;
      p.a = 0;
    }
    return p;
  }
  function drawDot(g, p, colour) {
    g.save();
    g.translate(p.x, p.y);
    g.rotate(p.a);
    g.fillStyle = colour;
    g.beginPath();
    if (p.round >= 0.999) g.ellipse(0, 0, p.r * p.sx, p.r * p.sy, 0, 0, Math.PI * 2);
    else {
      const w = 2 * p.r * p.sx, h = 2 * p.r * p.sy;
      g.roundRect(-w / 2, -h / 2, w, h, (p.round * Math.min(w, h)) / 2);
    }
    g.fill();
    g.restore();
  }

  // The camera: moves in time order, each from where the last left it to {x, y, s}.
  const moves = [];
  let home = { x: 0, y: 0, s: 1 };
  /** Moves the camera to (x, y) at scale s between t0 and t1. */
  const move = (t0, t1, x, y, s, curve = ease.camera) => moves.push({ t0, t1, x, y, s, curve });
  function camera(t) {
    let c = home;
    for (const m of moves) {
      if (t >= m.t1) { c = m; continue; }
      if (t > m.t0) {
        const u = m.curve((t - m.t0) / (m.t1 - m.t0));
        return { x: lerp(c.x, m.x, u), y: lerp(c.y, m.y, u), s: Math.exp(lerp(Math.log(c.s), Math.log(m.s), u)) };
      }
      break;
    }
    return { x: c.x, y: c.y, s: c.s };
  }

  // Floods: from t, a disc of the next palette grows from a world point past the frame's corners.
  const floods = [];
  let first = palette("orthographic", "light");
  /** Floods the frame with palette to, from world (x, y), starting at t and covering it in dur seconds. */
  const flood = (t, x, y, to, dur = BEAT) => floods.push({ t, x, y, to, dur });
  function ground(t, cam) {
    let from = first;
    for (const f of floods) {
      if (t >= f.t + f.dur) { from = f.to; continue; }
      if (t >= f.t) {
        const sx = W / 2 + (f.x - cam.x) * cam.s, sy = H / 2 + (f.y - cam.y) * cam.s;
        const far = Math.max(...[[0, 0], [W, 0], [0, H], [W, H]].map(([x, y]) => Math.hypot(x - sx, y - sy)));
        return { from, to: f.to, sx, sy, r: (far + 8) * ease.out((t - f.t) / f.dur) };
      }
      break;
    }
    return { from, r: 0 };
  }

  const acts = [];
  /** Registers an act drawn while t0 <= t < t1: draw behind the dot, over in front of it. */
  const act = (t0, t1, draw, over = null) => acts.push({ t0, t1, draw, over });

  function paint(g, t, cam, P) {
    g.setTransform(1, 0, 0, 1, 0, 0);
    g.fillStyle = P.ground;
    g.fillRect(0, 0, W, H);
    g.setTransform(cam.s, 0, 0, cam.s, W / 2 - cam.x * cam.s, H / 2 - cam.y * cam.s);
    const live = acts.filter((a) => t >= a.t0 && t < a.t1);
    for (const a of live) a.draw(g, t, P, cam);
    drawDot(g, dot(t), P.accent);
    for (const a of live) if (a.over) a.over(g, t, P, cam);
  }
  function render(g, t) {
    const cam = camera(t), f = ground(t, cam);
    paint(g, t, cam, f.from);
    if (f.r > 0) {
      g.save();
      g.setTransform(1, 0, 0, 1, 0, 0);
      g.beginPath();
      g.arc(f.sx, f.sy, f.r, 0, Math.PI * 2);
      g.clip();
      paint(g, t, cam, f.to);
      g.restore();
    }
  }

  // Flat drawing in world units.
  const shape = {
    circle(g, x, y, r, fill) { g.fillStyle = fill; g.beginPath(); g.arc(x, y, Math.max(0, r), 0, Math.PI * 2); g.fill(); },
    ring(g, x, y, r, w, stroke) { g.strokeStyle = stroke; g.lineWidth = w; g.beginPath(); g.arc(x, y, Math.max(0, r), 0, Math.PI * 2); g.stroke(); },
    arc(g, x, y, r, a0, a1, w, stroke, cap = "butt") { g.strokeStyle = stroke; g.lineWidth = w; g.lineCap = cap; g.beginPath(); g.arc(x, y, r, a0, a1); g.stroke(); g.lineCap = "butt"; },
    box(g, cx, cy, w, h, fill, rad = 0) { g.fillStyle = fill; g.beginPath(); g.roundRect(cx - w / 2, cy - h / 2, w, h, Math.min(rad, w / 2, h / 2)); g.fill(); },
    frame(g, cx, cy, w, h, lw, stroke, rad = 0) { g.strokeStyle = stroke; g.lineWidth = lw; g.beginPath(); g.roundRect(cx - w / 2, cy - h / 2, w, h, Math.min(rad, w / 2, h / 2)); g.stroke(); },
    line(g, x1, y1, x2, y2, w, stroke, cap = "butt") { g.strokeStyle = stroke; g.lineWidth = w; g.lineCap = cap; g.beginPath(); g.moveTo(x1, y1); g.lineTo(x2, y2); g.stroke(); g.lineCap = "butt"; },
    path(g, pts, w, stroke, { closed = false, cap = "round", join = "round", fill = null } = {}) {
      g.beginPath();
      pts.forEach(([x, y], i) => (i ? g.lineTo(x, y) : g.moveTo(x, y)));
      if (closed) g.closePath();
      if (fill) { g.fillStyle = fill; g.fill(); }
      if (w > 0) { g.strokeStyle = stroke; g.lineWidth = w; g.lineCap = cap; g.lineJoin = join; g.stroke(); }
    },
  };
  /** Draws f in a frame scaled by k about (x, y). */
  function scaled(g, x, y, k, f) {
    if (k <= 0) return;
    g.save();
    g.translate(x, y);
    g.scale(k, k);
    g.translate(-x, -y);
    f();
    g.restore();
  }

  /** Draws the film on canvas at every seek; resolves once the fonts are in. */
  function start(canvas, fonts) {
    const g = canvas.getContext("2d");
    for (const list of [segments, moves]) list.sort((a, b) => a.t0 - b.t0);
    landings.sort((a, b) => a[0] - b[0]);
    floods.sort((a, b) => a.t - b.t);
    let last = 0;
    const paintAt = (t) => { last = t; render(g, Math.min(DURATION - 1e-6, Math.max(0, t))); };
    window.addEventListener("hf-seek", (e) => paintAt(e.detail.time));
    paintAt(0);
    return Promise.all(fonts.map((f) => document.fonts.load(f))).then(() => paintAt(last));
  }

  window.FILM = {
    W, H, FPS, DURATION, T0, BAR, BEAT, R, GRAVITY, at, clamp, lerp, span, ease, spring, swing, steps, band, envelope,
    palette, hops, ride, land, dot, move, camera, flood, act, shape, scaled, start,
    setHome: (c) => { home = c; },
    setFirst: (p) => { first = p; },
  };
})();

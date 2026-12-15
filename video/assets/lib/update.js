// The v0.2 update film (60 s, 32 bars; UPDATE.md): one vermilion dot on paper. BEAT 0-1; FIELD 2-7: the 360 base tiles, the 2,280 restored domain tiles, 2640; CRATES 8-11: the field packs into 22 crates; COPY 12-19: the finance crate opens into AlgoOrderPanel, its copy switches English and Chinese, and it narrows to a phone; PUBLISH 20-26: on ink the dot publishes the 22 crates; BRAND 27-31: the mark, ELY NSH UI and v0.2.1.
(function () {
  const F = window.FILM, S = F.shape, PT = window.PARTS, MK = window.MARK, B = F.BEAT, at = F.at, R = F.R;
  const PAPER = F.palette("orthographic", "light"), INK = F.palette("orthographic", "dark");
  const near = (times, t, kind = "squash") => times.reduce((q, p) => q + (t >= p && t - p < 0.6 ? F.swing(t - p, kind) : 0), 0);
  const font = (size, weight = 600, family = "Inter") => `${weight} ${size}px "${family}", "Plex SC"`;
  /** Text at (x, y) on its middle line; align 0 left, 0.5 centre, 1 right; squashed vertically by sy about its middle. */
  function text(g, str, x, y, size, colour, { weight = 600, family = "Inter", align = 0, sy = 1, sx = 1 } = {}) {
    if (sy <= 0.01 || sx <= 0.01) return 0;
    g.font = font(size, weight, family);
    const w = g.measureText(str).width;
    g.save();
    g.translate(x - w * align, y);
    g.scale(sx, sy);
    g.fillStyle = colour;
    g.textBaseline = "middle";
    g.textAlign = "left";
    g.fillText(str, 0, 0);
    g.restore();
    return w;
  }
  const measure = (g, str, size, weight = 600, family = "Inter") => { g.font = font(size, weight, family); return g.measureText(str).width; };

  // ---------------------------------------------------------------- BEAT (bars 0-1)
  F.setHome({ x: 0, y: 0, s: 1.6 });
  F.setFirst(PAPER);
  F.ride(0, F.T0, () => ({ x: 0, y: 0 }));
  F.land(F.T0, 0.45);
  F.hops([0, 1, 2, 3, 4, 5, 6, 7].map((k) => [at(0, k), 0, 0]).concat([[at(2), 0, 0]]));
  F.land(at(2), 0.2);

  // ---------------------------------------------------------------- FIELD (bars 2-7)
  const COLS = 66, ROWS = 40, PITCH = 64, TILE = 48, HC = 33, HR = 20, N = COLS * ROWS, FLIP = 0.12;
  const cx = (c) => (c - HC) * PITCH, cy = (r) => (r - HR) * PITCH;
  const inBlock = (c, r) => c >= 21 && c <= 44 && r >= 13 && r <= 27;
  const kind = (c, r) => (c * 7 + r * 13 + ((c * r) % 5)) % 12;
  const NUMERAL = window.DOTS.compose("2640", COLS, ROWS).cells;
  const FILL = at(4), SLAM = at(8);
  const born = new Float64Array(N), flips = new Float64Array(N).fill(Infinity), presses = new Map();
  for (let r = 0; r < ROWS; r++) for (let c = 0; c < COLS; c++) {
    const d = Math.hypot(c - HC, r - HR);
    born[r * COLS + c] = inBlock(c, r) ? at(2) + (d * B) / 10 : FILL + (Math.max(0, d - 7) * B) / 14;
  }
  const press = (c, r, t) => { const i = r * COLS + c; if (!presses.has(i)) presses.set(i, []); presses.get(i).push(t); };

  // The dot walks the 360, slams the 2,280 in, lands on each digit of 2640, and floats on its last digit.
  const WALK = [[36, 20], [39, 18], [39, 15], [36, 14], [33, 15], [30, 14], [27, 15]];
  const walk = [[at(2), 0, 0], ...WALK.map(([c, r], k) => { press(c, r, at(2, 1 + k)); return [at(2, 1 + k), cx(c), cy(r)]; })];
  F.hops(walk);
  F.hops([walk[walk.length - 1], [FILL, 0, 0]], { squash: 0.55 });
  const idle = [0, 1, 2, 3, 4, 5, 6, 7].map((k) => [at(4, k), 0, 0]);
  F.hops(idle, { gravity: 0.35, squash: 0.2 });
  const DIGITS = [0, 1, 2, 3].map((k) => [12.5 + 12 * k, 19.5]);
  const digit = (k) => [cx(DIGITS[k][0]), cy(DIGITS[k][1])];
  F.hops([[at(5, 3), 0, 0], ...[0, 1, 2, 3].map((k) => [at(6, k), ...digit(k)]), ...[1, 2, 3].map((k) => [at(6, 3 + k), ...digit(3)])]);
  DIGITS.forEach(([dc, dr], k) => {
    for (let r = 0; r < ROWS; r++) for (let c = 8 + 12 * k; c < 18 + 12 * k; c++) {
      if (NUMERAL[r * COLS + c]) flips[r * COLS + c] = at(6, k) + (Math.hypot(c - dc, r - dr) * B) / 28;
    }
  });
  F.hops([[at(7, 2), ...digit(3)], [SLAM, 0, 0]], { squash: 0.55 });

  F.move(at(1, 2), at(2), 0, 0, 0.92);
  F.move(at(3, 2), FILL, -32, -32, 0.385);

  // The base controls' glyphs, one per tile (act-field's set).
  const G = [
    (g, x, y, P) => S.box(g, x, y, 28, 10, P.ink, 3),
    (g, x, y, P) => { S.frame(g, x, y, 28, 14, 3, P.ink, 7); S.circle(g, x + 7, y, 4, P.ink); },
    (g, x, y, P) => { S.frame(g, x, y, 18, 18, 3, P.ink); S.box(g, x, y, 8, 8, P.ink); },
    (g, x, y, P) => { S.line(g, x - 14, y, x + 14, y, 3, P.ink); S.circle(g, x + 4, y, 5, P.ink); },
    (g, x, y, P) => { S.ring(g, x, y, 11, 3, P.ink); S.circle(g, x + 5, y - 5, 3, P.ink); },
    (g, x, y, P) => { S.frame(g, x, y, 28, 10, 3, P.ink); S.box(g, x - 9, y, 9, 10, P.ink); },
    (g, x, y, P) => { S.line(g, x, y - 14, x, y + 14, 3, P.ink); S.box(g, x, y + 4, 14, 6, P.ink); },
    (g, x, y, P) => { for (let j = 0; j < 4; j++) S.box(g, x, y + 10 - j * 7, 12, 4, j < 3 ? P.ink : P.muted); },
    (g, x, y, P) => S.arc(g, x, y, 11, -Math.PI / 2, Math.PI, 3, P.ink),
    (g, x, y, P) => { S.line(g, x - 14, y + 7, x + 14, y + 7, 2, P.ink); S.box(g, x - 7, y + 7, 12, 4, P.ink); S.box(g, x - 7, y - 3, 9, 4, P.ink); S.box(g, x + 7, y - 3, 9, 4, P.ink); },
    (g, x, y, P) => { for (let j = -1; j <= 1; j++) S.circle(g, x + j * 10, y, 3.5, j < 1 ? P.ink : P.muted); },
    (g, x, y, P) => { [10, 18, 13].forEach((h, j) => S.box(g, x + (j - 1) * 9, y + 9 - h / 2, 6, h, P.ink)); },
  ];
  function tile(g, c, r, x, y, k, t, P) {
    const i = r * COLS + c, u = F.clamp((t - flips[i]) / FLIP), sx = Math.abs(Math.cos(Math.PI * u));
    const p = presses.get(i), q = p ? Math.max(0, near(p, t)) : 0;
    const h = TILE * k * (1 - 0.18 * q), w = h * (u > 0 ? sx : 1);
    if (w <= 0.5) return;
    if (u >= 0.5) { S.box(g, x, y, w, h, P.ink, 6); return; }
    S.box(g, x, y, w, h, P.sheet, 6);
    S.frame(g, x, y, w, h, 4, P.ink, 6);
    if (h < 16) return;
    g.save();
    g.translate(x, y);
    g.scale(w / TILE, h / TILE);
    G[kind(c, r)](g, 0, 0, P);
    g.restore();
  }

  // ---------------------------------------------------------------- CRATES (bars 8-11)
  const NAMES = ["base", "ui", "finance", "banking", "commerce", "logistics", "medical", "education", "saas", "devtools", "audio",
    "video", "home", "car", "travel", "social", "media", "game", "industry", "energy", "gov", "ai"];
  const CP = 320, CS = 192, FIN = 2;
  /** Crate j's centre: two rows of eleven, the second walked right to left. */
  const crate = (j) => { const row = j < 11 ? 0 : 1, col = row ? 21 - j : j; return [(col - 5) * CP, row ? 200 : -180]; };
  const top = (j) => { const [x, y] = crate(j); return [x, y - CS / 2 - R]; };
  const PACK = (j) => at(9) + (j * B) / 2;
  // The slam on bar 8 packs the field: crate j's tiles leave an eighth of a beat after crate j-1's and land on it 1.5 beats later, when it springs up.
  const FILLED = (j) => SLAM + 1.5 * B + (j * B) / 8;
  const PUB = (j) => at(21) + (j * B) / 2;

  // Which crate each tile packs into: the 360 base tiles into base (ui re-exports them and springs up empty), the 2,280 by angle into the twenty domains, 114 each.
  const COUNT = (j) => (j === 0 ? "360" : j === 1 ? "" : "114");
  const crateOf = new Int8Array(N), leave = new Float64Array(N);
  {
    const block = [], domain = [];
    for (let r = 0; r < ROWS; r++) for (let c = 0; c < COLS; c++) (inBlock(c, r) ? block : domain).push([r * COLS + c, c, r]);
    block.forEach(([i]) => { crateOf[i] = 0; });
    domain.sort((a, b) => Math.atan2(a[2] - HR, a[1] - HC) - Math.atan2(b[2] - HR, b[1] - HC)).forEach(([i], n) => { crateOf[i] = 2 + Math.floor(n / 114); });
    for (let i = 0; i < N; i++) leave[i] = FILLED(crateOf[i]) - 1.5 * B + (((i * 7919) % 8) * B) / 32;
  }

  F.hops([[SLAM, 0, 0], [at(8, 2), 0, 0], [PACK(0), ...top(0)]], { gravity: 0.5, squash: 0.3 });
  F.hops(NAMES.map((_, j) => [PACK(j), ...top(j)]));
  F.move(SLAM, at(8, 3), 0, 20, 0.48);

  // The slam at bar 8 sends one ring of squashes out through the field.
  const ripple = (c, r, t) => { const d = Math.hypot(c - HC, r - HR) / 60, s = t - SLAM - d; return s >= 0 && s < 0.6 ? 1 - 0.25 * F.swing(s) : 1; };

  F.act(at(2) - 0.01, FILLED(21) + 0.01, (g, t, P) => {
    for (let r = 0; r < ROWS; r++) for (let c = 0; c < COLS; c++) {
      const i = r * COLS + c, b = born[i];
      if (t < b) continue;
      const j = crateOf[i], end = FILLED(j), x = cx(c), y = cy(r), k = F.spring(t - b, "pop");
      if (t >= end) continue;
      if (t < leave[i]) { tile(g, c, r, x, y, k * ripple(c, r, t), t, P); continue; }
      const e = F.ease.inOut((t - leave[i]) / (end - leave[i])), [tx, ty] = crate(j);
      tile(g, c, r, F.lerp(x, tx, e), F.lerp(y, ty, e), F.lerp(1, 0.3, e), t, P);
    }
  });

  // Crates spring up as the dot lands on each, hide while the finance crate is open, flip to published on ink, and shrink away for the mark.
  const OPEN = at(12), SHUT = at(19), GONE = at(27);
  const bump = [at(26), at(26, 1), at(26, 2), at(26, 3)];
  function crateSize(j, t) {
    let k = F.spring(t - FILLED(j), "pop") * (1 - 0.15 * Math.max(0, near([PACK(j)], t)));
    k *= Math.max(0, 1 - F.spring(t - OPEN, "snap") + F.spring(t - SHUT - (j === FIN ? 0 : (Math.abs(j - FIN) * B) / 16), "pop"));
    k *= Math.max(0, 1 - F.spring(t - GONE - (j * B) / 16, "snap"));
    return t > GONE + 2 * B ? 0 : k * (1 - 0.12 * Math.max(0, near(bump, t)));
  }
  function drawCrate(g, j, t, P) {
    const k = crateSize(j, t);
    if (k <= 0.01) return;
    const [x, y] = crate(j), s = CS * k, u = F.clamp((t - PUB(j)) / FLIP), sx = Math.abs(Math.cos(Math.PI * u)) || 0.001, w = s * (u > 0 ? sx : 1);
    if (u >= 0.5) {
      S.box(g, x, y, w, s, P.ink, 12 * k);
      PT.check(g, x, y, s * 0.62 * sx, P.ground, 1);
    } else {
      S.box(g, x, y, w, s, P.sheet, 12 * k);
      S.frame(g, x, y, w, s, 6 * k, P.ink, 12 * k);
      S.line(g, x - w / 2, y - s * 0.2, x + w / 2, y - s * 0.2, 6 * k, P.ink);
      S.line(g, x, y - s / 2, x, y - s * 0.2, 6 * k, P.ink);
      // Its count springs in when the dot lands on it.
      const q = F.spring(t - PACK(j), "snap");
      if (q > 0 && COUNT(j)) text(g, COUNT(j), x, y + s * 0.16, 56 * k * q, P.ink, { weight: 700, align: 0.5 });
    }
    text(g, NAMES[j], x, y + CS / 2 + 56, 40 * k, P.dim, { weight: 500, family: "ELY Mono", align: 0.5 });
  }
  F.act(FILLED(0) - 0.01, GONE + 2 * B, (g, t, P) => { for (let j = 0; j < NAMES.length; j++) drawCrate(g, j, t, P); });

  // ---------------------------------------------------------------- COPY (bars 12-19): AlgoOrderPanel from ely-nsh-finance, its copy overridden at run time.
  const [PX, PY] = crate(FIN);
  const COPY = {
    en: { title: "Algo order", qty: ["", "1,200", " shares"], strategy: "Algorithm", items: ["TWAP", "VWAP", "POV", "Iceberg"], rate: "Participation rate", progress: "Execution progress", start: "Start algo", pause: "Pause algo" },
    zh: { title: "算法委托", qty: ["共 ", "1,200", " 股"], strategy: "算法", items: ["TWAP", "VWAP", "POV", "冰山"], rate: "参与率", progress: "执行进度", start: "启动算法", pause: "暂停算法" },
  };
  // The panel's two layouts about its centre: wide (1440 x 820) and phone (600 x 1040).
  const WIDE = {
    w: 1440, h: 820, title: [-656, -310, 64], qty: [656, -310, 40, 1], lang: [600, -490],
    strategy: [-656, -150], seg: [[-93, -150], [121, -150], [335, -150], [549, -150]], cell: [214, 88],
    rate: [-656, -10], rateVal: [656, -64], slider: [-200, 656, -10],
    progress: [-656, 120], progVal: [656, 66], bar: [-200, 656, 120], button: [228, 284, 856, 104],
  };
  const PHONE = {
    w: 600, h: 1040, title: [-236, -420, 56], qty: [-236, -352, 36, 0], lang: [190, -600],
    strategy: [-236, -264], seg: [[-118, -186], [118, -186], [-118, -102], [118, -102]], cell: [236, 84],
    rate: [-236, 10], rateVal: [236, 10], slider: [-236, 236, 70],
    progress: [-236, 176], progVal: [236, 176], bar: [-236, 236, 232], button: [0, 400, 472, 104],
  };
  const mix = (a, b, u) => (Array.isArray(a) ? a.map((v, i) => mix(v, b[i], u)) : typeof a === "number" ? F.lerp(a, b, u) : Object.fromEntries(Object.keys(a).map((k) => [k, mix(a[k], b[k], u)])));
  const NARROW = at(17);
  const narrow = (t) => F.spring(t - NARROW, "settle");
  const layout = (t) => mix(WIDE, PHONE, narrow(t));
  const W_ = (p) => [PX + p[0], PY + p[1]];

  // DomainCopy.set("finance", ...) on bars 13 and 15, reset on bar 14: each label flips to its new copy an eighth of a beat after the one before.
  const SWITCH = [[at(13), "zh"], [at(14), "en"], [at(15), "zh"]];
  function copyAt(t, n) {
    const d = (n * B) / 8;
    let lang = "en", last = -Infinity;
    for (const [s, l] of SWITCH) if (t >= s + d) { lang = l; last = s + d; }
    const u = F.clamp((t - last) / FLIP), prev = lang === "zh" ? "en" : "zh";
    return { c: COPY[u < 0.5 && last > -Infinity ? prev : lang], sy: last > -Infinity && u < 1 ? Math.abs(Math.cos(Math.PI * u)) : 1, lang };
  }

  // The panel's state: the selected strategy, the rate the dot drags, the start press and the progress.
  const SEL = [[at(12), 0], [at(12, 1), 1], [at(12, 2), 2], [at(12, 3), 3], [at(13, 1), 2], [at(13, 2), 1], [at(13, 3), 3], [at(18), 0], [at(18, 1), 1], [at(18, 2), 3], [at(18, 3), 2]];
  const sel = (t) => { let s = 0; for (const [p, k] of SEL) if (p <= t) s = k; return s; };
  const RATE = [[0, 0.12], [at(15, 1), 0.12], [at(15, 2), 0.24], [at(15, 3), 0.36]];
  const rate = (t) => F.steps(RATE, t);
  const PRESS = at(16);
  const PROG = [[0, 0], [at(16, 1), 0.2], [at(16, 2), 0.4], [at(16, 3), 0.55], [at(17), 0.65], [at(18), 0.8], [at(18, 2), 0.9], [at(19), 1]];
  const prog = (t) => F.clamp(F.steps(PROG, t), 0, 1);
  const panelSize = (t) => F.spring(t - OPEN, "pop") * Math.max(0, 1 - F.spring(t - SHUT, "snap"));

  // The dot: three strategies, the language switch each downbeat, the slider, Start, the progress head, the panel's right edge, then home to its crate.
  const L0 = layout(OPEN);
  const segAt = (L, k) => W_(L.seg[k]);
  const langAt = (L, l) => { const [x, y] = W_(L.lang); return [x + (l === "en" ? -48 : 48), y]; };
  const thumb = (L, v) => [PX + F.lerp(L.slider[0], L.slider[1], v), PY + L.slider[2]];
  const head = (L, v) => [PX + F.lerp(L.bar[0], L.bar[1], v), PY + L.bar[2] - 8 - R];
  const B0 = W_(L0.button.slice(0, 2));
  F.hops([[PACK(21), ...top(21)], [OPEN, ...top(FIN)]], { gravity: 0.4 });
  F.hops([[OPEN, ...top(FIN)], [at(12, 1), ...segAt(L0, 1)], [at(12, 2), ...segAt(L0, 2)], [at(12, 3), ...segAt(L0, 3)],
    [at(13), ...langAt(L0, "zh")], [at(13, 1), ...segAt(L0, 2)], [at(13, 2), ...segAt(L0, 1)], [at(13, 3), ...segAt(L0, 3)],
    [at(14), ...langAt(L0, "en")], [at(14, 2), ...thumb(L0, 0.12)], [at(15), ...langAt(L0, "zh")], [at(15, 1), ...thumb(L0, 0.12)]]);
  F.ride(at(15, 1), at(15, 3), (t) => { const [x, y] = thumb(L0, rate(t)); return { x, y }; });
  F.hops([[at(15, 3), ...thumb(L0, 0.36)], [PRESS, B0[0], B0[1] - 52 - R], [at(16, 1), ...head(L0, 0.2)], [at(16, 2), ...head(L0, 0.4)], [at(16, 3), ...head(L0, 0.55)], [NARROW, PX + WIDE.w / 2, PY]]);
  F.ride(NARROW, at(17, 2), (t) => ({ x: PX + layout(t).w / 2, y: PY }));
  const L1 = mix(WIDE, PHONE, 1);
  F.hops([[at(17, 2), PX + PHONE.w / 2, PY], [at(18), ...segAt(L1, 0)], [at(18, 1), ...segAt(L1, 1)], [at(18, 2), ...segAt(L1, 3)], [at(18, 3), ...segAt(L1, 2)], [at(19, 1), ...top(FIN)], [at(19, 2), ...top(FIN)], [at(19, 3), ...top(FIN)],
    [at(20), ...top(FIN)], [at(20, 1), ...top(FIN)], [at(20, 2), ...top(FIN)]]);

  F.move(at(11, 3), at(12, 1), PX, PY - 65, 1.05);
  F.move(NARROW, at(17, 2), PX, PY - 60, 0.85);
  F.move(at(18, 3), at(19, 1), 0, 20, 0.48);

  function drawPanel(g, t, P) {
    const k = panelSize(t);
    if (k <= 0.01) return;
    const L = layout(t);
    F.scaled(g, PX, PY, k, () => {
      S.box(g, PX, PY, L.w, L.h, P.sheet, 24);
      S.frame(g, PX, PY, L.w, L.h, 4, P.ink, 24);
      const tc = copyAt(t, 0), qc = copyAt(t, 1), sc = copyAt(t, 2), rc = copyAt(t, 7), pc = copyAt(t, 8), bc = copyAt(t, 9);
      // Title and the {qty} meta: the placeholder's value stays put in the accent while the words round it change.
      text(g, tc.c.title, ...W_(L.title), L.title[2], P.ink, { weight: 700, sy: tc.sy });
      const [a, v, z] = qc.c.qty, size = L.qty[2], wq = measure(g, a + v + z, size);
      let [qx, qy] = W_(L.qty);
      qx -= wq * L.qty[3];
      qx += text(g, a, qx, qy, size, P.dim, { sy: qc.sy });
      qx += text(g, v, qx, qy, size, P.accent, { weight: 700 });
      text(g, z, qx, qy, size, P.dim, { sy: qc.sy });
      // The language switch above the panel: EN and 中, the live one in ink.
      const [lx, ly] = W_(L.lang), live = copyAt(t, 0).lang;
      S.box(g, lx, ly, 200, 72, P.sheet, 36);
      S.frame(g, lx, ly, 200, 72, 4, P.ink, 36);
      S.box(g, lx + (live === "en" ? -48 : 48), ly, 96, 64, P.ink, 32);
      text(g, "EN", lx - 48, ly, 30, live === "en" ? P.sheet : P.ink, { weight: 700, align: 0.5 });
      text(g, "中", lx + 48, ly, 30, live === "zh" ? P.sheet : P.ink, { weight: 700, align: 0.5 });
      // Strategy: SegmentedControl, four cells, the selected one ink.
      text(g, sc.c.strategy, ...W_(L.strategy), 36, P.dim, { sy: sc.sy });
      const [cw, ch] = L.cell, s = sel(t);
      L.seg.forEach((p, n) => {
        const [x, y] = W_(p), ic = copyAt(t, 3 + n);
        S.box(g, x, y, cw, ch, n === s ? P.ink : P.sheet);
        S.frame(g, x, y, cw, ch, 4, P.ink);
        text(g, ic.c.items[n], x, y, 32, n === s ? P.sheet : P.ink, { align: 0.5, sy: ic.sy });
      });
      // Participation rate: Slider; its value through the "{value}%" format.
      const r = rate(t);
      text(g, rc.c.rate, ...W_(L.rate), 36, P.dim, { sy: rc.sy });
      text(g, `${Math.round(1 + 49 * r)}%`, ...W_(L.rateVal), 36, P.ink, { weight: 700, align: 1 });
      const riding = t >= at(15, 1) && t < at(15, 3);
      PT.slider(g, PX + (L.slider[0] + L.slider[1]) / 2, PY + L.slider[2], L.slider[1] - L.slider[0], r, P, riding ? null : P.ink, P.accent);
      // Execution progress: ProgressBar.
      const v2 = prog(t), [b0, b1, by] = L.bar;
      text(g, pc.c.progress, ...W_(L.progress), 36, P.dim, { sy: pc.sy });
      text(g, `${Math.round(100 * v2)}%`, ...W_(L.progVal), 36, P.ink, { weight: 700, align: 1 });
      S.box(g, PX + (b0 + b1) / 2, PY + by, b1 - b0, 16, P.muted, 8);
      if (v2 > 0) S.box(g, PX + b0 + ((b1 - b0) * v2) / 2, PY + by, (b1 - b0) * v2, 16, P.ink, 8);
      // Start / Pause: ToggleButton, accent; the landing on bar 16 presses it.
      const [bx, byy, bw, bh] = L.button, pressed = t >= PRESS, sq = 1 - 0.1 * Math.max(0, near([PRESS], t));
      S.box(g, PX + bx, PY + byy, bw, bh * sq, pressed ? P.ink : P.accent, 8);
      text(g, pressed ? bc.c.pause : bc.c.start, PX + bx, PY + byy, 40, pressed ? P.sheet : P.ink, { weight: 700, align: 0.5, sy: bc.sy });
    });
  }
  F.act(OPEN - 0.01, SHUT + B, drawPanel);

  // ---------------------------------------------------------------- PUBLISH (bars 20-26): on ink the dot lands on each crate and it flips to published; crates.io and the install line.
  F.hops([[at(20, 2), ...top(FIN)], [PUB(0), ...top(0)]], { gravity: 0.35, squash: 0.5 });
  F.flood(PUB(0), ...top(0), INK, B);
  F.hops(NAMES.map((_, j) => [PUB(j), ...top(j)]));
  // The install line, ELY Mono at a fixed advance; the dot is its caret, springing a character on as each types.
  const LINE = "cargo add ely-nsh-base", LY = 560, LS = 64, ADV = 0.6 * LS, LX = -(LINE.length * ADV) / 2 - 40, TYPE = (j) => at(25) + (j * B) / 6;
  const typed = (t) => F.steps([[0, 0], ...[...LINE].map((_, j) => [TYPE(j), j + 1])], t, "snap");
  const caret = (n) => LX + n * ADV + 44;
  const CE = caret(LINE.length);
  F.hops([[PUB(21), ...top(21)], [at(24), ...top(21)], [at(24, 2), ...top(21)], [at(25), caret(1), LY]]);
  F.ride(at(25), at(26), (t) => ({ x: caret(typed(t)), y: LY }));
  F.hops([0, 1, 2, 3].map((k) => [at(26, k), CE, LY]), { gravity: 0.6 });
  const WORD = "CRATES.IO", WY = -520;
  F.act(at(24) - 0.6, GONE + 2 * B, (g, t, P) => {
    const out = Math.max(0, 1 - F.spring(t - GONE, "snap"));
    if (out <= 0.01) return;
    // CRATES.IO: each letter drops in on an eighth.
    g.font = font(150, 700);
    const total = g.measureText(WORD).width;
    let x = -total / 2;
    [...WORD].forEach((ch, k) => {
      const w = g.measureText(ch).width, land = at(24) + (k * B) / 4, fall = land - t;
      if (fall <= 0.5) {
        const sy = fall > 0 ? 1 : 1 - 0.25 * Math.max(0, F.swing(t - land)), y = WY - (fall > 0 ? 0.5 * 12000 * fall * fall : 0);
        text(g, ch, x + w / 2, y + 60 * (1 - sy), 150 * out, P.ink, { weight: 700, align: 0.5, sy, sx: 1 / sy });
      }
      x += w;
    });
    // The install line types on, a character a sixth of a beat.
    [...LINE].forEach((ch, j) => { if (TYPE(j) <= t) text(g, ch, LX + j * ADV + ADV / 2, LY, LS * out, P.ink, { weight: 500, family: "ELY Mono", align: 0.5 }); });
  });

  // ---------------------------------------------------------------- BRAND (bars 27-31): paper floods back; the dot plots the mark, lands at its foot, and the lockup arrives.
  const K = 19, MX = 0, MY = -190;
  const mx = (u) => MX + (u - 12) * K, my = (v) => MY + (v - 12) * K;
  const T = MK.TRAPEZOID, RG = MK.RING;
  const edges = T.slice(1).map((q, i) => Math.hypot(q[0] - T[i][0], q[1] - T[i][1]));
  const TRAP = edges.reduce((a, b) => a + b, 0), CIRC = 2 * Math.PI * RG.r;
  const corners = edges.reduce((a, e) => a.concat(a[a.length - 1] + e), [0]);
  const ringPt = (f) => { const th = -Math.PI / 2 + f * 2 * Math.PI; return [mx(RG.cx + RG.r * Math.cos(th)), my(RG.cy + RG.r * Math.sin(th))]; };
  const PEN = [0, 1, 2, 3, 4].map((j) => [at(27, j), mx(T[j][0]), my(T[j][1])]);
  const RINGS = [0, 1, 2, 3].map((j) => [at(28, j), ...ringPt(j / 3)]);
  const HUBT = at(29), FOOT = at(29, 2), END = at(31);
  const FOOTP = [mx(MK.DOT.cx), my(MK.DOT.cy)], HUBP = [mx(RG.cx), my(RG.cy)];
  F.hops([[at(26, 3), CE, LY], PEN[0]], { squash: 0.45 });
  F.flood(GONE, PEN[0][1], PEN[0][2], PAPER, B);
  F.hops(PEN, { gravity: 0.5, squash: 0.3 });
  F.hops([PEN[4], RINGS[0]], { gravity: 0.5, squash: 0.3 });
  F.hops(RINGS, { gravity: 0.5, squash: 0.3 });
  F.hops([RINGS[3], [HUBT, ...HUBP], [FOOT, ...FOOTP]], { squash: 0.3 });
  const grown = (t) => R + (MK.DOT.r * K - R) * F.spring(t - FOOT, "snap");
  const foot = [FOOT, at(29, 3), at(30), at(30, 1), at(30, 2), at(30, 3), END];
  for (let i = 0; i + 1 < foot.length; i++) F.hops([[foot[i], ...FOOTP], [foot[i + 1], ...FOOTP]], { gravity: 1.2 * (1 - i / foot.length), squash: 0.05 + 0.2 * (1 - i / foot.length), r: grown });
  F.ride(END, F.DURATION, (t) => ({ x: FOOTP[0], y: FOOTP[1], r: grown(t) }));
  F.move(at(26, 2), GONE, 0, 5, 1);

  const trapAt = (t) => F.clamp(F.steps(PEN.map(([p], j) => [p, corners[j]]), t), 0, TRAP);
  const ringAt = (t) => F.clamp(F.steps(RINGS.map(([p], j) => [p, (j / 3) * CIRC]), t), 0, CIRC);
  function mark(g, t, P) {
    g.save();
    g.lineWidth = MK.STROKE * K;
    g.lineJoin = "round";
    g.lineCap = "round";
    g.strokeStyle = P.ink;
    let left = trapAt(t);
    if (left > 0) {
      g.beginPath();
      g.moveTo(mx(T[0][0]), my(T[0][1]));
      for (let i = 0; i < edges.length && left > 0; i++) {
        const f = Math.min(1, left / edges[i]), [a, b] = [T[i], T[i + 1]];
        g.lineTo(mx(a[0] + (b[0] - a[0]) * f), my(a[1] + (b[1] - a[1]) * f));
        left -= edges[i];
      }
      if (left >= 0) g.closePath();
      g.stroke();
    }
    const ring = ringAt(t);
    if (ring > 0) {
      g.beginPath();
      g.arc(...HUBP, RG.r * K, -Math.PI / 2, -Math.PI / 2 + (ring / RG.r));
      g.stroke();
    }
    g.restore();
    S.circle(g, ...HUBP, MK.HUB.r * K * F.spring(t - HUBT, "pop"), P.ink);
  }

  // The lockup: ELY NSH UI drops in letter by letter, v0.2.1 springs on, the address types on; all centred under the mark.
  const NAME = { text: "ELY NSH UI", size: 136, y: 140 }, VER = { text: "v0.2.1", size: 56, y: 236 }, URL = { text: "ELYNSH.ELYDORA.COM", size: 40, y: 306 };
  function lockup(g, t, P) {
    g.font = font(NAME.size, 700);
    const track = -0.045 * NAME.size, gap = 0.1 * NAME.size, chars = [...NAME.text];
    const widths = chars.map((c) => g.measureText(c).width), total = widths.reduce((a, b) => a + b, 0) + track * (chars.length - 1) + gap * 2;
    let x = -total / 2, k = 0;
    chars.forEach((ch, i) => {
      const w = widths[i];
      if (ch !== " ") {
        const land = at(29, 3) + (k++ * B) / 4, fall = land - t;
        if (fall <= 0.5) {
          const sy = fall > 0 ? 1 : 1 - 0.25 * Math.max(0, F.swing(t - land)), y = NAME.y - (fall > 0 ? 0.5 * 12000 * fall * fall : 0);
          text(g, ch, x + w / 2, y + 0.36 * NAME.size * (1 - sy), NAME.size, P.ink, { weight: 700, align: 0.5, sy, sx: 1 / sy });
        }
      }
      x += w + track + (ch === " " ? gap : 0);
    });
    const vw = measure(g, VER.text, VER.size, 700, "ELY Mono");
    let vx = -vw / 2;
    [...VER.text].forEach((ch, j) => {
      const q = F.spring(t - (at(30, 1.5) + (j * B) / 8), "snap"), w = measure(g, ch, VER.size, 700, "ELY Mono");
      if (q > 0) text(g, ch, vx + w / 2, VER.y, VER.size * q, P.ink, { weight: 700, family: "ELY Mono", align: 0.5 });
      vx += w;
    });
    const uw = measure(g, URL.text, URL.size, 500, "ELY Mono") * 1.04;
    let ux = -uw / 2;
    [...URL.text].forEach((ch, j) => {
      const q = F.spring(t - (at(30, 2.5) + (j * B) / 12), "snap"), w = measure(g, ch, URL.size, 500, "ELY Mono");
      if (q > 0) text(g, ch, ux + w / 2, URL.y, URL.size * q, P.dim, { weight: 500, family: "ELY Mono", align: 0.5 });
      ux += w + 0.04 * URL.size;
    });
  }
  F.act(at(26, 3), F.DURATION, (g, t, P) => { mark(g, t, P); lockup(g, t, P); });
})();

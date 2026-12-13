// The budget chapter (bars 108–123): the 8.33 MS rule, every Windows scenario's worst frame under it, DataTable 0141 scrolling 100,000 rows, its measured 5.08 MS.
(function () {
  const F = window.FILM, D = window.BUDGET_DATA, GLYPHS = window.DOTS.GLYPHS;
  const dark = F.palette("orthographic", "dark"), light = F.palette("orthographic", "light");
  const C = {
    night: dark.background, ink: dark.foreground, dim: dark["muted-foreground"], off: dark.muted, accent: dark.accent,
    border: dark.border, card: dark.card, paper: light.background, paperInk: light.foreground,
  };
  // site/copy.json verbatim: target.windows, budget.scenarios, budget.pass, budget.limit ("{value} MS").
  const COPY = { windows: "WINDOWS", scenarios: "SCENARIOS", pass: "PASS", limit: (v) => `${v} MS`.trim() };
  // The 0141 demo's own strings and rows (gallery/demos/DataTable.tsx, gallery/copy.ts).
  const COLUMNS = ["ID", "SYMBOL", "SIDE", "QTY", "PRICE"], SYMBOLS = ["AAPL", "MSFT", "NVDA", "TSLA", "AMZN", "META", "GOOG", "0700.HK"];
  const cell = (i, c) => c === 0 ? `#${String(i).padStart(6, "0")}` : c === 1 ? SYMBOLS[i % 8] : c === 2 ? (i % 3 === 0 ? "SELL" : "BUY")
    : c === 3 ? String(((i * 37) % 900) + 100) : (((i * 7919) % 50000) / 100 + 10).toFixed(2);

  const FPS = F.FPS, WIPE = 12 / FPS, PEN = 3000, clamp = F.clamp, { enter, move, exit, camera } = F.ease;
  const lerp = (a, b, k) => a + (b - a) * k;
  const span = (t, a, d) => clamp((t - a) / d + 1e-9);
  const MONO = (w, s) => `${w} ${s}px "ELY Mono"`, INTER = (s) => `700 ${s}px Inter`;
  const TRACK = { mono: (s) => 0.04 * s, inter: (s) => -0.045 * s };

  // Plot: 8.33 ms sits on the inherited rule at y 540, 0 ms on the baseline at y 800, the ruler runs to 16 ms.
  const X0 = 96, X1 = 1824, W = X1 - X0, RULE = 540, BASE = 800, PER_MS = (BASE - RULE) / 8.33, TOP = BASE - 16 * PER_MS;
  const yOf = (ms) => BASE - Math.min(ms, 16) * PER_MS;
  const N = D.max.length, xOf = (k) => X0 + (k / (N - 1)) * W;
  const RANK = new Uint16Array(N);
  Array.from(D.max.keys()).sort((a, b) => D.max[a] - D.max[b] || a - b).forEach((i, r) => { RANK[i] = r; });
  const PICKS = D.picks.map((p) => ({ ...p, x: xOf(RANK[p.index]), y: yOf(p.max), value: p.max.toFixed(2) }));
  const HERO = PICKS[0];

  // Beats in chapter seconds (bar 108 = 0); each list is [start, what].
  const T = {
    axis: 0.5, ticks: 0.7, base: 1.0, limit: 1.5, title: 2.0, scan: [2.0, 1.5], sort: [4.0, 0.6], board: 4.5,
    dive: [7.5, 8.0], emerge: [8.0, 0.6], punch: [12.0, 16.0, 0.8], sortQty: 19.0, back: [20.0, 20.5], settle: [20.5, 0.6],
    passOut: 21.3, msIn: 21.8, out: 29.0, collapse: [30.0, 0.4, 0.4], titleOut: 30.5, limitOut: 30.75, baseOut: 30.8, axisOut: 31.0,
    feed: 1895, end: 1919,
  };
  // The selected component from each start: 0141 first, then the montage, one per beat.
  const SELECT = [[6.5, 0], [23.5, 1], [24.5, 2], [25.5, 3], [26.5, 4], [27.5, 5]];
  // The plot's flip-dot readout: [text, lands at, on colour].
  const READOUT = [["2596", 5.0, C.ink], ["2516", 6.0, C.ink], ...PICKS.map((p, k) => [p.value, k ? 23 + k : 22.0, C.accent])];
  READOUT[0][0] = String(D.scenarios);
  READOUT[1][0] = String(D.pass);

  // ---- flip-dot readouts: the site's 5x7 font, a one-column decimal point, one column swept per frame, a flip over 4 frames.
  const POINT = ["0", "0", "0", "0", "0", "0", "1"];
  const glyph = (ch) => (ch === "." ? POINT : GLYPHS[ch] ?? GLYPHS[" "]);
  const span5 = (text) => [...text].reduce((w, ch) => w + glyph(ch)[0].length + 1, 0) - 1;
  const memo = new Map();
  function cells(text, cols) {
    const key = text + "|" + cols;
    let out = memo.get(key);
    if (out) return out;
    out = new Uint8Array(cols * 7);
    let x = 0;
    for (const ch of text) {
      const rows = glyph(ch), w = rows[0].length;
      rows.forEach((bits, y) => { for (let k = 0; k < w; k++) if (bits[k] === "1" && x + k < cols) out[y * cols + x + k] = 1; });
      x += w + 1;
    }
    memo.set(key, out);
    return out;
  }
  // Draws a readout whose text at frame n is at(n) ({text, on}); column c shows frame f - c, so changes sweep left to right.
  function readout(g, f, { x, y, pitch, radius, cols, at }) {
    for (let c = 0; c < cols; c++) {
      const s = f - c, seen = [0, 1, 2, 3, 4].map((j) => at(s - j));
      const grid = seen.map((v) => cells(v.text, cols));
      for (let r = 0; r < 7; r++) {
        const i = r * cols + c;
        let face = grid[0][i], k = 1, on = seen[0].on;
        for (let j = 0; j < 4; j++) {
          if (grid[j][i] === grid[j + 1][i]) continue;
          k = (j + 1) / 4;
          face = k < 0.5 ? grid[j + 1][i] : grid[j][i];
          on = k < 0.5 ? seen[j + 1].on : seen[j].on;
          break;
        }
        g.fillStyle = face ? on : C.off;
        g.beginPath();
        g.ellipse(x + c * pitch + pitch / 2, y + r * pitch + pitch / 2, radius, Math.max(0.5, radius * Math.abs(Math.cos(k * Math.PI))), 0, 0, Math.PI * 2);
        g.fill();
      }
    }
  }
  // A scheduled readout: each text starts its sweep so that its last changed column finishes on its landing frame.
  function scheduled(list) {
    const starts = list.map(([text, land], k) => Math.round(land * FPS) - Math.max(span5(text), k ? span5(list[k - 1][0]) : 0) - 2);
    const blank = { text: "", on: C.ink };
    return (n) => {
      let out = blank;
      list.forEach(([text, , on], k) => { if (n >= starts[k]) out = { text, on }; });
      return out;
    };
  }
  const plotReadout = scheduled(READOUT);

  // ---- type: words land whole or are wiped by a 1px vertical rule in 12 frames.
  function word(g, s, x, y, font, track, color, align = "left") {
    g.font = font;
    g.letterSpacing = `${track}px`;
    g.textAlign = align;
    g.textBaseline = "alphabetic";
    g.fillStyle = color;
    g.fillText(s, x, y);
  }
  function measure(g, s, font, track) {
    g.font = font;
    g.letterSpacing = `${track}px`;
    return g.measureText(s).width - track;
  }
  // Shows draw() between the wipe in at a and the wipe out at b, over the box x..x+w, top..bottom.
  function wiped(g, t, a, b, x, w, top, bottom, draw) {
    if (t < a || (b !== null && t >= b + WIPE)) return;
    const l = x + w * (b === null ? 0 : span(t, b, WIPE)), r = x + w * span(t, a, WIPE);
    g.save();
    g.beginPath();
    g.rect(l, top, r - l, bottom - top);
    g.clip();
    draw();
    g.restore();
    g.fillStyle = C.ink;
    if (r < x + w) g.fillRect(Math.round(r), top, 1, bottom - top);
    if (l > x) g.fillRect(Math.round(l), top, 1, bottom - top);
  }

  // ---- the plot world.
  const ruler = (t) => Math.max(0, Math.min(BASE - TOP, (t - T.axis) * PEN, BASE - TOP - (t - T.axisOut) * PEN));
  const baseline = (t) => Math.max(0, Math.min(W, (t - T.base) * PEN, W - (t - T.baseOut) * PEN));
  const scanned = (x, t) => t >= T.scan[0] + ((x - X0) / W) * T.scan[1];
  const selected = (t) => SELECT.reduce((out, [a, k]) => (t >= a ? { at: a, pick: PICKS[k] } : out), null);

  function plot(g, t, f) {
    const sort = move(span(t, ...T.sort)), axis = ruler(t), base = baseline(t);
    g.fillStyle = C.ink;
    if (axis > 0) g.fillRect(X0, BASE - axis, 1, axis);
    for (let ms = 0; ms <= 16; ms++) {
      const y = Math.round(yOf(ms)), major = ms % 4 === 0;
      if (t < T.ticks + ms * 0.0125 || axis <= 0 || BASE - y > axis) continue;
      g.fillRect(X0 + 1, y, major ? 16 : 8, 1);
    }
    if (base > 0) g.fillRect(X0, BASE, base, 1);
    for (let k = 100; k < N; k += 100) {
      const x = Math.round(X0 + (k / N) * W);
      if (!scanned(x, t) || x > X0 + base) continue;
      g.fillRect(x, BASE + 1, 1, k % 500 === 0 ? 16 : 8);
    }

    // Every scenario's worst frame: plotted by the scan in scenario order, then sorted by value; at the close each drops onto the rule.
    g.fillStyle = C.dim;
    g.beginPath();
    for (let i = 0; i < N; i++) {
      const x0 = xOf(i);
      if (!scanned(x0, t)) continue;
      const x = lerp(x0, xOf(RANK[i]), sort), over = D.max[i] > 16;
      const drop = span(t, T.collapse[0] + ((x - X0) / W) * T.collapse[1], T.collapse[2]);
      if (drop >= 1) continue;
      const y = lerp(over ? TOP - 10 : yOf(D.max[i]), RULE, move(drop));
      if (over && drop === 0) {
        g.moveTo(x - 4, TOP - 6);
        g.lineTo(x, TOP - 14);
        g.lineTo(x + 4, TOP - 6);
        g.closePath();
      } else {
        g.moveTo(x + 2, y);
        g.arc(x, y, 2, 0, Math.PI * 2);
      }
    }
    g.fill();
    if (t >= T.scan[0] && t < T.scan[0] + T.scan[1]) {
      g.fillStyle = C.dim;
      g.fillRect(Math.round(X0 + span(t, ...T.scan) * W), TOP - 16, 1, BASE - TOP + 16);
    }

    // The rule: 8.33 ms, the chapter's accent until a component is picked.
    g.fillStyle = t < SELECT[0][0] ? C.accent : C.ink;
    g.fillRect(X0, RULE - 1, W, 2);
    const limit = COPY.limit("8.33"), lw = measure(g, limit, MONO(500, 32), TRACK.mono(32));
    wiped(g, t, T.limit, T.limitOut, 128, lw, RULE - 40, RULE - 8, () => word(g, limit, 128, RULE - 16, MONO(500, 32), TRACK.mono(32), C.ink));
    if (t >= T.title) {
      const tw = measure(g, COPY.windows, INTER(120), TRACK.inter(120));
      wiped(g, t, T.title - WIPE, T.titleOut, X0, tw, 880, 1000, () => word(g, COPY.windows, X0, 984, INTER(120), TRACK.inter(120), C.ink));
    }

    // The pick: a drop line to the baseline, a line to the ruler, an accent marker, and its number and name above the plot.
    const sel = selected(t);
    if (sel && t < T.out) {
      const { pick, at } = sel, run = (t - at) * PEN, h = Math.min(run, pick.x - X0), v = Math.min(Math.max(0, run - (pick.x - X0)), BASE - pick.y);
      g.fillStyle = C.ink;
      g.fillRect(X0, Math.round(pick.y), h, 1);
      g.fillRect(Math.round(pick.x), Math.round(pick.y), 1, v);
      g.fillStyle = C.night;
      g.fillRect(Math.round(pick.x) - 7, Math.round(pick.y) - 7, 15, 15);
      g.fillStyle = C.accent;
      g.fillRect(Math.round(pick.x) - 5, Math.round(pick.y) - 5, 11, 11);
    }
    if (sel) {
      const { pick } = sel, nw = measure(g, pick.name, INTER(120), TRACK.inter(120));
      wiped(g, t, sel.at - WIPE, T.out, X0, nw, 88, 252, () => {
        word(g, pick.number, X0, 124, MONO(500, 40), TRACK.mono(40), C.ink);
        word(g, pick.name, X0, 240, INTER(120), TRACK.inter(120), C.ink);
      });
    }

    // The readout and its one word: SCENARIOS, PASS, then MS under the picked values.
    const bx = 1118, pitch = 20, by = 984 - 7 * pitch, cols = 23, wx = bx + cols * pitch + 24;
    if (t >= T.board) wiped(g, t, T.board - WIPE, T.out, bx, cols * pitch, by - 4, 990, () =>
      readout(g, f, { x: bx, y: by, pitch, radius: 6, cols, at: plotReadout }));
    const font = MONO(500, 32), tr = TRACK.mono(32), ms = COPY.limit("").trim();
    const ww = Math.max(...[COPY.scenarios, COPY.pass, ms].map((s) => measure(g, s, font, tr)));
    wiped(g, t, T.board, 5.8, wx, ww, 940, 992, () => word(g, COPY.scenarios, wx, 984, font, tr, C.ink));
    wiped(g, t, 5.8, T.passOut, wx, ww, 940, 992, () => word(g, COPY.pass, wx, 984, font, tr, C.ink));
    wiped(g, t, T.msIn, T.out, wx, ww, 940, 992, () => word(g, ms, wx, 984, font, tr, C.ink));
  }

  // ---- the table world: DataTable 0141 at 2x (crates/ely-base/src/styled/data_table.rs, orthographic dark).
  const ROWS = 100000, VIS = 12, END = ROWS - VIS, HALF = END / 2;
  const TX = 96, TY = 96, TW = 960, TH = 832, B = 4, ROW = 64, HEAD = TY + B + ROW, LIST_END = TY + TH - B, CW = (TW - 2 * B) / COLUMNS.length;
  const QTY = Uint32Array.from({ length: ROWS }, (_, i) => ((i * 37) % 900) + 100);
  const BY_QTY = Uint32Array.from({ length: ROWS }, (_, i) => i).sort((a, b) => QTY[a] - QTY[b] || a - b);

  // The scroll: rows scrolled, eased in log space from each end, so it creeps, flings through 100,000 rows and settles on the last 12.
  const zOf = (r) => (r <= HALF ? Math.log((r + 1) / (HALF + 1)) : -Math.log((END - r + 1) / (HALF + 1)));
  const rOf = (z) => (z <= 0 ? (HALF + 1) * Math.exp(z) - 1 : END + 1 - (HALF + 1) * Math.exp(-z));
  const KT = [9, 10, 11, 12, 13, 14, 15, 16, 16.8, 17.35], KZ = [0, 1, 4, 30, 1500, HALF, END - 1500, END - 30, END - 3, END].map(zOf);
  const KM = KT.map((_, i) => {
    if (i === 0 || i === KT.length - 1) return 0;
    const h0 = KT[i] - KT[i - 1], h1 = KT[i + 1] - KT[i], d0 = (KZ[i] - KZ[i - 1]) / h0, d1 = (KZ[i + 1] - KZ[i]) / h1;
    return d0 * d1 <= 0 ? 0 : (3 * (h0 + h1)) / ((2 * h1 + h0) / d0 + (h1 + 2 * h0) / d1);
  });
  function scrolled(t) {
    if (t <= KT[0]) return 0;
    if (t >= KT[KT.length - 1]) return END;
    const i = KT.findIndex((k) => k > t) - 1, h = KT[i + 1] - KT[i], s = (t - KT[i]) / h;
    const z = (2 * s ** 3 - 3 * s ** 2 + 1) * KZ[i] + (s ** 3 - 2 * s ** 2 + s) * h * KM[i] + (-2 * s ** 3 + 3 * s ** 2) * KZ[i + 1] + (s ** 3 - s ** 2) * h * KM[i + 1];
    return clamp(rOf(z), 0, END);
  }
  const rowsAt = (n) => ({ text: String(Math.min(ROWS, Math.floor(scrolled(n / FPS) + 1e-6) + VIS)).padStart(6, "0"), on: C.accent });

  function rounded(g, x, y, w, h, r) {
    g.beginPath();
    g.roundRect(x, y, w, h, r);
  }
  function rowText(g, i, top, color) {
    for (let c = 0; c < COLUMNS.length; c++) {
      const l = TX + B + c * CW;
      word(g, cell(i, c), c ? l + CW - 16 : l + 16, top + ROW / 2 + 8, MONO(400, 24), 0, color, c ? "right" : "left");
    }
  }
  function table(g, t, f) {
    const r = scrolled(t), first = Math.floor(r + 1e-6), frac = Math.max(0, r - first), sorted = t >= T.sortQty;
    const at = (p) => (sorted ? BY_QTY[p] : p);
    g.fillStyle = C.card;
    rounded(g, TX, TY, TW, TH, 8);
    g.fill();
    g.save();
    g.beginPath();
    g.rect(TX + B, HEAD, TW - 2 * B, LIST_END - HEAD);
    g.clip();
    for (let k = 0; k <= VIS; k++) {
      const p = first + k, top = HEAD + (k - frac) * ROW;
      if (p >= ROWS) break;
      rowText(g, at(p), top, C.ink);
      g.fillStyle = C.border;
      g.fillRect(TX + B, Math.round(top + ROW - 2), TW - 2 * B, 2);
    }
    g.restore();
    COLUMNS.forEach((name, c) => {
      const l = TX + B + c * CW, label = c === 3 && sorted ? `${name} ▲` : name;
      word(g, label, c ? l + CW - 16 : l + 16, TY + B + 30 + 8, MONO(500, 24), 0, C.dim, c ? "right" : "left");
    });
    g.fillStyle = C.border;
    g.fillRect(TX + B, HEAD - 4, TW - 2 * B, 4);
    g.lineWidth = 4;
    g.strokeStyle = C.border;
    rounded(g, TX + 2, TY + 2, TW - 4, TH - 4, 6);
    g.stroke();

    // The slots made just below the window, in hidden line: each is filled before it scrolls in.
    g.save();
    g.beginPath();
    g.rect(TX - 2, TY + TH + 8, TW + 4, 400);
    g.clip();
    g.strokeStyle = C.dim;
    g.lineWidth = 1;
    g.setLineDash([8, 8]);
    for (let k = VIS; k <= VIS + 4; k++) {
      const p = first + k, top = Math.round(HEAD + (k - frac) * ROW);
      if (p >= ROWS) break;
      g.beginPath();
      g.moveTo(TX + 0.5, top + ROW);
      g.lineTo(TX + 0.5, top + 0.5);
      g.lineTo(TX + TW - 0.5, top + 0.5);
      g.lineTo(TX + TW - 0.5, top + ROW);
      g.stroke();
      rowText(g, at(p), top, C.dim);
    }
    g.restore();

    word(g, "0141 DATATABLE", 1118, TY + 28, MONO(500, 40), TRACK.mono(40), C.ink);
    readout(g, f, { x: 1118, y: TY + TH - 7 * 20, pitch: 20, radius: 6, cols: 35, at: rowsAt });
  }

  // ---- cameras: translate and uniform scale only.
  const S = 24, K0 = (15 * S) / TW;
  const about = (g, x, y, s) => g.setTransform(s, 0, 0, s, x - x * s, y - y * s);
  function plotCamera(g, t) {
    if (t >= T.dive[0] && t < T.dive[1]) return about(g, HERO.x, HERO.y, S ** (span(t, T.dive[0], T.dive[1] - T.dive[0]) ** 3));
    if (t >= T.settle[0]) return about(g, HERO.x, HERO.y, S ** (1 - enter(span(t, ...T.settle))));
    g.setTransform(1, 0, 0, 1, 0, 0);
  }
  function tableCamera(g, t) {
    let k = 1, m = 1;
    if (t < T.emerge[0] + T.emerge[1]) { const e = enter(span(t, ...T.emerge)); k = K0 ** (1 - e); m = e; }
    if (t >= T.back[0]) { const u = span(t, T.back[0], T.back[1] - T.back[0]) ** 3; k = K0 ** u; m = 1 - u; }
    const cx = TX + TW / 2, cy = TY + TH / 2, px = lerp(HERO.x, cx, m), py = lerp(HERO.y, cy, m);
    const [a, b, d] = T.punch, s = 1 + 0.6 * (camera(span(t, a, d)) - camera(span(t, b, d)));
    const ax = 1118 + 35 * 20, ay = 1388;
    // The punch-in scales about a point that brings the readout to mid-height, with the hidden slots under the table in view; the emerge and the return scale the table about its centre, carried to or from the pick.
    g.setTransform(k * s, 0, 0, k * s, px + (ax - ax * s - cx) * k, py + (ay - ay * s - cy) * k);
  }

  function draw(g, t) {
    const f = Math.round(t * FPS);
    g.setTransform(1, 0, 0, 1, 0, 0);
    g.fillStyle = C.night;
    g.fillRect(0, 0, F.W, F.H);
    const feed = camera(clamp((f - T.feed) / (T.end - T.feed)));
    g.save();
    if (f > T.feed) g.translate(0, -F.H * feed);
    const base = g.getTransform();
    if (t < T.dive[1] || t >= T.back[1]) {
      plotCamera(g, t);
      g.setTransform(base.multiply(g.getTransform()));
      plot(g, t, f);
    } else {
      tableCamera(g, t);
      g.setTransform(base.multiply(g.getTransform()));
      table(g, t, f);
    }
    g.restore();
    if (f > T.feed) {
      const y = Math.round(F.H * (1 - feed));
      g.fillStyle = C.paper;
      g.fillRect(0, y, F.W, F.H);
      g.fillStyle = C.paperInk;
      g.fillRect(X0, y + RULE - 1, W, 2);
    }
  }

  window.BUDGET = {
    /** Draws the chapter on canvas at every seek; resolves once its fonts are in, so the first rendered frame has them. */
    start(canvas) {
      const g = canvas.getContext("2d");
      let last = 0;
      const paint = (local) => { last = local; if (local >= 0 && local < F.chapter("budget").duration) draw(g, local); };
      F.onSeek("budget", paint);
      const fonts = [INTER(120), MONO(500, 40), MONO(500, 32), MONO(500, 24), MONO(400, 24)].map((s) => document.fonts.load(s));
      return Promise.all(fonts).then(() => paint(last));
    },
  };
})();

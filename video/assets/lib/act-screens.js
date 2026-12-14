// Acts ADAPTS and RECOLOURS (bars 50-85): the field streams into one window whose corner the dot drags through six screens as its layout reflows; the six stand in a row and the dot's downbeats flood the palettes.
(function () {
  const F = window.FILM, PT = window.PARTS, S = F.shape, B = F.BEAT, at = F.at, FD = window.FIELD;
  const STREAM = FD.STREAM, ROW = at(62), FOLD = at(86);
  const SCREENS = [
    { w: 1600, h: 1000, r: 24, chrome: "mac", top: 72 },
    { w: 1440, h: 900, r: 8, chrome: "win", top: 72 },
    { w: 1280, h: 860, r: 0, chrome: "tile", top: 32 },
    { w: 1120, h: 800, r: 20, chrome: "web", top: 104 },
    { w: 430, h: 932, r: 104, chrome: "island", top: 104 },
    { w: 412, h: 915, r: 80, chrome: "punch", top: 96 },
  ];
  const DRAG = [STREAM, at(52), at(54), at(56), at(58), at(60)];
  const BLOCKS = [
    { kind: "title", span: 4, h: 56 }, { kind: "ring", span: 1, h: 200 }, { kind: "knob", span: 1, h: 200 }, { kind: "ring", span: 1, h: 200 },
    { kind: "switches", span: 1, h: 200 }, { kind: "chart", span: 2, h: 260 }, { kind: "list", span: 2, h: 260 }, { kind: "slider", span: 2, h: 96 }, { kind: "meter", span: 2, h: 96 },
  ];
  const PAD = 40, GAP = 32, ROW_GAP = 160;
  const CENTRE = [FD.cx(32.5), FD.cy(19.5)];
  const WX = CENTRE[0] - SCREENS[0].w / 2, WY = CENTRE[1] - SCREENS[0].h / 2;

  /** Lays the blocks out in a window of screen s: as many 280-wide columns as fit, at most four; rects relative to its top-left. */
  function layout(s) {
    const inner = s.w - 2 * PAD, cols = F.clamp(Math.floor((inner + GAP) / (280 + GAP)), 1, 4), colW = (inner - (cols - 1) * GAP) / cols;
    const rects = [];
    let y = s.top, rowH = 0, used = 0;
    for (const b of BLOCKS) {
      const span = Math.min(b.span, cols);
      if (used + span > cols) { y += rowH + GAP; used = 0; rowH = 0; }
      rects.push({ x: PAD + used * (colW + GAP), y, w: span * colW + (span - 1) * GAP, h: b.h });
      used += span;
      rowH = Math.max(rowH, b.h);
    }
    return rects;
  }
  const LAYOUTS = SCREENS.map(layout);
  const keys = (f) => SCREENS.map((s, k) => [DRAG[k], f(s, k)]);
  const W = keys((s) => s.w), H = keys((s) => s.h), RAD = keys((s) => s.r);
  const RECT = BLOCKS.map((_, j) => ["x", "y", "w", "h"].map((p) => keys((s, k) => LAYOUTS[k][j][p])));
  const SWITCH = [...Array(40)].map((_, n) => [at(50 + n), n % 2]);

  // The window being dragged: top-left fixed, its bottom-right corner the dot.
  const dragged = (t) => ({ x: WX, y: WY, w: F.steps(W, t, "snap"), h: F.steps(H, t, "snap"), r: Math.max(0, F.steps(RAD, t, "snap")), k: Math.max(0, DRAG.filter((d) => t >= d + B / 4).length - 1) });
  const corner = (t) => { const f = dragged(t); return [f.x + f.w, f.y + f.h]; };

  // The six in a row once the dot has reached the last screen.
  const ROW_Y = WY + SCREENS[5].h / 2;
  const rowX = [];
  SCREENS.reduce((x, s) => { rowX.push(x); return x + s.w + ROW_GAP; }, 0);
  const ROW_W = rowX[5] + SCREENS[5].w, ROW_X0 = WX + SCREENS[5].w / 2 - ROW_W / 2;
  const home = (k) => ({ x: ROW_X0 + rowX[k], y: ROW_Y - SCREENS[k].h / 2 });
  const centreOf = (k) => [home(k).x + SCREENS[k].w / 2, ROW_Y];
  const spread = (k) => ROW + (Math.abs(k - 5) * B) / 3;

  function block(g, kind, x, y, w, h, t, j, P) {
    const cx = x + w / 2, cy = y + h / 2, m = Math.min(w, h);
    if (kind === "title") {
      S.box(g, x + Math.min(w * 0.4, 280) / 2, cy, Math.min(w * 0.4, 280), 22, P.ink, 4);
      if (w > 240) for (let i = 0; i < 3; i++) S.circle(g, x + w - 14 - i * 40, cy, 12, i ? P.muted : P.ink);
    } else if (kind === "ring") PT.progress(g, cx, cy, m * 0.32, 0.2 + 0.75 * F.band(j, t), P, Math.max(8, m * 0.07), P.value);
    else if (kind === "knob") F.scaled(g, cx, cy, m / 340, () => PT.knob(g, cx, cy, 100, 0.12 + 0.76 * F.band(3, t), P, P.ink, P.value));
    else if (kind === "switches") {
      const v = F.steps(SWITCH, t);
      F.scaled(g, cx, cy, Math.min(1, w / 260), () => { PT.toggle(g, cx, cy - 46, 160, 72, v, P, P.ink); PT.toggle(g, cx, cy + 46, 160, 72, 1 - v, P, P.ink); });
    } else if (kind === "chart") {
      const pitch = w / 9;
      PT.bars(g, cx, y + h - 24, [...Array(8)].map((_, i) => (h - 48) * (0.15 + 0.85 * F.band(i, t))), pitch, P, P.value, pitch * 0.6);
    } else if (kind === "list") {
      for (let i = 0; i < 4; i++) {
        const ry = y + 32 + (i * (h - 48)) / 4;
        S.box(g, x + 36, ry, 56, 16, P.ink, 3);
        S.box(g, x + 84 + ((w - 120) * 0.62) / 2, ry, (w - 120) * 0.62, 16, P.muted, 3);
      }
    } else if (kind === "slider") PT.slider(g, cx, cy - 12, w * 0.84, 0.12 + 0.8 * F.band(2, t), P, P.ink, P.value);
    else {
      const n = 16, seg = (w - 40) / n, lit = Math.round(F.band(0, t) * n);
      for (let i = 0; i < n; i++) S.box(g, x + 20 + seg * (i + 0.5), cy, seg - 8, 36, i < lit ? P.value : P.muted);
    }
  }
  function chrome(g, kind, x, y, w, h, P) {
    if (kind === "mac") for (let i = 0; i < 3; i++) S.ring(g, x + 36 + i * 30, y + 36, 9, 3, P.ink);
    else if (kind === "win") {
      S.line(g, x + w - 150, y + 36, x + w - 126, y + 36, 3, P.ink);
      S.frame(g, x + w - 88, y + 36, 20, 20, 3, P.ink);
      S.line(g, x + w - 54, y + 26, x + w - 34, y + 46, 3, P.ink);
      S.line(g, x + w - 54, y + 46, x + w - 34, y + 26, 3, P.ink);
    } else if (kind === "web") { S.box(g, x + 52, y + 50, 24, 24, P.ink, 4); S.box(g, x + w / 2 + 20, y + 50, w * 0.6, 44, P.muted, 22); }
    else if (kind === "island") { S.box(g, x + w / 2, y + 44, 124, 36, P.ink, 18); S.box(g, x + w / 2, y + h - 22, 140, 8, P.ink, 4); }
    else if (kind === "punch") { S.circle(g, x + w / 2, y + 42, 16, P.ink); S.box(g, x + w / 2, y + h - 22, 120, 8, P.ink, 4); }
  }

  /** Draws screen kind k's window at (x, y) of size w x h with its blocks at rects(j); blocks pop from born(j). */
  function screen(g, f, rects, born, t, P) {
    S.box(g, f.x + f.w / 2, f.y + f.h / 2, f.w, f.h, P.sheet, f.r);
    g.save();
    g.beginPath();
    g.roundRect(f.x, f.y, f.w, f.h, Math.min(f.r, f.w / 2, f.h / 2));
    g.clip();
    BLOCKS.forEach((b, j) => {
      const q = F.spring(t - born(j), "pop");
      if (q <= 0) return;
      const r = rects(j), x = f.x + r.x, y = f.y + r.y;
      F.scaled(g, x + r.w / 2, y + r.h / 2, q, () => block(g, b.kind, x, y, r.w, r.h, t, j, P));
    });
    chrome(g, SCREENS[f.k].chrome, f.x, f.y, f.w, f.h, P);
    g.restore();
    S.frame(g, f.x + f.w / 2, f.y + f.h / 2, f.w, f.h, f.k === 2 ? 8 : 4, P.ink, f.r);
  }
  const blockBorn = (j) => STREAM + B * (1 + 0.15 * j);

  function stream(g, t, P) {
    const f = dragged(STREAM + 2 * B);
    for (let r = 0; r < FD.ROWS; r++) for (let c = 0; c < FD.COLS; c++) {
      const t0 = STREAM + (c / FD.COLS) * 1.5 * B, u = F.span(t, t0, t0 + B);
      if (u >= 1) continue;
      const j = (r * FD.COLS + c) % BLOCKS.length, rect = LAYOUTS[0][j], e = F.ease.inOut(u);
      FD.tile(g, c, r, F.lerp(FD.cx(c), f.x + rect.x + rect.w / 2, e), F.lerp(FD.cy(r), f.y + rect.y + rect.h / 2, e), 1 - F.ease.in(u), t, P);
    }
  }

  F.act(STREAM, FOLD, (g, t, P) => {
    if (t < ROW) {
      const f = dragged(t), q = F.spring(t - STREAM, "pop"), [ex, ey] = corner(t);
      F.scaled(g, ex, ey, q, () => screen(g, f, (j) => ({ x: F.steps(RECT[j][0], t, "snap"), y: F.steps(RECT[j][1], t, "snap"), w: F.steps(RECT[j][2], t, "snap"), h: F.steps(RECT[j][3], t, "snap") }), blockBorn, t, P));
      if (t < STREAM + 3 * B) stream(g, t, P);
      return;
    }
    const last = dragged(ROW);
    for (let k = 5; k >= 0; k--) {
      const u = F.spring(t - spread(k), "settle"), h = home(k), fold = 1 - F.ease.in(F.span(t, FOLD - B, FOLD));
      const f = { x: F.lerp(last.x, h.x, u), y: F.lerp(last.y, h.y, u), w: F.lerp(last.w, SCREENS[k].w, u), h: F.lerp(last.h, SCREENS[k].h, u), r: Math.max(0, F.lerp(last.r, SCREENS[k].r, u)), k };
      if (fold <= 0) continue;
      F.scaled(g, f.x + f.w / 2, f.y + f.h / 2, fold, () => screen(g, f, (j) => LAYOUTS[k][j], () => -Infinity, t, P));
    }
  });

  // The dot: the window's corner, hopping in place between drags; then the six in a row, one a bar, each downbeat flooding a palette.
  const [x0, y0] = corner(STREAM);
  F.hops([[at(49, 3), ...FD.HOLE], [STREAM, x0, y0]], { squash: 0.5 });
  DRAG.forEach((d, k) => {
    if (k) F.ride(d, d + B, (t) => { const [x, y] = corner(t); return { x, y }; });
    const [x, y] = corner(DRAG[k] + 2 * B), until = k < 5 ? DRAG[k + 1] : ROW;
    const marks = [];
    for (let s = d + B; s <= until + 1e-6; s += B) marks.push([s, x, y]);
    if (!k) marks.unshift([STREAM, x0, y0]);
    F.hops(marks, { gravity: 0.25, squash: 0.25 });
  });
  const ORDER = [5, 4, 3, 2, 1, 0, 1, 2, 3, 4, 5, 4, 3, 2, 1, 0, 1, 2, 3, 4, 5, 4, 3];
  const stops = [[ROW, ...corner(ROW)], [at(62, 2), ...centreOf(5)], [at(63), ...centreOf(5)], [at(63, 2), ...centreOf(5)]];
  ORDER.forEach((k, n) => { if (n) for (let b = 0; b < 4; b++) stops.push([at(63 + n, b), ...centreOf(k)]); });
  F.hops(stops);

  const ORDERED = window.PALETTES.map((p) => p.id);
  const FLOODS = [...ORDERED.map((id) => F.palette(id, "light", "accent")), ...ORDERED.slice(1).map((id) => F.palette(id, "dark", "accent")), F.palette("orthographic", "dark", "accent")];
  FLOODS.forEach((to, n) => F.flood(at(64 + n), ...centreOf(ORDER[n + 1]), to, B));

  const fit = (k) => Math.min((0.8 * F.W) / SCREENS[k].w, (0.8 * F.H) / SCREENS[k].h);
  F.move(STREAM, STREAM + 2 * B, WX + SCREENS[0].w / 2, WY + SCREENS[0].h / 2, fit(0));
  DRAG.forEach((d, k) => { if (k) F.move(d, d + B, WX + SCREENS[k].w / 2, WY + SCREENS[k].h / 2, fit(k)); });
  F.move(ROW, at(62, 2), ROW_X0 + ROW_W / 2, ROW_Y, (0.92 * F.W) / ROW_W);
  ORDER.forEach((k, n) => { if (n > 1) F.move(at(63 + n) - B, at(63 + n), centreOf(k)[0], ROW_Y, 0.4); });

  window.SCREENS_ACT = { FOLD, centreOf, ROW_Y, LAST: centreOf(ORDER[ORDER.length - 1]) };
})();

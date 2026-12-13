// The projection chapter (bars 28–47): Knob 0301 in third-angle projection (site/js/projection.js), turned by FILM.cutoff; its parts; the 40 components built on it; 1313 FilterSection.
(function () {
  const F = window.FILM, D = window.PROJECTION_DATA, GLYPHS = window.DOTS.GLYPHS;
  const L = F.palette("orthographic", "light");
  const C = { paper: L.background, ink: L.foreground, accent: L.accent, dim: L["muted-foreground"], rule: L.muted, faded: L["chart-4"] };
  const FPS = F.FPS, WIPE = 12 / FPS, PEN1 = 3000, PEN2 = 2000, { enter, move, camera } = F.ease;
  const clamp = F.clamp, lerp = (a, b, k) => a + (b - a) * k, span = (t, a, d) => clamp((t - a) / d + 1e-9);
  const START = F.chapter("projection").start;
  const value = (t) => F.cutoff(START + t), degOf = (v) => -135 + 270 * v;
  const MONO = (s) => `500 ${s}px "ELY Mono"`, TRACK = (s) => 0.04 * s;
  // site/copy.json verbatim: view.front, view.top, view.side.
  const VIEW = { front: "FRONT", top: "TOP", side: "SIDE" };

  // The site's drawing (site/js/projection.js), in its own units.
  const CX = 216, CY = 376, SKIRT = 120, CAP = 88, FACE = 76, RIB = [20, 76, 4], RING = [132, 144], ARC = 168;
  const DEPTH = { skirt: 16, chamfer: 68, face: 80, rib: 86 }, GAP = 56, REACH = 176;
  const TOP = CY - REACH - GAP - DEPTH.rib, SIDE = CX + REACH + GAP + DEPTH.rib, DETENTS = 11, STEP = 27;
  const BASE = { cx: 960, cy: 540, k: 1.35 };

  // Beats in chapter seconds (bar 28 = 0).
  const T = {
    face: 0.5, cap: 0.75, skirt: 1.0, rib: [1.5, 0.2], axes: 1.5, ticks: 2.0, arc: 2.5, board: 3.0,
    construct: 4.0, panel: 4.25, top: 4.5, miter: 4.75, side: 5.0, hatch: 5.5, live: 6.0, labels: [6.0, 6.5, 7.0],
    apart: 8.0, moves: [8.5, 9.0, 9.5, 10.0, 10.5], axis: 11.0, together: 12.0, frontAxes: 12.75, name: 13.0, list: 14.0,
    fade: 17.0, leaders: 17.5, pick: 18.0, render: 20.0, calls: [20.5, 21.0, 21.5, 22.0], callsOut: 24.0, dive: [25.0, 26.0],
    settle: [26.0, 0.8], board2: 27.0, punch: [28.0, 31.2, 0.8], depths: [29.0, 29.5, 30.0, 30.5], depthsOut: 31.0,
    close: 37.0, parts: 37.5, grow: [38.0, 0.6],
  };

  // ---- pen helpers: every line is plotted at pen speed and pen-retracted when it goes.
  function trace(g, pts, p, color, width = 1, dash = null, closed = false) {
    if (p <= 0) return;
    const all = closed ? [...pts, pts[0]] : pts;
    const lens = all.slice(1).map((q, i) => Math.hypot(q[0] - all[i][0], q[1] - all[i][1])), total = lens.reduce((a, b) => a + b, 0);
    let left = p * total;
    g.save();
    g.strokeStyle = color;
    g.lineWidth = width;
    g.lineJoin = "miter";
    if (dash) g.setLineDash(dash);
    g.beginPath();
    g.moveTo(...all[0]);
    for (let i = 0; i < lens.length && left > 0; i++) {
      const f = Math.min(1, left / lens[i]);
      g.lineTo(lerp(all[i][0], all[i + 1][0], f), lerp(all[i][1], all[i + 1][1], f));
      left -= lens[i];
    }
    if (closed && p >= 1) g.closePath();
    g.stroke();
    g.restore();
  }
  function ring(g, x, y, r, p, color, width) {
    if (p <= 0 || r <= 0) return;
    g.save();
    g.strokeStyle = color;
    g.lineWidth = width;
    g.beginPath();
    if (p >= 1) g.arc(x, y, r, 0, 2 * Math.PI);
    else g.arc(x, y, r, -Math.PI / 2, -Math.PI / 2 + p * 2 * Math.PI);
    g.stroke();
    g.restore();
  }
  const pen = (t, a, len, speed = PEN1) => span(t, a, Math.max(len, 1) / speed);
  function word(g, s, x, y, size, color, align = "left") {
    g.font = MONO(size);
    g.letterSpacing = `${TRACK(size)}px`;
    g.textAlign = align;
    g.textBaseline = "alphabetic";
    g.fillStyle = color;
    g.fillText(s, x, y);
  }
  function measure(g, s, size) {
    g.font = MONO(size);
    g.letterSpacing = `${TRACK(size)}px`;
    return g.measureText(s).width - TRACK(size);
  }
  // A word wiped in at a and out at b by a 1px vertical rule; align picks the anchor.
  function wiped(g, t, a, b, s, x, y, size, color, align = "left") {
    if (t < a || (b !== null && t >= b + WIPE)) return;
    const w = measure(g, s, size), x0 = align === "right" ? x - w : align === "center" ? x - w / 2 : x;
    const l = x0 + w * (b === null ? 0 : span(t, b, WIPE)), r = x0 + w * span(t, a, WIPE);
    g.save();
    g.beginPath();
    g.rect(l, y - size, r - l, size * 1.4);
    g.clip();
    word(g, s, x, y, size, color, align);
    g.restore();
    g.fillStyle = C.ink;
    for (const e of [r, l]) if (e > x0 + 0.5 && e < x0 + w - 0.5) g.fillRect(Math.round(e), y - size, 1, size * 1.4);
  }
  function slash(g, x, y) {
    g.save();
    g.fillStyle = C.ink;
    g.translate(x, y);
    g.rotate(-Math.PI / 4);
    g.fillRect(-7, -0.5, 14, 1);
    g.restore();
  }

  // ---- the knob value as a flip-dot readout in the knob's own format ({v:.2}), swept one column per frame.
  const POINT = ["0", "0", "0", "0", "0", "0", "1"], memo = new Map();
  const glyph = (ch) => (ch === "." ? POINT : GLYPHS[ch] ?? GLYPHS[" "]);
  function cells(text, cols) {
    if (memo.has(text)) return memo.get(text);
    const out = new Uint8Array(cols * 7);
    let x = 0;
    for (const ch of text) {
      const rows = glyph(ch), w = rows[0].length;
      rows.forEach((bits, y) => { for (let k = 0; k < w; k++) if (bits[k] === "1" && x + k < cols) out[y * cols + x + k] = 1; });
      x += w + 1;
    }
    memo.set(text, out);
    return out;
  }
  function readout(g, f, x, y, pitch) {
    const cols = 19, radius = pitch * 0.3;
    for (let c = 0; c < cols; c++) {
      const s = f - c, grid = [0, 1, 2, 3, 4].map((j) => cells(value((s - j) / FPS).toFixed(2), cols));
      for (let r = 0; r < 7; r++) {
        const i = r * cols + c;
        let face = grid[0][i], k = 1;
        for (let j = 0; j < 4; j++) {
          if (grid[j][i] === grid[j + 1][i]) continue;
          k = (j + 1) / 4;
          face = k < 0.5 ? grid[j + 1][i] : grid[j][i];
          break;
        }
        g.fillStyle = face ? C.ink : C.rule;
        g.beginPath();
        g.ellipse(x + c * pitch + pitch / 2, y + r * pitch + pitch / 2, radius, Math.max(0.5, radius * Math.abs(Math.cos(k * Math.PI))), 0, 0, Math.PI * 2);
        g.fill();
      }
    }
  }

  // ---- the rib at a value: its corners in site units, as site/js/projection.js computes them.
  function rib(v) {
    const a = (degOf(v) * Math.PI) / 180, u = [Math.sin(a), -Math.cos(a)], n = [Math.cos(a), Math.sin(a)];
    const corners = [[RIB[0], -RIB[2]], [RIB[1], -RIB[2]], [RIB[1], RIB[2]], [RIB[0], RIB[2]]].map(([r, w]) => [CX + u[0] * r + n[0] * w, CY + u[1] * r + n[1] * w]);
    const xs = corners.map((p) => p[0]), ys = corners.map((p) => p[1]);
    const xa = Math.min(...xs), xb = Math.max(...xs), ya = Math.min(...ys), yb = Math.max(...ys);
    const at = (pick) => corners.reduce((best, p) => (pick(p) ? p : best), corners[0]);
    return { a, u, corners, xa, xb, ya, yb, left: at((p) => p[0] === xa), right: at((p) => p[0] === xb), high: at((p) => p[1] === ya), low: at((p) => p[1] === yb) };
  }

  // ---- the front view's parts, each drawn about its own anchor (the knob's centre) at its own scale.
  const PARTS = ["ticks", "skirt", "cap", "face", "rib"];
  function part(g, name, x, y, k, v, p, ribColor) {
    if (name === "ticks") {
      for (let i = 0; i < DETENTS; i++) {
        const a = ((-135 + i * STEP) * Math.PI) / 180, q = clamp(p * DETENTS - i);
        if (q <= 0) continue;
        const s = [x + Math.sin(a) * RING[0] * k, y - Math.cos(a) * RING[0] * k], e = [x + Math.sin(a) * RING[1] * k, y - Math.cos(a) * RING[1] * k];
        trace(g, [s, e], q, C.ink, 1);
      }
    } else if (name === "rib") {
      if (p <= 0) return;
      const r = rib(v);
      g.fillStyle = ribColor;
      g.beginPath();
      r.corners.forEach(([sx, sy], i) => g[i ? "lineTo" : "moveTo"](x + (sx - CX) * k, y + (sy - CY) * k));
      g.closePath();
      g.fill();
    } else {
      const r = { skirt: SKIRT, cap: CAP, face: FACE }[name];
      ring(g, x, y, r * k, p, C.ink, name === "face" ? 1 : 2);
    }
  }
  // The rib's centre relative to the knob's centre, so a part row can place the rib by its own middle.
  const ribMid = (v, k) => { const a = (degOf(v) * Math.PI) / 180, r = ((RIB[0] + RIB[1]) / 2) * k; return [Math.sin(a) * r, -Math.cos(a) * r]; };

  // Where each part's anchor is at t: on the sheet, in a row along the centre line, then reassembled at the left.
  const ROW = { ticks: 410, skirt: 830, cap: 1175, face: 1461, rib: 1666 }, LEFT = { x: 240, y: 540, k: 1 };
  function pose(t, name, sheet, v) {
    if (t < T.apart || t >= T.dive[1]) return { x: sheet.cx, y: sheet.cy, k: sheet.k };
    const order = ["rib", "face", "cap", "skirt", "ticks"].indexOf(name), out = move(span(t, T.moves[order], 0.6));
    // The rib sits on the row by its own middle.
    const [mx, my] = name === "rib" ? ribMid(v, BASE.k) : [0, 0];
    const x = lerp(sheet.cx, ROW[name] - mx, out), y = lerp(sheet.cy, BASE.cy - my, out);
    const back = move(span(t, T.together + PARTS.indexOf(name) * 0.1, 0.6));
    return { x: lerp(x, LEFT.x, back), y: lerp(y, LEFT.y, back), k: lerp(sheet.k, LEFT.k, back) };
  }

  // ---- the sheet's camera: translate and uniform scale over the base layout.
  const RENDER = { x: 96, y: 96, scale: 860 / 1040, crop: [60, 960, 1090, 1040] };
  const R = (cx, cy) => [RENDER.x + cx * RENDER.scale, RENDER.y + cy * RENDER.scale];
  const KNOBS = [[120, 690], [384, 690], [120, 930]], KNOB_R = 104 * RENDER.scale, FACE_R = 75 * RENDER.scale, DIVE = 3;
  const PUNCH = { x: 1331, y: 700, s: 2 };
  const PAN = [-90, 77];
  const panned = (t) => camera(span(t, T.construct, 0.8)) - camera(span(t, T.apart, 0.8)) + (t >= T.dive[1] ? 1 - camera(span(t, T.close, 0.8)) : 0);
  function sheetCam(t) {
    let s = 1, ox = 0, oy = 0;
    const m0 = panned(t), cx0 = BASE.cx + PAN[0] * m0, cy0 = BASE.cy + PAN[1] * m0;
    if (t >= T.settle[0] && t < T.settle[0] + T.settle[1]) {
      const [kx, ky] = R(...KNOBS[0]), s0 = (FACE_R * DIVE) / (SKIRT * BASE.k), e = camera(span(t, ...T.settle));
      s = Math.exp(lerp(Math.log(s0), 0, e));
      ox = lerp(kx, cx0, e) - BASE.cx * s;
      oy = lerp(ky, cy0, e) - BASE.cy * s;
    } else { ox = cx0 - BASE.cx; oy = cy0 - BASE.cy; }
    const [a, b, d] = T.punch, m = camera(span(t, a, d)) - camera(span(t, b, d));
    if (m > 0) { const z = 1 + (PUNCH.s - 1) * m; ox = PUNCH.x * (1 - z) + ox * z; oy = PUNCH.y * (1 - z) + oy * z; s = z; }
    return { s, ox, oy, map: (x, y) => [x * s + ox, y * s + oy] };
  }

  // ---- the three-view sheet: everything but the front view's parts, each element at its own plot progress.
  function sheet(g, t, f, cam, v, on) {
    const k = BASE.k * cam.s, [cx, cy] = cam.map(BASE.cx, BASE.cy);
    const P = (sx, sy) => [cx + (sx - CX) * k, cy + (sy - CY) * k];
    const r = rib(v), out = span(t, T.close, 0.3), early = span(t, T.apart, 0.3);
    const fade = (p) => (t < T.dive[1] ? Math.min(p, 1 - early) : Math.min(on(p), 1 - out));
    const ln = (a, b, at, color = C.ink, dash = null, width = 1) => {
      const pa = P(...a), pb = P(...b);
      trace(g, [pa, pb], fade(pen(t, at, Math.hypot(pb[0] - pa[0], pb[1] - pa[1]))), color, width, dash);
    };
    const poly = (pts, at, width = 2) => {
      const q = pts.map((p) => P(...p)), len = q.reduce((n, p, i) => n + Math.hypot(p[0] - q[(i + 1) % q.length][0], p[1] - q[(i + 1) % q.length][1]), 0);
      trace(g, q, fade(pen(t, at, len, PEN2)), C.ink, width, null, true);
    };
    const centre = [24, 4, 4, 4], construct = [3, 6];

    // Centre lines of the front view; panel edges, hatching and centre lines of TOP and SIDE.
    ln([CX - REACH + 32, CY], [CX + REACH - 32, CY], T.axes, C.dim, centre);
    ln([CX, CY - REACH + 32], [CX, CY + REACH - 32], T.axes, C.dim, centre);
    ln([CX - 152, TOP], [CX + 152, TOP], T.panel);
    ln([SIDE, CY - 152], [SIDE, CY + 152], T.panel);
    ln([CX, TOP - 8], [CX, TOP + DEPTH.rib + 8], T.panel, C.dim, centre);
    ln([SIDE - DEPTH.rib - 8, CY], [SIDE + 8, CY], T.panel, C.dim, centre);
    const hatch = fade(t >= T.hatch ? 1 : 0);
    if (hatch > 0) {
      for (const [x, y, w, h] of [[CX - 152, TOP - 12, 304, 12], [SIDE, CY - 152, 12, 304]]) {
        const [x0, y0] = P(x, y), [x1, y1] = P(x + w, y + h);
        g.save();
        g.beginPath();
        g.rect(x0, y0, (x1 - x0) * hatch, y1 - y0);
        g.clip();
        g.strokeStyle = C.dim;
        g.lineWidth = 1;
        g.beginPath();
        for (let d = -(y1 - y0); d < x1 - x0 + (y1 - y0); d += 8) { g.moveTo(x0 + d, y1); g.lineTo(x0 + d + (y1 - y0), y0); }
        g.stroke();
        g.restore();
      }
    }
    // The top and side silhouettes with their chamfers.
    const top = [[CX - SKIRT, TOP], [CX - SKIRT, TOP + DEPTH.skirt], [CX + SKIRT, TOP + DEPTH.skirt], [CX + SKIRT, TOP]];
    const cap = [[CX - CAP, TOP + DEPTH.skirt], [CX - CAP, TOP + DEPTH.chamfer], [CX - FACE, TOP + DEPTH.face], [CX + FACE, TOP + DEPTH.face], [CX + CAP, TOP + DEPTH.chamfer], [CX + CAP, TOP + DEPTH.skirt]];
    const turn = ([x, y]) => [SIDE - (y - TOP), CY + (x - CX)];
    poly(top, T.top);
    poly(cap, T.top + 0.15);
    poly(top.map(turn), T.side);
    poly(cap.map(turn), T.side + 0.15);
    // Construction: projection lines out of the front view and the 45-degree miter.
    [[SKIRT, DEPTH.skirt], [CAP, DEPTH.chamfer], [FACE, DEPTH.face]].forEach(([rr, depth], i) => {
      const at = T.construct + i * 0.08;
      ln([CX - rr, CY - 4], [CX - rr, TOP + depth + 4], at, C.dim, construct);
      ln([CX + rr, CY - 4], [CX + rr, TOP + depth + 4], at, C.dim, construct);
      ln([CX + 4, CY - rr], [SIDE - depth - 4, CY - rr], at, C.dim, construct);
      ln([CX + 4, CY + rr], [SIDE - depth - 4, CY + rr], at, C.dim, construct);
    });
    [[SKIRT, 0], [SKIRT, DEPTH.skirt], [CAP, DEPTH.chamfer], [FACE, DEPTH.face]].forEach(([half, depth], i) => {
      const at = T.miter + i * 0.05;
      ln([CX + half + 4, TOP + depth], [SIDE - depth, TOP + depth], at, C.dim, construct);
      ln([SIDE - depth, TOP + depth], [SIDE - depth, CY - half - 4], at + 0.1, C.dim, construct);
    });
    ln([SIDE + 8, TOP - 8], [SIDE - DEPTH.rib - 16, TOP + DEPTH.rib + 16], T.miter, C.dim);

    // The live parts: the rib's top and side projections and their projection lines, in the value's accent; the widths dimensioned.
    const live = fade(span(t, T.live, 0.2));
    if (live > 0) {
      g.fillStyle = C.accent;
      const [ta, tb] = [P(r.xa, TOP + DEPTH.face), P(r.xb, TOP + DEPTH.rib)], [sa, sb] = [P(SIDE - DEPTH.rib, r.ya), P(SIDE - DEPTH.face, r.yb)];
      g.fillRect(ta[0], ta[1], (tb[0] - ta[0]) * live, tb[1] - ta[1]);
      g.fillRect(sa[0], sa[1], sb[0] - sa[0], (sb[1] - sa[1]) * live);
      const lines = [[[r.xa, TOP + DEPTH.rib + 4], [r.xa, r.left[1] - 4]], [[r.xb, TOP + DEPTH.rib + 4], [r.xb, r.right[1] - 4]],
        [[r.high[0] + 4, r.ya], [SIDE - DEPTH.rib - 4, r.ya]], [[r.low[0] + 4, r.yb], [SIDE - DEPTH.rib - 4, r.yb]]];
      for (const [a, b] of lines) trace(g, [P(...a), P(...b)], live, C.accent, 1);
      const dimY = TOP + DEPTH.rib + 24, dimX = SIDE - DEPTH.rib - 24;
      trace(g, [P(r.xa, dimY), P(r.xb, dimY)], live, C.ink, 1);
      trace(g, [P(dimX, r.ya), P(dimX, r.yb)], live, C.ink, 1);
      if (live >= 1) {
        for (const p of [P(r.xa, dimY), P(r.xb, dimY), P(dimX, r.ya), P(dimX, r.yb)]) slash(g, ...p);
        const [tx, ty] = P((r.xa + r.xb) / 2, dimY), [sx, sy] = P(dimX, (r.ya + r.yb) / 2);
        const narrow = (r.xb - r.xa) * k < 32, [xb] = P(r.xb, dimY);
        word(g, String(Math.round(r.xb - r.xa)), narrow ? xb + 12 : tx, narrow ? ty + 10 : ty - 12, 28, C.ink, narrow ? "left" : "center");
        const thin = (r.yb - r.ya) * k < 32, [, sa] = P(dimX, r.ya);
        word(g, String(Math.round(r.yb - r.ya)), sx - 12, thin ? sa - 10 : sy + 10, 28, C.ink, "right");
      }
    }
    // The angle: an arc dimension from the left stop to the pointer, its degrees at the middle.
    const arcP = fade(span(t, T.arc, 0.3));
    if (arcP > 0) {
      const d = degOf(v), a0 = ((-135 - 90) * Math.PI) / 180, a1 = ((d - 90) * Math.PI) / 180, rr = ARC * k;
      if (d > -135) {
        g.save();
        g.strokeStyle = C.ink;
        g.lineWidth = 1;
        g.beginPath();
        g.arc(cx, cy, rr, a0, lerp(a0, a1, arcP));
        g.stroke();
        g.restore();
      }
      if (arcP >= 1) {
        for (const e of [-135, d]) { const a = (e * Math.PI) / 180; slash(g, cx + Math.sin(a) * rr, cy - Math.cos(a) * rr); }
        const a = (-135 * Math.PI) / 180, [tx, ty] = [cx + Math.sin(a) * (rr + 16), cy - Math.cos(a) * (rr + 16)];
        word(g, `${Math.round(d + 135)}°`, tx, ty + 24, 28, C.ink, "right");
      }
    }
    // The view names under their views.
    const names = [[VIEW.front, CX, CY + REACH + 40, "center"], [VIEW.top, CX - REACH, TOP + DEPTH.rib / 2 + 10, "left"], [VIEW.side, SIDE - DEPTH.rib / 2, CY + REACH + 40, "center"]];
    names.forEach(([s, x, y, align], i) => {
      const [px, py] = P(x, y), a = t < T.dive[1] ? T.labels[i] : T.dive[1], b = t < T.dive[1] ? T.apart : T.close;
      wiped(g, t, a - (t < T.dive[1] ? 0 : WIPE), b, s, px, py, 32, C.ink, align);
    });
    // The value, in the knob's own format, as a flip-dot readout under the left columns.
    const m0 = panned(t), pitch = 24 * cam.s, [bx, by] = cam.map(96 - PAN[0] * m0, 832 - 7 * 24 - PAN[1] * m0);
    const shown = t < T.dive[1] ? t >= T.board && t < T.apart + WIPE : t >= T.board2 && t < T.close + WIPE;
    if (shown) {
      const a = t < T.dive[1] ? T.board : T.board2, b = t < T.dive[1] ? T.apart : T.close, w = 19 * pitch;
      const l = bx + w * span(t, b, WIPE);
      g.save();
      g.beginPath();
      g.rect(l, by - 4, bx + w - l, 7 * pitch + 8);
      g.clip();
      if (t >= a) readout(g, f, bx, by, pitch);
      g.restore();
    }
    // The depths of the side view, dimensioned one per beat while the camera is in.
    if (t >= T.depths[0] && t < T.depthsOut + WIPE) {
      [["skirt", SKIRT], ["chamfer", CAP], ["face", FACE], ["rib", null]].forEach(([key, half], i) => {
        const at = T.depths[i];
        if (t < at) return;
        const depth = DEPTH[key], y = CY + 128 + i * 16, x = SIDE - depth, from = half === null ? r.yb + 4 : CY + half + 4;
        const q = (1 - span(t, T.depthsOut, 0.3)) * pen(t, at, 200);
        trace(g, [P(x, from), P(x, y + 6)], q, C.ink, 1);
        trace(g, [P(SIDE, y), P(x, y)], q, C.ink, 1);
        if (q >= 1) {
          slash(g, ...P(SIDE, y));
          slash(g, ...P(x, y));
          const [mx, my] = P(x - 6, y);
          word(g, String(depth), mx, my + 10, 28, C.ink, "right");
        }
      });
    }
    return { P, k, cx, cy };
  }

  // ---- the parts of the front view, wherever they are.
  function front(g, t, cam, v) {
    const ribColor = t >= T.pick && t < T.dive[1] ? C.ink : C.accent, gone = span(t, T.parts, 0.3);
    PARTS.forEach((name) => {
      if (t >= T.render && t < T.dive[1]) return;
      const at = { face: T.face, cap: T.cap, skirt: T.skirt, ticks: T.ticks, rib: T.rib[0] + T.rib[1] }[name];
      const r = { skirt: SKIRT, cap: CAP, face: FACE }[name];
      const sheetPose = { cx: cam.map(BASE.cx, BASE.cy)[0], cy: cam.map(BASE.cx, BASE.cy)[1], k: BASE.k * cam.s };
      const { x, y, k } = pose(t, name, sheetPose, v);
      let p = name === "ticks" ? span(t, at, DETENTS * 2 / FPS) : name === "rib" ? (t >= at ? 1 : 0) : pen(t, at, 2 * Math.PI * r * BASE.k, PEN2);
      if (t >= T.dive[1]) p = 1;
      if (name === "skirt") {
        // The skirt is the one line that stays: it opens to the instruments' circle, Ø 480 at the centre.
        const grow = move(span(t, ...T.grow));
        ring(g, x, y, lerp(SKIRT * k, 240, grow), p, C.ink, 2);
        return;
      }
      if (name !== "rib") p = Math.min(p, 1 - gone);
      else if (t >= T.parts) return;
      part(g, name, x, y, k, v, p, ribColor);
    });
    // The accent disc of the mark, stretched into the rib: the value.
    if (t < T.rib[0]) {
      g.fillStyle = C.accent;
      g.beginPath();
      g.arc(BASE.cx, BASE.cy, 12, 0, Math.PI * 2);
      g.fill();
    } else if (t < T.rib[0] + T.rib[1]) {
      const e = enter(span(t, ...T.rib)), [mx, my] = ribMid(value(t), BASE.k), a = (degOf(value(t)) * Math.PI) / 180;
      const len = lerp(24, (RIB[1] - RIB[0]) * BASE.k, e), w = lerp(24, 2 * RIB[2] * BASE.k, e);
      g.save();
      g.translate(BASE.cx + mx * e, BASE.cy + my * e);
      g.rotate(a);
      g.fillStyle = C.accent;
      g.beginPath();
      g.roundRect(-w / 2, -len / 2, w, len, lerp(12, 0, e));
      g.fill();
      g.restore();
    }
  }

  // ---- bars 32–37: the parts in a row on their common centre line, then reassembled at the left beside the 40 components built on the knob.
  function parts(g, t) {
    const q = Math.min(pen(t, T.axis, 1728), 1 - span(t, T.together, 0.3));
    trace(g, [[96, 540], [1824, 540]], q, C.dim, 1, [24, 4, 4, 4]);
    if (t >= T.frontAxes && t < T.render) {
      const p = pen(t, T.frontAxes, 2 * (REACH - 32));
      trace(g, [[LEFT.x - (REACH - 32), 540], [LEFT.x + (REACH - 32), 540]], p, C.dim, 1, [24, 4, 4, 4]);
      trace(g, [[LEFT.x, 540 - (REACH - 32)], [LEFT.x, 540 + (REACH - 32)]], p, C.dim, 1, [24, 4, 4, 4]);
    }
    if (t >= T.name && t < T.render) word(g, `${D.knob[0]} ${D.knob[1]}`, 96, 744, 32, C.ink);
    if (t < T.list || t >= T.render) return;
    const keep = new Set(["0043", "0348", D.section.number]);
    D.users.forEach(([n, name], i) => {
      if (t < T.list + (i * 2) / FPS) return;
      const col = Math.floor(i / 20), row = i % 20, x = col ? 1118 : 534, y = 160 + row * 40;
      const color = n === D.section.number && t >= T.pick ? C.accent : t >= T.fade && !keep.has(n) ? C.faded : C.ink;
      word(g, `${n} ${name}`, x, y, 28, color);
      if (keep.has(n) && t >= T.leaders) {
        const yy = y - 10, path = [[LEFT.x + RING[1] + 8, 540], [510, 540], [510, yy], [526, yy]];
        const len = 118 + Math.abs(yy - 540) + 16;
        trace(g, path, pen(t, T.leaders, len), C.ink, 1);
      }
    });
  }

  // ---- bars 38–40: 1313 FilterSection's real render (iOS, orthographic light) and what it is built from.
  let image = null;
  function render(g, t) {
    if (!image || !image.complete) return;
    const z = t >= T.dive[0] ? Math.exp(Math.log(DIVE) * span(t, T.dive[0], T.dive[1] - T.dive[0]) ** 3) : 1, [kx, ky] = R(...KNOBS[0]);
    const Z = (x, y) => [kx + (x - kx) * z, ky + (y - ky) * z];
    const [x0, y0] = Z(RENDER.x, RENDER.y), [cw, ch] = [RENDER.crop[2] * RENDER.scale * z, RENDER.crop[3] * RENDER.scale * z];
    g.drawImage(image, ...RENDER.crop, x0, y0, cw, ch);
    // 0301 KNOB: every knob in it, ringed in the accent.
    if (t >= T.calls[1]) KNOBS.forEach(([x, y]) => { const [px, py] = Z(...R(x, y)); ring(g, px, py, KNOB_R * z, pen(t, T.calls[1], 2 * Math.PI * KNOB_R, PEN2), C.accent, 2); });
    if (t >= T.callsOut + 0.3) return;
    const out = 1 - span(t, T.callsOut, 0.3), title = `${D.section.number} ${D.section.name}`;
    wiped(g, t, T.render - WIPE, T.callsOut, title, 1118, 124, 40, C.ink);
    const name = (n) => D.section.deps.find(([m]) => m === n).join(" ");
    const callouts = [
      { at: T.calls[0], label: name("0348"), y: R(0, 274)[1], bracket: [RENDER.y, R(0, 548)[1], R(1090, 0)[0] + 12] },
      { at: T.calls[1], label: name("0301"), y: R(0, 690)[1], to: R(384, 690)[0] + KNOB_R },
      { at: T.calls[2], label: name("0043"), y: R(0, 960)[1], to: R(424, 0)[0] },
      { at: T.calls[3], label: name("0098"), y: R(0, 1040)[1] + 12, under: [RENDER.x, R(1090, 0)[0]] },
    ];
    for (const c of callouts) {
      if (t < c.at) continue;
      if (c.under) {
        // The stack holds the whole section: a bracket under it, its leader out to the right.
        const [l, r] = c.under, y = c.y, len = 24 + (r - l) + (1106 - r);
        trace(g, [[l, y - 12], [l, y], [1106, y]], pen(t, c.at, len) * out, C.ink, 1);
        trace(g, [[r, y - 12], [r, y]], pen(t, c.at, 12) * out, C.ink, 1);
      } else if (c.bracket) {
        const [top, bottom, x] = c.bracket, len = bottom - top + 24 + (1106 - x);
        const p = pen(t, c.at, len) * out;
        trace(g, [[x - 12, top], [x, top], [x, bottom], [x - 12, bottom]], p, C.ink, 1);
        trace(g, [[x, c.y], [1106, c.y]], p, C.ink, 1);
      } else {
        trace(g, [[1106, c.y], [c.to, c.y]], pen(t, c.at, 1106 - c.to) * out, C.ink, 1);
      }
      wiped(g, t, c.at - WIPE, T.callsOut, c.label, 1118, c.y + 11, 32, C.ink);
    }
  }

  function draw(g, t) {
    const f = Math.round(t * FPS), v = value(t);
    g.setTransform(1, 0, 0, 1, 0, 0);
    g.fillStyle = C.paper;
    g.fillRect(0, 0, F.W, F.H);
    if (t >= T.render && t < T.dive[1]) return render(g, t);
    const cam = sheetCam(t);
    if (t < T.apart + 0.3 || t >= T.dive[1]) {
      const build = (p) => p;
      sheet(g, t, f, cam, v, t >= T.dive[1] ? () => 1 : build);
    }
    if (t >= T.apart && t < T.render) parts(g, t);
    front(g, t, cam, v);
  }

  window.PROJECTION = {
    /** Draws the chapter on its canvas at every seek; resolves once the fonts and the 1313 render are in. */
    start(canvas) {
      const g = canvas.getContext("2d");
      let last = 0;
      const paint = (local) => { last = local; if (local >= 0 && local < F.chapter("projection").duration) draw(g, local); };
      F.onSeek("projection", paint);
      image = new Image();
      const loaded = new Promise((ok, fail) => { image.onload = ok; image.onerror = () => fail(new Error("projection: cannot load assets/snaps/ios/full/1313.png")); });
      image.src = "assets/snaps/ios/full/1313.png";
      return Promise.all([loaded, ...[MONO(32), MONO(28), MONO(40)].map((s) => document.fonts.load(s))]).then(() => paint(last));
    },
  };
})();

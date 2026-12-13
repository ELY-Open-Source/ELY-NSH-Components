// The mark chapter (bars 20–27): ELY NSH UI on the list's rule, the mark plotted stroke by stroke, then drawn to its own 24-unit grid and reduced to its accent dot.
(function () {
  const F = window.FILM, M = window.MARK;
  const light = F.palette("orthographic", "light");
  const C = { paper: light.background, ink: light.foreground, accent: light.accent, grid: light.muted, dim: light["muted-foreground"] };
  const FPS = F.FPS, WIPE = 12 / FPS, PEN = 3000, PEN2 = 2000, { enter, move, camera } = F.ease;
  const clamp = F.clamp, lerp = (a, b, k) => a + (b - a) * k, span = (t, a, d) => clamp((t - a) / d + 1e-9);
  const WORD = "ELY NSH UI", WORD_FONT = "700 200px Inter", WORD_TRACK = -0.045 * 200, MONO = '500 32px "ELY Mono"', MONO_TRACK = 0.04 * 32;
  // The mark's own numbers (the site header's SVG, assets/lib/mark.js).
  const BOX = 24, BASE_U = M.RING.cy + M.RING.r, STROKE = M.STROKE;

  // The lockup: the mark's body (trapezoid foot and ring) stands on the rule at y 540, its accent dot hangs below; the gap is a third of the mark, as in the header.
  const SIZE = 360, K = SIZE / BOX, GAP = SIZE / 3, RULE = 540;
  let lock = null;
  function layout(g) {
    g.font = WORD_FONT;
    g.letterSpacing = `${WORD_TRACK}px`;
    const word = g.measureText(WORD).width - WORD_TRACK, width = SIZE + GAP + word, x0 = Math.round(960 - width / 2);
    lock = { x0, y0: RULE - BASE_U * K, word, wx: x0 + SIZE + GAP };
  }
  const U = (u, v) => [lock.x0 + u * K, lock.y0 + v * K];

  // Beats in chapter seconds (bar 20 = 0).
  const T = {
    word: 0, trap: 0.5, ring: 1.0, hub: 1.5, dot: 2.0, ruleIn: 3.0, wordOut: 3.5,
    cam1: [4.0, 0.8], vert: 4.5, horiz: 5.0, axes: 5.5, dotAxes: 6.0, box: [6.5, 7.0], cam2: [8.0, 0.8],
    rad: 9.0, stroke: 9.5, dotRad: 10.0, hubRad: 11.0, cam3: [12.0, 0.8], dimsOut: 12.5, gridOut: 13.0, unplot: [13.5, 0.25], hubOut: 14.0, cam4: [14.5, 0.8],
  };

  // The plot progress of the mark at t, stroke by stroke at pen speed; it runs back at the close, leaving the dot.
  function progress(t) {
    const [trap, ring, hub, dot] = M.SPANS;
    const trapLen = M.TRAPEZOID.slice(1).reduce((n, q, i) => n + Math.hypot(q[0] - M.TRAPEZOID[i][0], q[1] - M.TRAPEZOID[i][1]), 0) * K;
    const ringLen = 2 * Math.PI * M.RING.r * K;
    const steps = [[T.trap, trapLen / PEN2, trap], [T.ring, ringLen / PEN2, ring], [T.hub, 0.2, hub], [T.dot, 0.2, dot]];
    let p = 0;
    for (const [a, d, [s0, s1]] of steps) if (t >= a) p = lerp(s0, s1, span(t, a, d));
    return p;
  }

  // The camera: translate and uniform scale; lines are replotted at their own weights at every scale.
  const VIEWS = () => {
    const mid = U(12, 12), focus = U(17.5, 15), dot = U(M.DOT.cx, M.DOT.cy);
    return [
      { s: 1, at: [960, 540] },
      { s: 2.2, at: mid },
      { s: 3.3, at: focus },
      { s: 2.2, at: mid },
      { s: 12 / (M.DOT.r * K), at: dot },
    ];
  };
  function view(t) {
    const v = VIEWS(), moves = [T.cam1, T.cam2, T.cam3, T.cam4];
    let a = { s: 1, at: [960, 540] }, k = 0, from = v[0];
    moves.forEach(([start, d], i) => { if (t >= start) { from = v[i]; a = v[i + 1]; k = camera(span(t, start, d)); } });
    // The scale moves in log space, the point at the frame's centre in step with it.
    return { s: Math.exp(lerp(Math.log(from.s), Math.log(a.s), k)), at: [lerp(from.at[0], a.at[0], k), lerp(from.at[1], a.at[1], k)] };
  }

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
    if (r > x + 0.5 && r < x + w - 0.5) g.fillRect(Math.round(r), top, 1, bottom - top);
    if (l > x + 0.5 && l < x + w - 0.5) g.fillRect(Math.round(l), top, 1, bottom - top);
  }
  function seg(g, [x1, y1], [x2, y2], p, color, width = 1, dash = null) {
    if (p <= 0) return;
    g.save();
    g.strokeStyle = color;
    g.lineWidth = width;
    if (dash) g.setLineDash(dash);
    g.beginPath();
    g.moveTo(x1, y1);
    g.lineTo(lerp(x1, x2, p), lerp(y1, y2, p));
    g.stroke();
    g.restore();
  }
  function label(g, s, x, y, align = "left") {
    g.font = MONO;
    g.letterSpacing = `${MONO_TRACK}px`;
    g.textAlign = align;
    g.textBaseline = "alphabetic";
    g.fillStyle = C.ink;
    g.fillText(s, x, y);
  }

  function draw(g, t) {
    if (!lock) layout(g);
    g.setTransform(1, 0, 0, 1, 0, 0);
    g.fillStyle = C.paper;
    g.fillRect(0, 0, F.W, F.H);
    const cam = view(t), S = (u, v) => { const [x, y] = U(u, v); return [960 + (x - cam.at[0]) * cam.s, 540 + (y - cam.at[1]) * cam.s]; };
    const W = (x, y) => [960 + (x - cam.at[0]) * cam.s, 540 + (y - cam.at[1]) * cam.s];
    const unit = K * cam.s;

    // The grid of the mark's 24-unit box and its centre lines, plotted line by line and pen-retracted at the close.
    const gridOut = span(t, T.gridOut, 0.3);
    for (let i = 0; i <= BOX; i++) {
      const pv = span(t, T.vert + i / FPS, (BOX * unit) / PEN) * (1 - gridOut), ph = span(t, T.horiz + i / FPS, (BOX * unit) / PEN) * (1 - gridOut);
      seg(g, S(i, 0), S(i, BOX), pv, C.grid);
      seg(g, S(0, i), S(BOX, i), ph, C.grid);
    }
    const axis = [24 * 1, 4, 4, 4], over = 1.5;
    const axes = [[[M.RING.cx - M.RING.r - over, M.RING.cy], [M.RING.cx + M.RING.r + over, M.RING.cy], T.axes], [[M.RING.cx, M.RING.cy - M.RING.r - over], [M.RING.cx, M.RING.cy + M.RING.r + over], T.axes + 2 / FPS],
      [[M.DOT.cx - 3.25, M.DOT.cy], [M.DOT.cx + 3.25, M.DOT.cy], T.dotAxes], [[M.DOT.cx, M.DOT.cy - 3.25], [M.DOT.cx, M.DOT.cy + 3.25], T.dotAxes + 2 / FPS]];
    for (const [a, b, at] of axes) {
      const len = Math.hypot(...S(...b).map((v, k) => v - S(...a)[k]));
      seg(g, S(...a), S(...b), span(t, at, len / PEN) * (1 - gridOut), C.dim, 1, axis);
    }

    // The list's rule, the baseline: it holds under the lockup, then draws in to the mark's foot.
    const footL = 0, footR = M.DOT.cx + M.DOT.r;
    const pull = span(t, T.ruleIn, 0.4), rl = lerp(96, U(footL, 0)[0], move(pull)), rr = lerp(1824, U(footR, 0)[0], move(pull));
    const [a, by] = W(rl, RULE), [b] = W(rr, RULE), ruleOut = span(t, T.gridOut, 0.3);
    if (t < T.gridOut + 0.3) {
      g.fillStyle = C.ink;
      const cut = (b - a) * ruleOut;
      g.fillRect(Math.round(a + cut / 2), Math.round(by) - 1, Math.max(0, b - a - cut), 2);
    }

    // The wordmark on the baseline, wiped in on the kick and out before the camera moves in.
    const [wx, wy] = W(lock.wx, RULE - 1);
    if (cam.s === 1) wiped(g, t, T.word, T.wordOut, wx, lock.word, wy - 160, wy + 50, () => {
      g.font = WORD_FONT;
      g.letterSpacing = `${WORD_TRACK}px`;
      g.textAlign = "left";
      g.textBaseline = "alphabetic";
      g.fillStyle = C.ink;
      g.fillText(WORD, wx, wy);
    });

    // The mark itself; at the close its strokes run back to the dot, the hub shrinks last.
    const [mx, my] = S(12, 12), size = SIZE * cam.s;
    const ring = M.SPANS[1];
    if (t < T.unplot[0]) {
      M.draw(g, mx, my, size, progress(t), C.ink, C.accent);
    } else {
      const back = span(t, ...T.unplot), shrink = span(t, T.hubOut, 0.2);
      // Outline and ring run back together; the hub and dot are drawn on their own.
      M.draw(g, mx, my, size, lerp(ring[1], 0, back), C.ink, C.accent);
      const k = size / BOX;
      if (shrink < 1) {
        g.fillStyle = C.ink;
        g.beginPath();
        g.arc(mx + (M.HUB.cx - 12) * k, my + (M.HUB.cy - 12) * k, M.HUB.r * k * (1 - move(shrink)), 0, Math.PI * 2);
        g.fill();
      }
      g.fillStyle = C.accent;
      g.beginPath();
      g.arc(mx + (M.DOT.cx - 12) * k, my + (M.DOT.cy - 12) * k, M.DOT.r * k, 0, Math.PI * 2);
      g.fill();
    }

    // Dimensions: the box, then the ring, its stroke, the dot and the hub; each line plotted, its number landing with it.
    const dimsOut = t >= T.dimsOut;
    if (!dimsOut) {
      const ext = 40, gap = 24;
      [[T.box[0], "h"], [T.box[1], "v"]].forEach(([at, dir]) => {
        if (t < at || t >= T.cam2[0]) return;
        const p = span(t, at, 0.25);
        if (dir === "h") {
          const [x1, y1] = S(0, 0), [x2] = S(BOX, 0), y = y1 - ext;
          seg(g, [x1, y1 - 8], [x1, y - 8], p, C.ink);
          seg(g, [x2, y1 - 8], [x2, y - 8], p, C.ink);
          seg(g, [x1, y], [x2, y], p, C.ink);
          if (p >= 1) { tick(g, x1, y); tick(g, x2, y); label(g, String(BOX), (x1 + x2) / 2, y - 16, "center"); }
        } else {
          const [x1, y1] = S(0, 0), [, y2] = S(0, BOX), x = x1 - ext;
          seg(g, [x1 - 8, y1], [x - 8, y1], p, C.ink);
          seg(g, [x1 - 8, y2], [x - 8, y2], p, C.ink);
          seg(g, [x, y1], [x, y2], p, C.ink);
          if (p >= 1) { tick(g, x, y1); tick(g, x, y2); label(g, String(BOX), x - gap, (y1 + y2) / 2 + 12, "right"); }
        }
      });
      radius(g, t, T.rad, S, M.RING, -Math.PI / 4, String(M.RING.r));
      radius(g, t, T.dotRad, S, M.DOT, Math.PI / 4, String(M.DOT.r));
      radius(g, t, T.hubRad, S, M.HUB, -Math.PI / 2 - 0.35, String(M.HUB.r), (M.RING.r + STROKE) * unit);
      if (t >= T.stroke) {
        // The stroke: a dimension across the ring's band where it crosses its centre line on the left.
        const p = span(t, T.stroke, 0.2), out = M.RING.cx - M.RING.r - STROKE / 2, inn = out + STROKE;
        const [xa, y0] = S(out, M.RING.cy - 1.2), [xb] = S(inn, 0), [, y1] = S(0, M.RING.cy - 3.2);
        seg(g, [xa, y0], [xa, y1 - 8], p, C.ink);
        seg(g, [xb, y0], [xb, y1 - 8], p, C.ink);
        seg(g, [xa - 48, y1], [xb + 48, y1], p, C.ink);
        if (p >= 1) { tick(g, xa, y1); tick(g, xb, y1); label(g, String(STROKE), xa - 56, y1 - 12, "right"); }
      }
    }
  }
  function tick(g, x, y) {
    g.fillStyle = C.ink;
    g.save();
    g.translate(x, y);
    g.rotate(-Math.PI / 4);
    g.fillRect(-8, -0.5, 16, 1);
    g.restore();
  }
  // A radius: a leader from the centre through the circle at angle a, a shoulder, the number after it.
  function radius(g, t, at, S, c, a, text, reach = 0) {
    if (t < at) return;
    const [cx, cy] = S(c.cx, c.cy), [ex, ey] = S(c.cx + Math.cos(a) * c.r, c.cy + Math.sin(a) * c.r);
    const r = Math.hypot(ex - cx, ey - cy), out = Math.max(r + 64, reach), [ox, oy] = [cx + Math.cos(a) * out, cy + Math.sin(a) * out];
    const right = Math.cos(a) >= 0, shoulder = right ? 32 : -32;
    const len = out + 32, p = span(t, at, len / PEN);
    const q = Math.min(1, (p * len) / out), q2 = clamp((p * len - out) / 32);
    seg(g, [cx, cy], [ox, oy], q, C.ink);
    seg(g, [ox, oy], [ox + shoulder, oy], q2, C.ink);
    if (p >= 1) {
      g.fillStyle = C.ink;
      g.beginPath();
      g.arc(ex, ey, 4, 0, Math.PI * 2);
      g.fill();
      label(g, text, ox + shoulder + (right ? 12 : -12), oy + 11, right ? "left" : "right");
    }
  }

  window.MARK_PLOT = {
    /** Draws the chapter on its canvas at every seek; resolves once the fonts are in. */
    start(canvas) {
      const g = canvas.getContext("2d");
      let last = 0;
      const paint = (local) => { last = local; if (local >= 0 && local < F.chapter("mark").duration) draw(g, local); };
      F.onSeek("mark", paint);
      return Promise.all([WORD_FONT, MONO].map((s) => document.fonts.load(s))).then(() => { lock = null; paint(last); });
    },
  };
})();

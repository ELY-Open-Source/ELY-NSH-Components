// Acts MULTIPLIES and 2640 (bars 39-49): the console becomes one tile, 360 then 2,640 tiles ripple out from the dot's landings, and its landings flip the cells of 2640.
(function () {
  const F = window.FILM, S = F.shape, B = F.BEAT, at = F.at;
  const { CX, CY, END, LAST } = window.CONSOLE;
  const COLS = 66, ROWS = 40, PITCH = 64, TILE = 48, HOME = [33, 20], FLIP = 0.12;
  const FIRST = END + B / 2, GROW = at(43), FILL = at(47), STREAM = at(50);
  const cx = (c) => CX + (c - HOME[0]) * PITCH, cy = (r) => CY + (r - HOME[1]) * PITCH;
  const NUMERAL = window.DOTS.compose("2640", COLS, ROWS).cells;
  const inBlock = (c, r) => c >= 21 && c <= 44 && r >= 13 && r <= 27;
  const kind = (c, r) => (c * 7 + r * 13 + ((c * r) % 5)) % 12;

  const born = new Float64Array(COLS * ROWS), flips = new Float64Array(COLS * ROWS).fill(Infinity), presses = new Map();
  for (let r = 0; r < ROWS; r++) for (let c = 0; c < COLS; c++) {
    const d = Math.hypot(c - HOME[0], r - HOME[1]);
    born[r * COLS + c] = c === HOME[0] && r === HOME[1] ? FIRST : inBlock(c, r) ? GROW + (d * B) / 10 : FILL + (Math.max(0, d - 7) * B) / 18;
  }
  const press = (c, r, t) => { const i = Math.round(r) * COLS + Math.round(c); if (!presses.has(i)) presses.set(i, []); presses.get(i).push(t); };

  // The dot: lands where the console implodes, floats on the lone tile through the breakdown, walks the 360, then lands on each digit of 2640.
  F.hops([[at(38, 3), ...LAST], [END, CX, CY]], { squash: 0.5 });
  const float = [END, at(39, 2), at(40), at(40, 2), at(41), at(41, 2), at(42), at(42, 2), GROW].map((t) => { press(...HOME, t); return [t, CX, CY]; });
  F.hops(float.slice(0, -1), { gravity: 0.25, squash: 0.3 });
  F.hops(float.slice(-2), { gravity: 0.25, squash: 0.55 });
  const WALK = [[36, 20], [39, 18], [39, 15], [36, 14], [33, 15], [30, 14], [27, 15], [24, 17], [24, 20], [27, 22], [30, 24], [33, 25], [36, 24], [39, 22], [36, 20], [33, 20], [28, 20], [23, 20], [18, 20]];
  const walk = [[GROW, CX, CY], ...WALK.map(([c, r], k) => { press(c, r, at(43, 1 + k)); return [at(43, 1 + k), cx(c), cy(r)]; })];
  F.hops(walk.slice(0, 16));
  F.hops(walk.slice(15, 17), { squash: 0.55 });
  F.hops(walk.slice(16));
  const DIGITS = [0, 1, 2, 3].map((k) => [12.5 + 12 * k, 19.5]);
  const hole = DIGITS[3], last = WALK[WALK.length - 1];
  F.hops([[at(47, 3), cx(last[0]), cy(last[1])], ...DIGITS.map(([c, r], k) => [at(48, k), cx(c), cy(r)]), ...[1, 2, 3, 4].map((k) => [at(48, 3 + k), cx(hole[0]), cy(hole[1])])]);
  DIGITS.forEach(([dc, dr], k) => {
    for (let r = 0; r < ROWS; r++) for (let c = 8 + 12 * k; c < 18 + 12 * k; c++) {
      if (NUMERAL[r * COLS + c]) flips[r * COLS + c] = at(48, k) + (Math.hypot(c - dc, r - dr) * B) / 28;
    }
  });

  F.move(END, at(40), CX, CY - 40, 1.5);
  F.move(at(40), GROW, CX, CY - 60, 1.9, F.ease.inOut);
  F.move(GROW, at(43, 1), CX - 32, CY, 0.85);
  F.move(FILL, at(47, 1), CX - 32, CY - 32, 0.385);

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

  /** Draws tile (c, r) at (x, y) scaled by k at time t: sheet with its glyph, or ink once its flip has passed half way. */
  function tile(g, c, r, x, y, k, t, P) {
    const i = r * COLS + c, u = F.clamp((t - flips[i]) / FLIP), sx = Math.abs(Math.cos(Math.PI * u));
    const p = presses.get(i), q = p ? Math.max(0, p.reduce((a, s) => a + (t >= s && t - s < 0.6 ? F.swing(t - s, "squash") : 0), 0)) : 0;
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

  F.act(FIRST, STREAM, (g, t, P) => {
    for (let r = 0; r < ROWS; r++) for (let c = 0; c < COLS; c++) {
      const b = born[r * COLS + c];
      if (t >= b) tile(g, c, r, cx(c), cy(r), F.spring(t - b, "pop"), t, P);
    }
  });

  window.FIELD = { COLS, ROWS, PITCH, TILE, STREAM, cx, cy, tile, HOLE: [cx(hole[0]), cy(hole[1])] };
})();

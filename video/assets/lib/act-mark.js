// Acts RETURNS, DRAWS and BRAND (bars 138-159): the machines break into the 2,640 tiles, which settle into the field around the dot; the dot plots the mark as the tiles stream onto its strokes and fuse; it lands at the mark's foot, grows into its dot, and the name and the address arrive.
(function () {
  const F = window.FILM, S = F.shape, B = F.BEAT, at = F.at, FD = window.FIELD, IA = window.INDUSTRY_ACT, MK = window.MARK;
  const [DX, DY] = IA.CENTRE, { COLS, ROWS, PITCH, TILE } = FD, N = COLS * ROWS, K = 80;
  const BREAK = IA.BREAK, FLY = 1.5 * B, FLIGHT = 0.75 * B, PEN = at(141), RING = at(144), HUB = at(148), FUSE = at(148, 1), SOLID = at(148, 2), FOOT = at(149), END = at(159);
  const wx = (u) => DX + (u - 12) * K, wy = (v) => DY + (v - 12) * K;
  const fx = (c) => DX + (c - (COLS - 1) / 2) * PITCH, fy = (r) => DY + (r - (ROWS - 1) / 2) * PITCH;

  // The pen's path in mark units: the trapezoid, then the ring from twelve o'clock.
  const T = MK.TRAPEZOID, RG = MK.RING;
  const edges = T.slice(1).map((q, i) => Math.hypot(q[0] - T[i][0], q[1] - T[i][1]));
  const TRAP = edges.reduce((a, b) => a + b, 0), CIRC = 2 * Math.PI * RG.r, LEN = TRAP + CIRC;
  /** The point s along the path, with its unit normal. */
  function along(s) {
    if (s < TRAP) {
      let i = 0, left = s;
      while (i < edges.length - 1 && left > edges[i]) left -= edges[i++];
      const [a, b] = [T[i], T[i + 1]], dx = (b[0] - a[0]) / edges[i], dy = (b[1] - a[1]) / edges[i];
      return [a[0] + dx * left, a[1] + dy * left, -dy, dx];
    }
    const th = -Math.PI / 2 + (s - TRAP) / RG.r;
    return [RG.cx + RG.r * Math.cos(th), RG.cy + RG.r * Math.sin(th), Math.cos(th), Math.sin(th)];
  }
  const point = (s) => { const [u, v] = along(s); return [wx(u), wy(v)]; };

  // Each tile: where it leaves its machine, its cell in the field, its place on a stroke and when the pen reaches it.
  const ACROSS = 8, ALONG = N / ACROSS, SMALL = 14;
  const from = new Float64Array(N * 2), leave = new Float64Array(N), to = new Float64Array(N * 2), arrive = new Float64Array(N);
  let n = 0;
  for (let c = 0; c < COLS; c++) for (let r = 0; r < ROWS; r++, n++) {
    const i = r * COLS + c, col = Math.min(4, Math.floor((c * 5) / COLS)), row = Math.min(3, Math.floor((r * 4) / ROWS)), m = row * 5 + (row % 2 ? 4 - col : col);
    const [px, py] = IA.place(m);
    from[2 * i] = px + ((c * 5) / COLS - col - 0.5) * 1000;
    from[2 * i + 1] = py + ((r * 4) / ROWS - row - 0.5) * 640;
    leave[i] = IA.breakAt(m);
    const s = ((Math.floor(n / ACROSS) + 0.5) * LEN) / ALONG, w = ((n % ACROSS) - (ACROSS - 1) / 2) * (1.5 / ACROSS), [u, v, nx, ny] = along(s);
    to[2 * i] = wx(u + nx * w);
    to[2 * i + 1] = wy(v + ny * w);
    arrive[i] = s < TRAP ? PEN + Math.ceil((s / TRAP) * 10) * B : RING + Math.ceil(((s - TRAP) / CIRC) * 14) * B;
  }

  // The breath: each landing of the dot in the field sends a ring of squashes out through the tiles.
  const BREATH = [at(138, 2), at(139), at(139, 2), at(140), at(140, 2)], WAVE = 80;
  function ripple(c, r, t) {
    const d = Math.hypot(c - (COLS - 1) / 2, r - (ROWS - 1) / 2) / WAVE;
    let q = 0;
    for (const s of BREATH) if (t >= s + d && t < s + d + 0.6) q += F.swing(t - s - d);
    return 1 - 0.2 * q;
  }

  /** Tile (c, r) at (x, y), turned edge-on by sx, at scale k: the field's face. */
  function face(g, c, r, x, y, sx, k, P) {
    g.save();
    g.translate(x, y);
    g.scale(sx, 1);
    FD.tile(g, c, r, 0, 0, k, 0, P);
    g.restore();
  }
  function tiles(g, t, P) {
    for (let r = 0; r < ROWS; r++) for (let c = 0; c < COLS; c++) {
      const i = r * COLS + c, t0 = leave[i], t1 = arrive[i];
      if (t < t0) continue;
      const k = F.spring(t - t0, "pop"), x = fx(c), y = fy(r);
      if (t < t0 + FLY) { const e = F.ease.inOut((t - t0) / FLY); face(g, c, r, F.lerp(from[2 * i], x, e), F.lerp(from[2 * i + 1], y, e), 1, k, P); continue; }
      if (t < t1 - FLIGHT) { face(g, c, r, x, y, 1, k * ripple(c, r, t), P); continue; }
      const u = F.span(t, t1 - FLIGHT, t1), e = F.ease.inOut(u), px = F.lerp(x, to[2 * i], e), py = F.lerp(y, to[2 * i + 1], e), sx = Math.abs(Math.cos(Math.PI * u));
      const size = F.lerp(TILE, SMALL, e) * (1 + 0.3 * Math.max(0, F.swing(t - t1))) + 8 * F.spring(t - FUSE, "snap");
      if (u < 0.5) face(g, c, r, px, py, sx, size / TILE, P);
      else S.box(g, px, py, size * sx, size, P.ink);
    }
  }

  // The dot: the slam, its breath in the field, the pen's landings along the strokes, the hub, then its place at the foot.
  const CENTRE = [DX, DY], HUBP = [wx(RG.cx), wy(RG.cy)], FOOTP = [wx(MK.DOT.cx), wy(MK.DOT.cy)];
  F.hops([BREAK, ...BREATH].map((t) => [t, ...CENTRE]), { gravity: 0.2, squash: 0.2 });
  const pen = [[at(140, 2), ...CENTRE]];
  for (let j = 0; j <= 10; j++) pen.push([PEN + j * B, ...point(Math.min((j * TRAP) / 10, TRAP - 1e-6))]);
  for (let j = 0; j <= 14; j++) pen.push([RING + j * B, ...point(TRAP + (j * CIRC) / 14)]);
  F.hops(pen, { gravity: 0.5, squash: 0.3 });
  F.hops([[RING + 14 * B, ...point(LEN)], [HUB, ...HUBP], [at(148, 2), ...HUBP], [FOOT, ...FOOTP]], { squash: 0.25 });
  const grown = (t) => F.R + (MK.DOT.r * K - F.R) * F.spring(t - FOOT, "snap");
  for (let b = 149; b < 159; b++) {
    const left = (159 - b) / 10, beats = b < 158 ? [0, 1, 2, 3, 4] : [0, 1, 2, 3];
    F.hops(beats.map((k) => [at(b, k), ...FOOTP]), { gravity: 1.4 * left, squash: 0.05 + 0.15 * left, r: grown });
  }
  F.hops([[at(158, 3), ...FOOTP], [END, ...FOOTP]], { gravity: 0.6, squash: 0.3, r: grown });

  // The lockup at the last camera scale: the name 136 px under the mark, the address 44 px under the name.
  const LAST = 0.24, LOCK = [wx(12.25), wy(12)], NAME_PX = 136 / LAST, URL_PX = 44 / LAST;
  const NAME = { text: "ELY NSH UI", font: `700 ${NAME_PX}px "Inter"`, track: -0.045 * NAME_PX, gap: 0.1 * NAME_PX, base: wy(22.25) + 300 + 0.727 * NAME_PX };
  const URL = { text: "ELYNSH.ELYDORA.COM", font: `500 ${URL_PX}px "ELY Mono"`, track: 0.04 * URL_PX, gap: 0, base: NAME.base + 125 + 0.7 * URL_PX };
  /** Each letter of line at its x, centred on the lockup, kerned against the letter before it: tracking after each letter, a wider gap at each space. */
  function letters(g, line) {
    g.font = line.font;
    const spaces = (i) => line.text.slice(0, i).split(" ").length - 1, n = line.text.length;
    const width = g.measureText(line.text).width + line.track * (n - 1) + line.gap * spaces(n), x0 = LOCK[0] - width / 2;
    return [...line.text].map((ch, i) => { const w = g.measureText(ch).width; return { ch, x: x0 + g.measureText(line.text.slice(0, i + 1)).width - w + line.track * i + line.gap * spaces(i), w }; });
  }
  function words(g, t, P) {
    if (t < at(151) - 0.6) return;
    g.fillStyle = P.ink;
    g.textBaseline = "alphabetic";
    let k = 0;
    for (const { ch, x, w } of letters(g, NAME)) {
      if (ch === " ") continue;
      const land = at(151) + (k++ * B) / 2, fall = land - t;
      if (fall > 0.55) continue;
      const sy = fall > 0 ? 1 : 1 - 0.25 * Math.max(0, F.swing(t - land)), y = NAME.base - (fall > 0 ? 0.5 * 28800 * fall * fall : 0);
      g.save();
      g.translate(x + w / 2, y);
      g.scale(1 / sy, sy);
      g.fillText(ch, -w / 2, 0);
      g.restore();
    }
    letters(g, URL).forEach(({ ch, x, w }, j) => {
      const q = F.spring(t - (at(153) + (j * B) / 4), "snap");
      if (q <= 0) return;
      g.save();
      g.translate(x + w / 2, URL.base - 0.35 * URL_PX);
      g.scale(q, q);
      g.fillText(ch, -w / 2, 0.35 * URL_PX);
      g.restore();
    });
  }

  F.move(at(138, 1), at(139, 2), wx(12.25), wy(13.5), 0.48, F.ease.inOut);
  F.move(at(149, 2), at(151), LOCK[0], (wy(6) + URL.base) / 2, LAST, F.ease.inOut);

  F.act(BREAK, F.DURATION, (g, t, P) => {
    if (t < SOLID) tiles(g, t, P);
    else MK.draw(g, DX, DY, 24 * K, MK.SPANS[1][1], P.ink, P.accent);
    S.circle(g, ...HUBP, MK.HUB.r * K * F.spring(t - HUB, "pop"), P.ink);
    words(g, t, P);
  });
})();

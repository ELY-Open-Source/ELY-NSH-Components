// The twenty industries as flat machines of the base parts, each doing one task over four landings (SPEC ACTS, INDUSTRIES); local coordinates about the centre, within 1000 x 640.
(function () {
  const F = window.FILM, PT = window.PARTS, S = F.shape, B = F.BEAT, R = F.R;
  const range = (n) => [...Array(n).keys()];
  const hash = (n) => (((n * 2654435761) >>> 0) % 1000) / 1000;

  /** The machine's beat at t for a first landing at A: hit index k, step c (0-3), cycle, time since the hit and its spring. */
  function state(t, A) {
    const k = Math.floor((t - A) / B + 1e-6), since = t - (A + k * B);
    return { k, c: ((k % 4) + 4) % 4, cyc: Math.floor(k / 4), since, e: F.spring(since, "snap") };
  }
  /** The state half a beat ahead: parts that travel with the dot arrive as it lands. */
  const ahead = (t, A) => state(t + B / 2, A);
  /** Step i of the cycle: 0 before its hit, springing to 1 at it, springing back to 0 when the next cycle starts. */
  const on = (s, i) => Math.max(0, s.k < 0 ? 0 : i < s.c ? 1 : i === s.c ? s.e : s.cyc > 0 && s.c === 0 ? 1 - s.e : 0);
  /** Where a part on a path of stops is: at stop c, or travelling from the last stop to it. */
  const travel = (s, stops) => (s.k < 0 ? stops[0] : s.c === 0 ? (s.cyc > 0 ? F.lerp(stops[3], stops[0], s.e) : stops[0]) : F.lerp(stops[s.c - 1], stops[s.c], s.e));
  /** Fills a box from its centre to v of its size, clipped to it. */
  function fillIn(g, x, y, w, h, rad, v, colour) {
    if (v <= 0) return;
    g.save();
    g.beginPath();
    g.roundRect(x - w / 2, y - h / 2, w, h, Math.min(rad, w / 2, h / 2));
    g.clip();
    S.box(g, x, y, w * v, h * v, colour, rad * v);
    g.restore();
  }
  const card = (g, x, y, w, h, P, rad = 8) => { S.box(g, x, y, w, h, P.sheet, rad); S.frame(g, x, y, w, h, 4, P.ink, rad); };
  /** A polyline through stops up to the travelling point: the drawn part of a route. */
  function routeTo(s, pts) {
    if (s.k < 0) return [pts[0]];
    if (s.c === 0) return s.cyc > 0 && s.e < 1 ? pts.slice(0, 4) : [pts[0]];
    const out = pts.slice(0, s.c), [a, b] = [pts[s.c - 1], pts[s.c]], f = F.clamp(s.e);
    out.push([F.lerp(a[0], b[0], f), F.lerp(a[1], b[1], f)]);
    return out;
  }
  const M = [];

  // Finance: a live price line scrolling under the dot, which rides its head one tick a beat.
  const price = (j) => 40 - 150 * Math.sin(0.55 * j - 0.6) - 40 * Math.sin(1.7 * j);
  M.push({
    marks: range(4).map((i) => [300, price(i) - R]),
    draw(g, t, A, P) {
      const u = (t - A) / B, k = Math.floor(u), f = u - k, head = F.lerp(price(k), price(k + 1), f), pts = [];
      g.save();
      g.beginPath();
      g.rect(-480, -320, 960, 640);
      g.clip();
      for (let j = k - 11; j <= k; j++) {
        const x = 300 - (u - j) * 72, v = 24 + 56 * hash(j + 99);
        pts.push([x, price(j)]);
        S.box(g, x, 276 - v / 2, 28, v, P.muted);
      }
      pts.push([300, head]);
      S.line(g, -480, head, 480, head, 2, P.dim);
      S.path(g, pts, 6, P.ink);
      g.restore();
      S.line(g, -480, 280, 480, 280, 4, P.ink);
    },
  });

  // Banking: four landings enter the PIN; the card fills ink, approved.
  const PIN = [-180, -60, 60, 180];
  M.push({
    marks: PIN.map((x) => [x, 210]),
    draw(g, t, A, P) {
      const s = state(t, A), ok = on(s, 3), fg = ok > 0.5 ? P.sheet : P.ink;
      card(g, 0, -90, 520, 320, P, 24);
      fillIn(g, 0, -90, 520, 320, 24, ok, P.ink);
      S.frame(g, 0, -90, 520, 320, 4, P.ink, 24);
      S.frame(g, -170, -160, 76, 56, 4, fg, 8);
      range(4).forEach((i) => S.box(g, -168 + i * 104, -40, 80, 14, fg, 3));
      S.box(g, -150, 10, 140, 14, ok > 0.5 ? P.sheet : P.muted, 3);
      PIN.forEach((x, i) => { S.ring(g, x, 210, 40, 4, P.ink); S.circle(g, x, 210, 26 * on(s, i), P.ink); });
    },
  });

  // Commerce: the dot picks three goods into the basket, then lands in it.
  const SHELF = [-330, -90, 150], BASKET = [380, 150];
  const goods = [
    (g, x, y, z, c) => S.circle(g, x, y, z / 2, c),
    (g, x, y, z, c) => S.box(g, x, y, z, z, c),
    (g, x, y, z, c) => S.path(g, [[x - z / 2, y + z / 2], [x, y - z / 2], [x + z / 2, y + z / 2]], 0, null, { closed: true, fill: c }),
  ];
  M.push({
    marks: [...SHELF.map((x) => [x, -180 - R]), [BASKET[0], BASKET[1] - 80 - R]],
    draw(g, t, A, P) {
      const s = state(t, A), [bx, by] = BASKET;
      SHELF.forEach((x, i) => { card(g, x, -80, 200, 200, P); goods[i](g, x, -80, 90, P.ink); });
      range(3).forEach((i) => { const x = bx - 60 + 60 * i; F.scaled(g, x, by + 30, on(s, i), () => goods[i](g, x, by + 30, 52, P.ink)); });
      S.path(g, [[bx - 120, by - 80], [bx - 90, by + 80], [bx + 90, by + 80], [bx + 120, by - 80]], 6, P.ink, { join: "miter", cap: "butt" });
      S.circle(g, bx + 130, by - 120, 26 * on(s, 3), P.ink);
    },
  });

  // Logistics: the parcel's four stops; the track inks behind the dot and the parcel checks in.
  const STOPS = [-390, -130, 130, 390];
  M.push({
    marks: STOPS.map((x) => [x, 60]),
    draw(g, t, A, P) {
      const s = state(t, A), done = on(s, 3);
      S.line(g, STOPS[0], 60, STOPS[3], 60, 10, P.muted);
      S.line(g, STOPS[0], 60, travel(ahead(t, A), STOPS), 60, 10, P.ink);
      STOPS.forEach((x, i) => { S.circle(g, x, 60, 38, P.sheet); S.ring(g, x, 60, 38, 4, P.ink); S.circle(g, x, 60, 24 * on(s, i), P.ink); });
      card(g, 390, -170, 170, 150, P, 4);
      fillIn(g, 390, -170, 170, 150, 4, done, P.ink);
      S.frame(g, 390, -170, 170, 150, 4, P.ink, 4);
      S.line(g, 390, -245, 390, -195, 6, done > 0.5 ? P.sheet : P.ink);
      if (s.c === 3) PT.check(g, 390, -160, 90, P.sheet, F.span(s.since, 0.08, 0.3));
    },
  });

  // Medical: each landing on the trace fires a heartbeat beside the dot.
  const PULSE = [-300, -100, 100, 300];
  M.push({
    marks: PULSE.map((x) => [x + 80, 80 - R]),
    draw(g, t, A, P) {
      const s = state(t, A), pts = [[-480, 80]];
      PULSE.forEach((x, i) => { const h = on(s, i); pts.push([x - 44, 80], [x - 22, 80 + 40 * h], [x, 80 - 280 * h], [x + 22, 80 + 70 * h], [x + 44, 80]); });
      pts.push([480, 80]);
      S.path(g, pts, 6, P.ink, { join: "miter", cap: "butt" });
      PT.progress(g, -380, -230, 56, 0.1 + 0.85 * F.band(0, t), P, 14, P.ink);
    },
  });

  // Education: each landing flips the flashcard; the lesson bar fills a quarter.
  M.push({
    marks: [-150, 150, -150, 150].map((x) => [x, -210 - R]),
    draw(g, t, A, P) {
      const s = state(t, A), u = F.span(s.since, 0, 0.28), face = (s.k + (u >= 0.5 ? 1 : 0)) % 2, sx = Math.abs(Math.cos(Math.PI * u));
      if (sx > 0.01) {
        g.save();
        g.translate(0, -40);
        g.scale(sx, 1);
        card(g, 0, 0, 560, 340, P, 24);
        if (face) PT.check(g, 0, 0, 180, P.ink, 1);
        else { S.box(g, 0, -60, 300, 40, P.ink, 4); S.box(g, 0, 10, 360, 16, P.muted, 3); S.box(g, -40, 50, 280, 16, P.muted, 3); }
        g.restore();
      }
      range(4).forEach((i) => { const x = -240 + 160 * i; S.box(g, x, 250, 140, 20, P.muted, 3); S.box(g, x - 70 + (140 * F.clamp(on(s, i))) / 2, 250, 140 * F.clamp(on(s, i)), 20, P.ink, 3); });
    },
  });

  // SaaS: the dot carries a card from to-do through doing to done, then ticks the column.
  const LANES = [-330, 0, 330], TOP = -250, SLOT = (n) => -150 + n * 100;
  const task = (g, x, y, P) => { card(g, x, y, 240, 76, P); S.box(g, x - 40, y - 12, 120, 12, P.ink, 3); S.box(g, x - 60, y + 14, 80, 12, P.muted, 3); };
  M.push({
    marks: [...LANES.map((x) => [x, SLOT(0) - 38 - R]), [470, TOP - 28 - R]],
    draw(g, t, A, P) {
      const s = state(t, A), v = on(s, 3);
      LANES.forEach((x) => S.box(g, x, TOP, 200, 18, P.ink, 3));
      [[-330, 1], [-330, 2], [0, 1], [330, 1], [330, 2]].forEach(([x, n]) => task(g, x, SLOT(n), P));
      task(g, travel(ahead(t, A), [...LANES, LANES[2]]), SLOT(0), P);
      card(g, 470, TOP, 56, 56, P, 0);
      fillIn(g, 470, TOP, 56, 56, 0, v, P.ink);
      if (v > 0.5) PT.check(g, 470, TOP, 40, P.sheet, 1);
    },
  });

  // Developer tools: the dot branches off main, commits twice and merges back.
  const MAIN = 140, NODES = [[-300, MAIN], [-120, -100], [120, -100], [300, MAIN]];
  M.push({
    marks: NODES,
    draw(g, t, A, P) {
      const s = state(t, A), branch = routeTo(ahead(t, A), NODES);
      S.line(g, -480, MAIN, 480, MAIN, 6, P.ink);
      [-420, -60, 60, 420].forEach((x) => { S.circle(g, x, MAIN, 18, P.sheet); S.ring(g, x, MAIN, 18, 4, P.ink); });
      if (branch.length > 1) S.path(g, branch, 6, P.ink);
      NODES.forEach(([x, y], i) => { S.circle(g, x, y, 34, P.sheet); S.ring(g, x, y, 34, 4, P.ink); S.circle(g, x, y, 22 * on(s, i), P.ink); });
      [1, 2, 3].forEach((i, n) => { const v = F.clamp(on(s, i)); S.box(g, -440, 220 + 36 * n, 20, 20 * v, P.ink); S.box(g, -400 + (300 + 120 * hash(n)) * v / 2, 220 + 36 * n, (300 + 120 * hash(n)) * v, 14, P.muted, 3); });
    },
  });

  // Audio: the dot plays an arpeggio on the keys; the scope follows the note.
  const KEY = (i) => -330 + 110 * i, NOTES = [0, 2, 4, 6];
  M.push({
    marks: NOTES.map((n) => [KEY(n), 150]),
    draw(g, t, A, P) {
      const s = state(t, A), held = s.since < 0.3 ? NOTES[s.c] : -1, wl = 260 - 30 * NOTES[s.c], amp = 30 + 60 * F.band(1, t);
      range(7).forEach((i) => { S.box(g, KEY(i), 60, 104, 360, i === held ? P.ink : P.sheet, 6); S.frame(g, KEY(i), 60, 104, 360, 4, P.ink, 6); });
      [0, 1, 3, 4, 5].forEach((i) => S.box(g, KEY(i) + 55, -20, 60, 200, P.ink, 4));
      S.path(g, range(97).map((j) => [-480 + j * 10, -240 + amp * Math.sin(((j * 10) / wl) * 2 * Math.PI - t * 9)]), 4, P.ink);
    },
  });

  // Video: the playhead runs under the dot; each landing cuts both tracks and the monitor changes shot.
  const CUTS = [-360, -120, 120, 360], CLIPS = [-250, 20, 290];
  const shots = [
    (g, P) => S.circle(g, 0, 0, 80, P.ink),
    (g, P) => S.box(g, 0, 0, 150, 150, P.ink),
    (g, P) => S.path(g, [[-90, 75], [0, -85], [90, 75]], 0, null, { closed: true, fill: P.ink }),
    (g, P) => S.ring(g, 0, 0, 70, 24, P.ink),
  ];
  M.push({
    marks: CUTS.map((x) => [x, 16 - R]),
    draw(g, t, A, P) {
      const s = state(t, A), u = (((t - A) / B) % 4 + 4) % 4, x = Math.min(480, -360 + 240 * u);
      card(g, 0, -170, 480, 270, P, 0);
      g.save();
      g.translate(0, -170);
      g.scale(s.e, s.e);
      shots[(s.k + 1) % 4](g, P);
      g.restore();
      const cuts = [...CLIPS.map((c) => [c, 1]), ...CUTS.map((c, i) => [c, on(s, i)]).filter(([, v]) => v > 0)].sort((a, b) => a[0] - b[0]);
      [[110, 80], [200, 44]].forEach(([y, h]) => {
        let left = -480;
        for (const [c, v] of [...cuts, [480, 0]]) {
          const gap = 16 * F.clamp(v), a = left, b = c - gap / 2;
          if (b > a) { S.box(g, (a + b) / 2, y, b - a, h, P.sheet, 4); S.frame(g, (a + b) / 2, y, b - a, h, 4, P.ink, 4); }
          left = c + gap / 2;
        }
      });
      S.line(g, x, 40, x, 240, 4, P.ink);
      S.path(g, [[x - 20, 16], [x + 20, 16], [x, 40]], 0, null, { closed: true, fill: P.ink });
    },
  });

  // Home: the dot lands in each room in turn and its lamp comes on.
  const ROOMS = [[-220, -140], [220, -140], [220, 140], [-220, 140]];
  M.push({
    marks: ROOMS,
    draw(g, t, A, P) {
      const s = state(t, A);
      S.frame(g, 0, 0, 880, 560, 10, P.ink);
      S.line(g, 0, -280, 0, -60, 10, P.ink);
      S.line(g, 0, 60, 0, 280, 10, P.ink);
      S.line(g, -440, 0, -100, 0, 10, P.ink);
      S.line(g, 100, 0, 440, 0, 10, P.ink);
      ROOMS.forEach(([x, y], i) => {
        const v = on(s, i);
        S.ring(g, x, y, 40, 4, P.ink);
        S.circle(g, x, y, 40 * Math.min(v, 1.2), P.ink);
        if (v > 0) for (let a = 0; a < 8; a++) { const c = Math.cos((a * Math.PI) / 4), n = Math.sin((a * Math.PI) / 4); S.line(g, x + 60 * c, y + 60 * n, x + (60 + 36 * v) * c, y + (60 + 36 * v) * n, 6, P.ink); }
      });
    },
  });

  // Car: the dot puts it in drive, then lands on the dial as the needle climbs.
  const GAUGE = [-140, 30], GR = 230, SPEED = [0, 0.35, 0.65, 0.95];
  const rim = (v) => { const a = PT.knobAngle(v); return [GAUGE[0] + GR * Math.cos(a), GAUGE[1] + GR * Math.sin(a)]; };
  M.push({
    marks: [[340, 150], ...[1, 2, 3].map((i) => rim(SPEED[i]))],
    draw(g, t, A, P) {
      const s = state(t, A), v = Math.max(0, travel(ahead(t, A), SPEED)), a = PT.knobAngle(v), [gx, gy] = GAUGE;
      PT.knob(g, gx, gy, GR, v, P, null, P.ink);
      S.line(g, gx, gy, gx + (GR - 40) * Math.cos(a), gy + (GR - 40) * Math.sin(a), 10, P.ink);
      S.circle(g, gx, gy, 26, P.ink);
      [-150, -50, 50, 150].forEach((y, i) => { card(g, 340, y, 72, 72, P, 0); if (i === 3) fillIn(g, 340, y, 72, 72, 0, on(s, 0), P.ink); });
    },
  });

  // Travel: the dot drives the route from the pickup to the pin; the route inks behind it.
  const ROUTE = [[-400, 180], [-80, 180], [-80, -120], [320, -120]];
  M.push({
    marks: ROUTE,
    draw(g, t, A, P) {
      const s = state(t, A), drive = routeTo(ahead(t, A), ROUTE), pin = on(s, 3);
      for (let x = -400; x <= 400; x += 160) S.line(g, x, -300, x, 300, 2, P.muted);
      for (let y = -240; y <= 240; y += 120) S.line(g, -480, y, 480, y, 2, P.muted);
      S.path(g, ROUTE, 12, P.dim, { join: "miter", cap: "butt" });
      if (drive.length > 1) S.path(g, drive, 12, P.ink, { join: "miter", cap: "butt" });
      S.circle(g, ROUTE[0][0], ROUTE[0][1], 30, P.sheet);
      S.ring(g, ROUTE[0][0], ROUTE[0][1], 30, 6, P.ink);
      const [px, py] = ROUTE[3];
      S.path(g, [[px - 26, py + 20], [px, py + 76], [px + 26, py + 20]], 0, null, { closed: true, fill: P.ink });
      S.circle(g, px, py, 40, P.sheet);
      S.ring(g, px, py, 40, 6, P.ink);
      S.circle(g, px, py, 28 * pin, P.ink);
    },
  });

  // Social: each landing on send posts a message; the reply springs in half a beat later.
  const SEND = [300, 250];
  M.push({
    marks: range(4).map(() => [SEND[0], SEND[1] - 36 - R]),
    draw(g, t, A, P) {
      const s = state(t, A), born = [];
      for (let j = Math.max(0, s.k - 3); j <= s.k; j++) born.push([A + j * B, 1, j], [A + j * B + B / 2, 0, j]);
      const live = born.filter(([b]) => b <= t);
      g.save();
      g.beginPath();
      g.rect(-480, -320, 960, 520);
      g.clip();
      live.forEach(([b, mine, j], n) => {
        const up = live.slice(n + 1).reduce((a, [b2]) => a + F.spring(t - b2, "snap"), 0), y = 150 - 84 * up, k = F.spring(t - b, "pop");
        const w = mine ? 200 + 140 * hash(j) : 260 + 160 * hash(j + 7), x = mine ? 320 - w / 2 : -320 + w / 2;
        F.scaled(g, mine ? 320 : -320, y, k, () => (mine ? S.box(g, x, y, w, 64, P.ink, 32) : card(g, x, y, w, 64, P, 32)));
      });
      g.restore();
      card(g, -40, 250, 560, 80, P, 40);
      S.box(g, -160, 250, 240, 16, P.muted, 3);
      S.circle(g, SEND[0], SEND[1], 36, P.ink);
    },
  });

  // Content: the dot runs the reading bar; the article scrolls a paragraph a landing.
  M.push({
    marks: range(4).map((i) => [-480 + 240 * (i + 1), -284 - R]),
    draw(g, t, A, P) {
      const s = state(t, A), l = ahead(t, A), scroll = 170 * (s.k + s.e);
      const reach = l.k < 0 ? 0 : l.c === 0 && l.cyc > 0 ? F.lerp(4, 1, l.e) : l.c + l.e;
      S.line(g, -480, -280, 480, -280, 8, P.muted);
      S.line(g, -480, -280, -480 + 240 * F.clamp(reach, 0, 4), -280, 8, P.ink);
      g.save();
      g.beginPath();
      g.rect(-480, -240, 960, 560);
      g.clip();
      for (let j = Math.floor(scroll / 170) - 1; j < scroll / 170 + 4; j++) {
        const y = -170 + 170 * j - scroll;
        if (j === 0) { S.box(g, -180, y, 600, 44, P.ink, 4); continue; }
        if (j % 3 === 2) { S.box(g, 0, y + 30, 960, 140, P.muted); continue; }
        [0, 36, 72].forEach((dy, n) => { const w = n === 2 ? 520 : 940 - 60 * hash(j * 3 + n); S.box(g, -480 + w / 2, y - 30 + dy, w, 14, n ? P.muted : P.ink, 3); });
      }
      g.restore();
    },
  });

  // Game: three stomps empty the boss's health bar and it folds flat.
  const FLOOR = 240, BOSS = 120;
  M.push({
    marks: [[BOSS - 70, FLOOR - 260 - R], [BOSS + 70, FLOOR - 260 - R], [BOSS, FLOOR - 260 - R], [-260, FLOOR - R]],
    draw(g, t, A, P) {
      const s = state(t, A), hp = 1 - (on(s, 0) + on(s, 1) + on(s, 2)) / 3, fold = on(s, 3);
      const h = 260 * (1 - 0.85 * Math.min(1, fold)) * (s.c < 3 && s.k >= 0 ? 1 - 0.15 * Math.max(0, F.swing(s.since)) : 1), top = FLOOR - h;
      S.line(g, -480, FLOOR + 2, 480, FLOOR + 2, 4, P.ink);
      card(g, BOSS, FLOOR - h / 2, 260, h, P, 0);
      [-60, 60].forEach((dx) => S.box(g, BOSS + dx, top + h * 0.35, 40, Math.max(6, 40 * (h / 260)), P.ink));
      S.frame(g, 0, -270, 560, 36, 4, P.ink);
      S.box(g, -276 + (552 * F.clamp(hp)) / 2, -270, 552 * F.clamp(hp), 28, P.ink);
    },
  });

  // Industry: the dot opens the valve and rides the rising level in the tank.
  const TANK = { x: 250, y: 20, w: 280, h: 440 }, VALVE = [-250, 170];
  const level = (u, cyc) => (u < 0.5 ? (cyc > 0 ? F.lerp(0.84, 0.12, F.ease.inOut(u / 0.5)) : 0.12) : 0.12 + 0.72 * F.span(u, 0.5, 3.5));
  const surface = (u, cyc) => TANK.y + TANK.h / 2 - level(u, cyc) * TANK.h;
  M.push({
    marks: [[VALVE[0], VALVE[1] - 64 - R], ...[1, 2, 3].map((i) => [TANK.x - 140 + 70 * i, surface(i, 0) - R])],
    draw(g, t, A, P) {
      const s = state(t, A), u = s.k < 0 ? 0 : s.c + s.since / B, lv = level(u, s.cyc), open = on(s, 0) > 0.5, [vx, vy] = VALVE;
      S.line(g, -480, vy - 22, TANK.x - TANK.w / 2, vy - 22, 4, P.ink);
      S.line(g, -480, vy + 22, TANK.x - TANK.w / 2, vy + 22, 4, P.ink);
      if (open) for (let j = 0; j < 10; j++) { const x = -470 + ((j * 60 + (t - A) * 300) % 580); S.box(g, x, vy, 28, 10, P.muted, 3); }
      const bow = [[vx - 44, vy - 34], [vx - 44, vy + 34], [vx + 44, vy - 34], [vx + 44, vy + 34]];
      S.path(g, bow, 4, P.ink, { closed: true, join: "miter", fill: open ? P.ink : P.sheet });
      S.line(g, vx, vy, vx, vy - 52, 6, P.ink);
      S.box(g, vx, vy - 58, 96, 12, P.ink, 3);
      card(g, TANK.x, TANK.y, TANK.w, TANK.h, P, 0);
      S.box(g, TANK.x, TANK.y + TANK.h / 2 - (lv * TANK.h) / 2, TANK.w - 8, lv * TANK.h, P.ink);
      for (let j = 1; j < 8; j++) S.line(g, TANK.x + TANK.w / 2, TANK.y + TANK.h / 2 - (j * TANK.h) / 8, TANK.x + TANK.w / 2 + 24, TANK.y + TANK.h / 2 - (j * TANK.h) / 8, 2, P.ink);
    },
  });

  // Energy: each landing closes a breaker and the house below it lights up.
  const FEED = [-330, -110, 110, 330], PIVOT = -40, BLADE = 90;
  M.push({
    marks: FEED.map((x) => [x, PIVOT - BLADE - R]),
    draw(g, t, A, P) {
      const s = state(t, A);
      S.line(g, -440, -250, 440, -250, 10, P.ink);
      FEED.forEach((x, i) => {
        const v = on(s, i), th = ((1 - Math.min(1.2, v)) * 35 * Math.PI) / 180, lit = v > 0.5;
        S.line(g, x, -250, x, PIVOT - BLADE - 6, 6, P.ink);
        S.line(g, x, PIVOT, x + BLADE * Math.sin(th), PIVOT - BLADE * Math.cos(th), 8, P.ink, "round");
        S.circle(g, x, PIVOT, 10, P.ink);
        S.line(g, x, PIVOT, x, 110, 6, lit ? P.ink : P.muted);
        S.path(g, [[x - 70, 260], [x - 70, 170], [x, 110], [x + 70, 170], [x + 70, 260]], 4, P.ink, { closed: true, join: "miter", fill: lit ? P.ink : P.sheet });
        S.box(g, x, 215, 36, 36, lit ? P.sheet : P.muted);
      });
    },
  });

  // Government: three boxes ticked, then the dot presses the stamp and the form is approved.
  const DOC = [-170, 0], ROWS = [-120, 0, 120], STAMP = [320, 140];
  M.push({
    marks: [...ROWS.map((y) => [-340, y]), STAMP],
    draw(g, t, A, P) {
      const s = state(t, A), v = on(s, 3), k = v > 0 ? 2 - v : 0;
      card(g, DOC[0], DOC[1], 460, 600, P, 0);
      S.box(g, -250, -240, 240, 24, P.ink, 3);
      ROWS.forEach((y, i) => {
        const c = on(s, i);
        card(g, -340, y, 56, 56, P, 0);
        fillIn(g, -340, y, 56, 56, 0, c, P.ink);
        if (c > 0.5) PT.check(g, -340, y, 40, P.sheet, 1);
        S.box(g, -150, y, 260, 16, P.muted, 3);
      });
      S.circle(g, STAMP[0], STAMP[1], 70, P.sheet);
      S.ring(g, STAMP[0], STAMP[1], 70, 6, P.ink);
      S.box(g, STAMP[0], STAMP[1] - 110, 28, 80, P.ink, 4);
      if (k > 0) F.scaled(g, -60, 190, k, () => { S.ring(g, -60, 190, 100, 10, P.ink); S.ring(g, -60, 190, 78, 4, P.ink); S.box(g, -60, 190, 100, 18, P.ink); });
    },
  });

  // AI agent: the dot sends the prompt, then rides the cursor as the answer streams in line by line.
  const LINES = [[-140, 760], [-50, 640], [40, 420]];
  const words = (i, w) => { const out = []; for (let x = 0, j = 0; x < w; j++) { const n = Math.min(w - x, 60 + 100 * hash(i * 31 + j)); out.push([x, n]); x += n + 18; } return out; };
  M.push({
    marks: [[390, 250], ...LINES.map(([y, w]) => [-440 + w + 44, y])],
    draw(g, t, A, P) {
      const s = state(t, A), u = s.k < 0 ? -1 : s.c + s.since / B, sent = on(s, 0);
      F.scaled(g, 400, -250, sent, () => S.box(g, 220, -250, 360, 64, P.ink, 32));
      LINES.forEach(([y, w], i) => {
        const reach = w * F.span(u, i, i + 1);
        for (const [x, n] of words(i, w)) if (x < reach) S.box(g, -440 + x + Math.min(n, reach - x) / 2, y, Math.min(n, reach - x), 20, P.ink, 3);
      });
      card(g, -20, 250, 900, 88, P, 44);
      if (sent < 0.5) S.box(g, -260, 250, 380, 16, P.muted, 3);
      S.circle(g, 390, 250, 34, P.ink);
      S.path(g, [[376, 256], [390, 240], [404, 256]], 4, P.sheet, { cap: "butt", join: "miter" });
    },
  });

  window.INDUSTRIES = M;
})();

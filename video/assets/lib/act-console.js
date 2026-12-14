// Act BUILDS (bars 20-38): the twelve burst into a console whose pads, knobs, faders with meters and chart-recorder trace spring in where the dot lands and play the track; bar 39 it implodes.
(function () {
  const F = window.FILM, PT = window.PARTS, S = F.shape, B = F.BEAT, at = F.at, R = F.R;
  const { BLOCK, SLAM } = window.CONTROLS;
  const CX = BLOCK.x, CY = BLOCK.y, SIX = F.BAR / 16, END = at(39);
  const PAD = { y: CY + 640, pitch: 200, size: 150 }, KNOB = { y: CY - 330, r: 100 }, FADER = { y: CY + 170, len: 360 };
  const WAVE = { y: CY - 760, w: 3200, amp: 150, n: 200, dt: 0.02 };
  const padX = (k) => CX + (k - 7.5) * PAD.pitch, colX = (k) => CX + (k - 3.5) * 400;
  const LIT = [1, 0, 0, 1, 1, 0, 1, 0, 1, 0, 0, 1, 1, 0, 1, 1];
  const range = (n) => [...Array(n).keys()];
  const step = (t) => Math.floor((t - F.T0) / SIX);
  const knobValue = (k, t) => 0.12 + 0.76 * F.band(k, t);
  const faderValue = (k, t) => 0.1 + 0.85 * F.band(7 - k, t);
  const capY = (k, t) => FADER.y + FADER.len / 2 - FADER.len * faderValue(k, t);
  const smooth = (t) => (F.envelope(t) + F.envelope(t - 0.02) + F.envelope(t - 0.04) + F.envelope(t - 0.06)) / 4;

  // Each part springs in when the dot first lands on it.
  const padIn = (k) => at(20, 2) + (k * B) / 2;
  const knobIn = (k) => at(22, 3) + (7 - k) * B;
  const faderIn = (k) => at(24, 3) + k * B;
  const PEN = [CX + WAVE.w / 2, WAVE.y], WAVE_IN = at(27);
  const hits = { pad: range(16).map(() => []), knob: range(8).map(() => []) };

  F.hops([[SLAM, CX, CY], ...range(16).map((k) => { hits.pad[k].push(padIn(k)); return [padIn(k), padX(k), PAD.y]; })]);
  F.hops([[padIn(15), padX(15), PAD.y], ...[7, 6, 5, 4, 3, 2, 1, 0].map((k) => { hits.knob[k].push(knobIn(k)); return [knobIn(k), colX(k), KNOB.y]; })]);
  F.hops([[knobIn(0), colX(0), KNOB.y], ...range(8).map((k) => [faderIn(k), colX(k) - 70, capY(k, faderIn(k))])]);
  hits.knob[7].push(at(26, 3));
  F.hops([[faderIn(7), colX(7) - 70, capY(7, faderIn(7))], [at(26, 3), colX(7), KNOB.y], [WAVE_IN, ...PEN]]);
  F.ride(WAVE_IN, at(28, 3), (t) => ({ x: PEN[0], y: PEN[1], r: R * (1 + 0.4 * smooth(t)) }));

  // Bars 29-38 the console plays: the dot lands on pads, then each knob, each fader, and the pads again as the camera pulls back.
  const PING = [12, 8, 4, 0, 0, 4, 8, 12], tour = [];
  PING.forEach((k, n) => { hits.pad[k].push(at(29, n)); tour.push([at(29, n), padX(k), PAD.y]); });
  [7, 6, 5, 4, 3, 2, 1, 0].forEach((k, n) => { hits.knob[k].push(at(31, n)); tour.push([at(31, n), colX(k), KNOB.y]); });
  range(8).forEach((k) => { const t = at(33, k); tour.push([t, colX(k) - 70, capY(k, t)]); });
  [...PING, ...PING].forEach((k, n) => { hits.pad[k].push(at(35, n)); tour.push([at(35, n), padX(k), PAD.y]); });
  F.hops([[at(28, 3), ...PEN], ...tour]);

  F.move(at(20), at(20, 2), CX - 700, CY + 100, 0.55);
  F.move(at(20, 2), at(20, 3), padX(2), PAD.y - 300, 0.8);
  F.move(at(20, 3), at(22, 1.5), padX(12), PAD.y - 300, 0.8, F.ease.inOut);
  F.move(at(22, 1.5), at(22, 3), colX(6), KNOB.y + 80, 0.8);
  F.move(at(22, 3), at(24, 2), colX(1), KNOB.y + 80, 0.8, F.ease.inOut);
  F.move(at(24, 2), at(24, 3), colX(1), FADER.y - 60, 0.8);
  F.move(at(24, 3), at(26, 2), colX(6), FADER.y - 60, 0.8, F.ease.inOut);
  F.move(at(26, 2), WAVE_IN, CX + 800, WAVE.y + 300, 0.8);
  F.move(WAVE_IN, at(28, 3), CX + 1050, WAVE.y + 220, 1, F.ease.inOut);
  F.move(at(28, 3), at(29, 1), CX, CY - 60, 0.5);
  F.move(at(35), END, CX, CY - 60, 0.12, F.ease.inOut);

  const near = (times, t, kind, span = 0.6) => times.reduce((q, p) => q + (t >= p && t - p < span ? F.swing(t - p, kind) : 0), 0);
  const pop = (t0, t) => F.spring(t - t0, "pop");

  function pads(g, t, P) {
    const s = step(t), live = t >= padIn(15);
    for (let k = 0; k < 16; k++) {
      const k0 = pop(padIn(k), t);
      if (k0 <= 0) continue;
      const fire = live && LIT[k] && s % 16 === k ? F.swing(t - (F.T0 + s * SIX), "pop") : 0;
      const struck = hits.pad[k].some((p) => t >= p && t - p < 0.16);
      const size = PAD.size * k0 * (1 + 0.08 * fire - 0.1 * Math.max(0, near(hits.pad[k], t, "squash")));
      S.box(g, padX(k), PAD.y, size, size, LIT[k] || struck ? P.ink : P.sheet);
      S.frame(g, padX(k), PAD.y, size, size, 4, P.ink);
    }
    if (live) S.box(g, padX(((s % 16) + 16) % 16), PAD.y + PAD.size / 2 + 28, PAD.size, 12, P.ink);
  }
  function knobs(g, t, P) {
    for (let k = 0; k < 8; k++) {
      const k0 = pop(knobIn(k), t);
      if (k0 <= 0) continue;
      const v = knobValue(k, t) * F.clamp(F.spring(t - knobIn(k), "snap"), 0, 2) + 0.2 * near(hits.knob[k], t, "snap");
      F.scaled(g, colX(k), KNOB.y, k0, () => PT.knob(g, colX(k), KNOB.y, KNOB.r, v, P, P.ink, P.ink));
    }
  }
  function faders(g, t, P) {
    for (let k = 0; k < 8; k++) {
      const k0 = pop(faderIn(k), t);
      if (k0 <= 0) continue;
      const x = colX(k);
      F.scaled(g, x, FADER.y, k0, () => {
        PT.fader(g, x - 70, FADER.y, FADER.len, faderValue(k, t), P, P.ink, P.ink);
        PT.meter(g, x + 70, FADER.y, 12, F.band(7 - k, t), P, 56, P.ink);
      });
    }
  }
  function trace(g, t, P) {
    if (t < WAVE_IN) return;
    const q = Math.floor(t / WAVE.dt), frac = t / WAVE.dt - q;
    S.line(g, PEN[0] - WAVE.w, WAVE.y, PEN[0], WAVE.y, 2, P.ink);
    for (let j = 0; j < WAVE.n; j++) {
      const tj = (q - j) * WAVE.dt;
      if (tj < WAVE_IN) break;
      const x = PEN[0] - (j + frac) * (WAVE.w / WAVE.n), h = Math.max(4, WAVE.amp * F.envelope(tj));
      S.box(g, x, WAVE.y, 8, 2 * h, P.ink);
    }
  }

  // Bar 39 every part flies to the centre and shrinks to nothing.
  function implode(g, t, draw) {
    if (t < END) return draw();
    const u = F.ease.in(F.span(t, END, END + B / 2)), k = 1 - u;
    if (k <= 0) return;
    g.save();
    g.translate(CX, CY);
    g.scale(k, k);
    g.translate(-CX, -CY);
    draw();
    g.restore();
  }

  F.act(SLAM, END + B / 2, (g, t, P) => implode(g, t, () => { trace(g, t, P); knobs(g, t, P); faders(g, t, P); pads(g, t, P); }));

  window.CONSOLE = { CX, CY, END, LAST: [padX(12), PAD.y] };
})();

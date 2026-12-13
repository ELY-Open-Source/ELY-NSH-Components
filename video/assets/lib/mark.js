// The site header's logo mark (24-unit box, stroke 1.5) and a plotter that draws it part by part.
(function () {
  const STROKE = 1.5;
  const TRAPEZOID = [[3, 6.75], [3, 17.25], [6.75, 13.5], [6.75, 10.5], [3, 6.75]];
  const RING = { cx: 15.5, cy: 12, r: 5.25 }, HUB = { cx: 15.5, cy: 12, r: 1.5 }, DOT = { cx: 20.5, cy: 20.5, r: 1.75 };
  const edges = TRAPEZOID.slice(1).map((q, i) => Math.hypot(q[0] - TRAPEZOID[i][0], q[1] - TRAPEZOID[i][1]));
  const trapLength = edges.reduce((a, b) => a + b, 0), ringLength = 2 * Math.PI * RING.r, POP = 6;
  const total = trapLength + ringLength + 2 * POP;
  const SPANS = [[0, trapLength], [trapLength, trapLength + ringLength], [trapLength + ringLength, trapLength + ringLength + POP], [total - POP, total]]
    .map(([a, b]) => [a / total, b / total]);
  const local = (p, [a, b]) => Math.min(1, Math.max(0, (p - a) / (b - a)));
  const enter = (x) => (x >= 1 ? 1 : 1 - Math.pow(2, -10 * x));

  /** Draws the mark centred at (x, y), `size` px wide, plotted to progress p (0–1): outline, ring, hub, then the accent dot. */
  function draw(ctx, x, y, size, p, ink, accent) {
    const k = size / 24;
    ctx.save();
    ctx.translate(x - 12 * k, y - 12 * k);
    ctx.scale(k, k);
    ctx.lineWidth = STROKE;
    ctx.lineJoin = "round";
    ctx.lineCap = "round";
    ctx.strokeStyle = ink;
    let left = local(p, SPANS[0]) * trapLength;
    if (left > 0) {
      ctx.beginPath();
      ctx.moveTo(...TRAPEZOID[0]);
      for (let i = 0; i < edges.length && left > 0; i++) {
        const f = Math.min(1, left / edges[i]), [a, b] = [TRAPEZOID[i], TRAPEZOID[i + 1]];
        ctx.lineTo(a[0] + (b[0] - a[0]) * f, a[1] + (b[1] - a[1]) * f);
        left -= edges[i];
      }
      if (left >= 0) ctx.closePath();
      ctx.stroke();
    }
    const ring = local(p, SPANS[1]);
    if (ring > 0) {
      ctx.beginPath();
      ctx.arc(RING.cx, RING.cy, RING.r, -Math.PI / 2, -Math.PI / 2 + ring * 2 * Math.PI);
      ctx.stroke();
    }
    [[HUB, ink, SPANS[2]], [DOT, accent, SPANS[3]]].forEach(([c, colour, span]) => {
      const r = c.r * enter(local(p, span));
      if (r <= 0) return;
      ctx.beginPath();
      ctx.arc(c.cx, c.cy, r, 0, 2 * Math.PI);
      ctx.fillStyle = colour;
      ctx.fill();
    });
    ctx.restore();
  }

  window.MARK = { draw, STROKE, TRAPEZOID, RING, HUB, DOT, SPANS };
})();

// The library's base controls as flat geometry (SPEC OBJECTS), drawn in world units about their centres; a thumb colour of null leaves the thumb to the dot.
(function () {
  const F = window.FILM, S = F.shape, L = 4, HAIR = 2;
  const knobAngle = (v) => ((135 + 270 * v) * Math.PI) / 180;

  const PARTS = {
    knobAngle,
    /** Button 0001: w x h, ink when pressed. */
    button(g, x, y, w, h, pressed, P) {
      S.box(g, x, y, w, h, pressed ? P.ink : P.sheet, 4);
      S.frame(g, x, y, w, h, L, P.ink, 4);
    },
    /** Switch 0043: a pill, its thumb at pos 0 (off) to 1 (on); ink fill past half way. */
    toggle(g, x, y, w, h, pos, P, thumb) {
      const on = pos > 0.5;
      S.box(g, x, y, w, h, on ? P.ink : P.sheet, h / 2);
      S.frame(g, x, y, w, h, L, P.ink, h / 2);
      if (thumb) S.circle(g, x - w / 2 + h / 2 + (w - h) * pos, y, h / 2 - 24, on ? P.sheet : thumb);
    },
    /** Checkbox 0041: a square box; filled and checked when checked. */
    checkbox(g, x, y, size, checked, P, fill = P.ink) {
      S.box(g, x, y, size, size, P.sheet);
      S.frame(g, x, y, size, size, L, P.ink);
      if (!checked) return;
      const k = size - 40;
      S.box(g, x, y, k, k, fill);
      PARTS.check(g, x, y, k, P.sheet, 1);
    },
    /** The check mark drawn to progress p inside a k-wide square. */
    check(g, x, y, k, colour, p) {
      const a = [x - k * 0.3, y + k * 0.02], b = [x - k * 0.08, y + k * 0.24], c = [x + k * 0.32, y - k * 0.22];
      const ab = Math.hypot(b[0] - a[0], b[1] - a[1]), bc = Math.hypot(c[0] - b[0], c[1] - b[1]), d = p * (ab + bc);
      const pts = [a, d < ab ? [a[0] + ((b[0] - a[0]) * d) / ab, a[1] + ((b[1] - a[1]) * d) / ab] : b];
      if (d > ab) pts.push([b[0] + ((c[0] - b[0]) * (d - ab)) / bc, b[1] + ((c[1] - b[1]) * (d - ab)) / bc]);
      if (p > 0) S.path(g, pts, k * 0.12, colour, { cap: "square", join: "miter" });
    },
    /** Slider 0051: a track len long with nine ticks; fill and thumb at v. */
    slider(g, x, y, len, v, P, thumb, fill = P.accent) {
      for (let i = 0; i <= 8; i++) S.line(g, x - len / 2 + (len * i) / 8, y + 24, x - len / 2 + (len * i) / 8, y + 40, HAIR, P.ink);
      S.line(g, x - len / 2, y, x + len / 2, y, L, P.ink);
      S.line(g, x - len / 2, y, x - len / 2 + len * v, y, 8, fill);
      if (thumb) S.circle(g, x - len / 2 + len * v, y, F.R, thumb);
    },
    /** Knob 0301: a ring of radius r, 28 ticks over 270 degrees, the value arc and the pointer at v. */
    knob(g, x, y, r, v, P, thumb, fill = P.accent) {
      for (let i = 0; i <= 27; i++) {
        const a = knobAngle(i / 27), r1 = r + 24, r2 = r + (i % 3 ? 36 : 44);
        S.line(g, x + r1 * Math.cos(a), y + r1 * Math.sin(a), x + r2 * Math.cos(a), y + r2 * Math.sin(a), HAIR, P.ink);
      }
      S.ring(g, x, y, r, L, P.ink);
      if (v > 0) S.arc(g, x, y, r, knobAngle(0), knobAngle(v), 12, fill);
      if (thumb) S.circle(g, x + (r - 48) * Math.cos(knobAngle(v)), y + (r - 48) * Math.sin(knobAngle(v)), F.R, thumb);
    },
    /** SegmentedControl 0033: n square cells; the cell sel is ink. */
    segmented(g, x, y, cell, n, sel, P, thumb) {
      for (let i = 0; i < n; i++) {
        const cx = x + (i - (n - 1) / 2) * cell;
        S.box(g, cx, y, cell, cell, i === sel ? P.ink : P.sheet);
        S.frame(g, cx, y, cell, cell, L, P.ink);
      }
      if (thumb) S.circle(g, x + (sel - (n - 1) / 2) * cell, y, F.R, P.sheet);
    },
    /** Fader 0305: a vertical track len long with ticks; fill and cap at v. */
    fader(g, x, y, len, v, P, thumb, fill = P.accent) {
      for (let i = 0; i <= 8; i++) S.line(g, x - 56, y - len / 2 + (len * i) / 8, x - 32, y - len / 2 + (len * i) / 8, HAIR, P.ink);
      S.line(g, x, y - len / 2, x, y + len / 2, L, P.ink);
      S.line(g, x, y + len / 2, x, y + len / 2 - len * v, 8, fill);
      if (thumb) S.circle(g, x, y + len / 2 - len * v, F.R, thumb);
    },
    /** VuMeter 0320: n segments upward from the bottom; level 0-1 lights them in steps. */
    meter(g, x, y, n, level, P, w = 56, fill = P.ink) {
      const lit = Math.round(F.clamp(level) * n), top = y - (n * 32 - 8) / 2;
      for (let i = 0; i < n; i++) S.box(g, x, top + (n - 1 - i) * 32 + 12, w, 24, i < lit ? fill : P.muted);
    },
    /** ProgressRing 0078: a muted track of radius r and the accent arc to v from twelve o'clock. */
    progress(g, x, y, r, v, P, w = 16, fill = P.accent) {
      S.ring(g, x, y, r, w, P.muted);
      if (v > 0) S.arc(g, x, y, r, -Math.PI / 2, -Math.PI / 2 + v * 2 * Math.PI, w, fill);
    },
    /** Tabs 0166: n label bars pitch apart and the indicator under position ind. */
    tabs(g, x, y, n, pitch, ind, P, fill = P.accent) {
      for (let i = 0; i < n; i++) S.box(g, x + (i - (n - 1) / 2) * pitch, y, 112, 16, P.ink);
      S.line(g, x - (n * pitch) / 2, y + 56, x + (n * pitch) / 2, y + 56, HAIR, P.ink);
      S.box(g, x + (ind - (n - 1) / 2) * pitch, y + 52, 144, 8, fill);
    },
    /** Rating 0054: n rings pitch apart; filled[i] fills ring i. */
    rating(g, x, y, n, pitch, filled, P) {
      for (let i = 0; i < n; i++) {
        const cx = x + (i - (n - 1) / 2) * pitch;
        if (filled[i]) S.circle(g, cx, y, F.R, P.ink);
        else S.ring(g, cx, y, F.R - L / 2, L, P.ink);
      }
    },
    /** BarChart 0213: bars of heights[i] standing on a baseline at y, pitch apart. */
    bars(g, x, y, heights, pitch, P, fill = P.ink, w = 64) {
      const n = heights.length;
      S.line(g, x - (n * pitch) / 2 - 16, y + L / 2, x + (n * pitch) / 2 + 16, y + L / 2, L, P.ink);
      heights.forEach((h, i) => { if (h > 0) S.box(g, x + (i - (n - 1) / 2) * pitch, y - h / 2, w, h, fill); });
    },
  };
  window.PARTS = PARTS;
})();

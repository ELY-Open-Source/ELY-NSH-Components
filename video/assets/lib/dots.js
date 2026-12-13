// The site's 5x7 dot font and board layout (site/js/dots.js), plus a seekable flip-dot renderer.
(function () {
const FONT = {
  A: "01110 10001 10001 11111 10001 10001 10001", B: "11110 10001 10001 11110 10001 10001 11110",
  C: "01110 10001 10000 10000 10000 10001 01110", D: "11100 10010 10001 10001 10001 10010 11100",
  E: "11111 10000 10000 11110 10000 10000 11111", F: "11111 10000 10000 11110 10000 10000 10000",
  G: "01110 10001 10000 10111 10001 10001 01111", H: "10001 10001 10001 11111 10001 10001 10001",
  I: "01110 00100 00100 00100 00100 00100 01110", J: "00111 00010 00010 00010 00010 10010 01100",
  K: "10001 10010 10100 11000 10100 10010 10001", L: "10000 10000 10000 10000 10000 10000 11111",
  M: "10001 11011 10101 10101 10001 10001 10001", N: "10001 10001 11001 10101 10011 10001 10001",
  O: "01110 10001 10001 10001 10001 10001 01110", P: "11110 10001 10001 11110 10000 10000 10000",
  Q: "01110 10001 10001 10001 10101 10010 01101", R: "11110 10001 10001 11110 10100 10010 10001",
  S: "01111 10000 10000 01110 00001 00001 11110", T: "11111 00100 00100 00100 00100 00100 00100",
  U: "10001 10001 10001 10001 10001 10001 01110", V: "10001 10001 10001 10001 10001 01010 00100",
  W: "10001 10001 10001 10101 10101 10101 01010", X: "10001 10001 01010 00100 01010 10001 10001",
  Y: "10001 10001 01010 00100 00100 00100 00100", Z: "11111 00001 00010 00100 01000 10000 11111",
  0: "01110 10001 10011 10101 11001 10001 01110", 1: "00100 01100 00100 00100 00100 00100 01110",
  2: "01110 10001 00001 00010 00100 01000 11111", 3: "11111 00010 00100 00010 00001 10001 01110",
  4: "00010 00110 01010 10010 11111 00010 00010", 5: "11111 10000 11110 00001 00001 10001 01110",
  6: "00110 01000 10000 11110 10001 10001 01110", 7: "11111 00001 00010 00100 01000 01000 01000",
  8: "01110 10001 10001 01110 10001 10001 01110", 9: "01110 10001 10001 01111 00001 00010 01100",
  " ": "00000 00000 00000 00000 00000 00000 00000",
};
const GLYPHS = Object.fromEntries(Object.entries(FONT).map(([c, rows]) => [c, rows.split(" ")]));
const W = 5, H = 7, GAP = 1, LEAD = 2;

const width = (line) => line.length * (W + GAP) - GAP;

/** Lays `text` on a cols x rows board at the largest fitting scale (or `scale`): cells, indicator dots, scale, span. */
function compose(text, cols, rows, { fill = 0.9, tall = 0.8, most = 4, scale: fixed = 0 } = {}) {
  const words = text.split(" ");
  let best = null;
  for (const lines of words.length > 1 ? [[text], words] : [[text]]) {
    const w = Math.max(...lines.map(width)) + GAP * 2, h = lines.length * (H + LEAD) - LEAD;
    const fits = Math.min(most, Math.floor(cols * fill / w), Math.floor(rows * tall / h));
    const scale = fixed ? Math.min(fixed, fits) : fits;
    if (scale >= 1 && (!best || scale > best.scale)) best = { lines, scale, w, h };
  }
  const cells = new Uint8Array(cols * rows);
  if (!best) return { cells, dots: [], scale: 0, span: 0 };
  const { lines, scale, w, h } = best;
  const x0 = Math.floor((cols - w * scale) / 2), y0 = Math.floor((rows - h * scale) / 2);
  lines.forEach((line, n) => {
    [...line].forEach((c, k) => {
      (GLYPHS[c] ?? GLYPHS[" "]).forEach((bits, gy) => {
        for (let gx = 0; gx < W; gx++) {
          if (bits[gx] !== "1") continue;
          for (let sy = 0; sy < scale; sy++) for (let sx = 0; sx < scale; sx++) {
            const x = x0 + (k * (W + GAP) + gx) * scale + sx, y = y0 + (n * (H + LEAD) + gy) * scale + sy;
            if (x >= 0 && x < cols && y >= 0 && y < rows) cells[y * cols + x] = 1;
          }
        }
      });
    });
  });
  const last = lines.length - 1, dots = [];
  const dx = x0 + (width(lines[last]) + GAP) * scale, dy = y0 + (last * (H + LEAD) + H - 1) * scale;
  for (let y = dy; y < dy + scale && y < rows; y++) for (let x = dx; x < dx + scale && x < cols; x++) dots.push(y * cols + x);
  return { cells, dots, scale, span: w - GAP * 2 };
}

  /** Draws a flip-dot board at time t: each dot turns from `from` to `to` on its column's sweep, which starts at t0 and crosses one column every `sweep` seconds; a flip lasts `flip` seconds and shows the disc's edge at mid-turn. */
  function board(g, { cols, rows, x, y, pitch, radius, from, to, t, t0 = 0, sweep = 1 / 120, flip = 4 / 60, on, off }) {
    for (let r = 0; r < rows; r++) for (let c = 0; c < cols; c++) {
      const i = r * cols + c, a = from ? from[i] : 0, b = to ? to[i] : 0;
      const k = a === b ? 1 : Math.min(1, Math.max(0, (t - t0 - c * sweep) / flip));
      const face = k < 0.5 ? a : b, squash = Math.abs(Math.cos(k * Math.PI));
      g.fillStyle = face ? on : off;
      g.beginPath();
      g.ellipse(x + c * pitch + pitch / 2, y + r * pitch + pitch / 2, radius, Math.max(0.5, radius * squash), 0, 0, Math.PI * 2);
      g.fill();
    }
  }

  window.DOTS = { compose, board, GLYPHS, W, H };
})();

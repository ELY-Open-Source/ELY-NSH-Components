// The hero: a flip-dot board that powers up, shows the brand and flips through the library's numbers on scroll.
import { copy, fine, quantize, reduced, role, scrollTo, theme, tick, track, T1, T4 } from "./core.js";
import { compose } from "./dots.js";

const FLIP = 64, BANDS = 6, HOLD = T4, TAU = Math.PI * 2;
// A disc turning edge-on: its width in each quarter of the flip; the face changes at the half.
const TURN = [0.55, 0.12, 0.12, 0.55];
// Dot pitches tried from the style's 8 down, the first that sets the brand and the numbers large enough wins.
const PITCHES = [8, 6, 4];

export function mount(section) {
  const canvas = section.querySelector(".hero-dots"), bar = section.querySelector(".hero-bar");
  const ctx = canvas.getContext("2d");
  const stats = [...section.querySelectorAll(".stat")];
  const texts = [copy("brand"), ...stats.map((s) => s.querySelector(".stat-value").textContent.trim())];
  let cols = 0, rows = 0, pitch = 8, r = 2, ox = 0, oy = 0, width = 0, height = 0;
  let base = new Uint8Array(0), face = base, drawn = base, mark = base, at = new Float64Array(0), probe = at, boards = [];
  let state = 0, bootAt = 0, booted = false, live = false, pointer = -1, last = -1, colors = {};

  const want = (i, now) => base[i] ^ (probe[i] > now ? 1 : 0);

  function paint() {
    colors = [role(canvas, "--ely-led-off"), role(canvas, "--foreground"), role(canvas, "--accent")];
    drawn.fill(255);
    wake();
  }

  function plan(p, margin) {
    const c = Math.floor((width - 2 * margin) / p) + 1, rw = Math.floor((height - 2 * margin) / p) + 1;
    const title = compose(texts[0], c, rw, { most: 8 }), numbers = texts.slice(1).map((t) => compose(t, c, rw, { most: 8 }));
    const scale = Math.min(...numbers.map((n) => n.scale)), widest = Math.max(...numbers.map((n) => n.span));
    return { p, c, rw, scale, good: title.span * title.scale * p >= width * 0.55 && widest * scale * p >= width * 0.6 };
  }

  function layout() {
    const rect = canvas.getBoundingClientRect();
    if (!rect.width || !rect.height || (rect.width === width && rect.height === height)) return;
    width = rect.width;
    height = rect.height;
    const dpr = Math.min(2, devicePixelRatio || 1);
    canvas.width = Math.round(width * dpr);
    canvas.height = Math.round(height * dpr);
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    const left = parseFloat(getComputedStyle(bar).paddingLeft) || 0;
    let chosen;
    for (const p of PITCHES) {
      chosen = plan(p, (left + p / 4) % p + p);
      if (chosen.good) break;
    }
    pitch = chosen.p;
    r = pitch / 4;
    cols = chosen.c;
    rows = chosen.rw;
    ox = oy = (left + r) % pitch + pitch;
    boards = texts.map((t, k) => compose(t, cols, rows, k ? { most: 8, scale: chosen.scale } : { most: 8 }));
    const n = cols * rows;
    base = new Uint8Array(n);
    face = new Uint8Array(n);
    drawn = new Uint8Array(n).fill(255);
    mark = new Uint8Array(n);
    at = new Float64Array(n).fill(Infinity);
    probe = new Float64Array(n);
    pointer = last = -1;
    ctx.clearRect(0, 0, width, height);
    if (booted) show(state, false);
    else base.set(boards[state].cells);
  }

  function show(k, animate) {
    state = k;
    const board = boards[k];
    base.set(board.cells);
    mark.fill(0);
    for (const i of board.dots) base[i] = mark[i] = 1;
    const now = performance.now();
    for (let i = 0; i < base.length; i++) {
      if (!animate || reduced.matches) {
        face[i] = want(i, now);
        at[i] = Infinity;
      } else if (at[i] === Infinity && face[i] !== want(i, now)) at[i] = now + Math.floor((i % cols) / cols * BANDS) * T1;
    }
    stats.forEach((s, i) => (i + 1 === k ? s.setAttribute("aria-current", "true") : s.removeAttribute("aria-current")));
    wake();
  }

  // What a cell shows, packed: bit 0 powered, bits 1-2 colour (off, on, accent), bits 3-5 flip quarter (4 = still).
  function look(i, now, lit) {
    if (i >= lit) return 0;
    if (i === pointer) return 1 | 2 << 1 | 4 << 3;
    let side = face[i], quarter = 4;
    if (at[i] <= now) {
      quarter = Math.min(3, Math.floor((now - at[i]) / FLIP * 4));
      if (quarter >= 2) side ^= 1;
    }
    return 1 | (side ? (mark[i] ? 2 : 1) : 0) << 1 | quarter << 3;
  }

  function draw(i, code) {
    const x = ox + (i % cols) * pitch, y = oy + Math.floor(i / cols) * pitch;
    ctx.clearRect(x - pitch / 2, y - pitch / 2, pitch, pitch);
    if (!(code & 1)) return;
    const quarter = code >> 3;
    ctx.fillStyle = colors[(code >> 1) & 3];
    ctx.beginPath();
    ctx.ellipse(x, y, r * (quarter < 4 ? TURN[quarter] : 1), r, 0, 0, TAU);
    ctx.fill();
  }

  function frame(now) {
    let busy = now < bootAt + T4;
    const lit = busy ? Math.ceil(quantize((now - bootAt) / T4, BANDS) * rows) * cols : face.length;
    for (let i = 0; i < face.length; i++) {
      if (at[i] !== Infinity && now >= at[i] + FLIP) {
        face[i] ^= 1;
        at[i] = Infinity;
      }
      if (at[i] === Infinity && face[i] !== want(i, now)) at[i] = now;
      if (at[i] !== Infinity || probe[i] > now) busy = true;
      const code = look(i, now, lit);
      if (code !== drawn[i]) {
        draw(i, code);
        drawn[i] = code;
      }
    }
    if (busy) return true;
    live = false;
    return false;
  }

  function wake() {
    if (live || !cols) return;
    live = true;
    tick(frame);
  }

  function boot() {
    booted = true;
    if (reduced.matches) return show(state, false);
    face.fill(0);
    bootAt = performance.now();
    wake();
    setTimeout(() => show(state, true), T4);
  }

  // The pointer turns the discs it crosses, along the grid line between two moves, and lights the one under it.
  function probeTo(i) {
    const now = performance.now();
    if (last >= 0 && i >= 0 && !reduced.matches) {
      let x0 = last % cols, y0 = Math.floor(last / cols);
      const x1 = i % cols, y1 = Math.floor(i / cols), dx = Math.abs(x1 - x0), dy = -Math.abs(y1 - y0);
      const sx = x0 < x1 ? 1 : -1, sy = y0 < y1 ? 1 : -1;
      let err = dx + dy;
      while (x0 !== x1 || y0 !== y1) {
        const e2 = 2 * err;
        if (e2 >= dy) { err += dy; x0 += sx; }
        if (e2 <= dx) { err += dx; y0 += sy; }
        probe[y0 * cols + x0] = now + HOLD;
      }
    }
    last = pointer = i;
    wake();
  }
  canvas.addEventListener("pointermove", (e) => {
    if (e.pointerType !== "mouse" || !fine.matches) return;
    const rect = canvas.getBoundingClientRect();
    const x = Math.round((e.clientX - rect.left - ox) / pitch), y = Math.round((e.clientY - rect.top - oy) / pitch);
    const i = x >= 0 && x < cols && y >= 0 && y < rows ? y * cols + x : -1;
    if (i !== pointer) probeTo(i);
  });
  canvas.addEventListener("pointerleave", () => {
    pointer = last = -1;
    wake();
  });

  stats.forEach((s, i) => s.addEventListener("click", () => {
    const top = section.getBoundingClientRect().top + scrollY, span = section.offsetHeight - innerHeight;
    scrollTo(top + span * (i + 1.5) / texts.length);
  }));
  track(section, ({ sticky }) => {
    const k = Math.min(texts.length - 1, Math.floor(sticky * texts.length));
    if (k === state) return;
    if (booted) show(k, true);
    else state = k;
  });
  theme.on(paint);
  new ResizeObserver(layout).observe(canvas);
  layout();
  paint();
  document.fonts.ready.then(boot);
}

// The budget sheet: every scenario's worst frame as one dot, ranked, against the 8.33 ms and 11 ms limits, per target.
import { T1, clamp, copy, data, decode, reduced, role, stepper, theme, tick, visible } from "./core.js";

const TARGETS = ["windows", "macos", "linux"];
const LIMITS = [8.33, 11];
const Y_MAX = 32, Y_MINOR = 2, Y_MAJOR = 8, X_MINOR = 100, X_MAJOR = 500;
const SCAN_STEPS = 16, MOVE_STEPS = 6;
const TOP = 16, BOTTOM = 32, RIGHT = 72, TICK = 4;

export async function mount(section) {
  const root = section.querySelector(".mount");
  root.innerHTML = `
    <div class="budget">
      <div class="budget-side">
        <div class="budget-switch" role="group" aria-label="${copy("section.budget")}">
          ${TARGETS.map((t) => `<button type="button" class="budget-target lamp" data-target="${t}" aria-pressed="false">${copy("target." + t)}</button>`).join("")}
        </div>
        <dl class="budget-readouts">
          <div><dt class="label dim">${copy("budget.scenarios")}</dt><dd class="budget-value" data-key="scenarios"></dd></div>
          <div><dt class="label dim">${copy("budget.pass")}</dt><dd class="budget-value" data-key="pass"></dd></div>
          <div><dt class="label dim">${copy("budget.max")}</dt><dd class="budget-value" data-key="max"><span class="budget-ms"></span><span class="budget-unit label"></span></dd></div>
        </dl>
      </div>
      <div class="budget-plot">
        <canvas tabindex="0" role="slider" aria-label="${copy("budget.max")}" aria-valuemin="1"></canvas>
        <span class="budget-tip label" hidden></span>
      </div>
    </div>`;

  const canvas = root.querySelector("canvas"), ctx = canvas.getContext("2d");
  const tip = root.querySelector(".budget-tip");
  const buttons = [...root.querySelectorAll(".budget-target")];
  const out = { scenarios: root.querySelector('[data-key="scenarios"]'), pass: root.querySelector('[data-key="pass"]'), max: root.querySelector(".budget-ms") };
  const [before, after] = copy("budget.limit", { value: "\u0000" }).split("\u0000");
  root.querySelector(".budget-unit").textContent = (before + after).trim();
  const perf = await data("perf");

  const size = { w: 0, h: 0, dpr: 1, left: 24 };
  const colors = {};
  let target = null, points = [], ys = new Float32Array(0), from = new Float32Array(0);
  let scan = reduced.matches ? 1 : 0, hover = -1, queued = false, seen = false, cancelMove = () => {};

  const plot = () => ({ l: size.left, r: size.w - RIGHT, t: TOP, b: size.h - BOTTOM });
  const yOf = (ms, p) => Math.round(p.b - Math.min(ms, Y_MAX) / Y_MAX * (p.b - p.t));
  const xOf = (i, p) => Math.round(p.l + (points.length > 1 ? i / (points.length - 1) : 0) * (p.r - p.l - 1));

  function paint() {
    queued = false;
    const { w, h, dpr } = size, p = plot();
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, w, h);
    ctx.font = `500 12px ${colors.mono}`;
    ctx.fillStyle = colors.fg;
    ctx.fillRect(p.l, p.t, 1, p.b - p.t + 1);
    ctx.fillRect(p.l, p.b, p.r - p.l, 1);
    ctx.textAlign = "right";
    ctx.textBaseline = "middle";
    for (let v = 0; v <= Y_MAX; v += Y_MINOR) {
      const y = yOf(v, p), major = v % Y_MAJOR === 0;
      ctx.fillStyle = major ? colors.fg : colors.dim;
      ctx.fillRect(p.l - (major ? 2 * TICK : TICK), y, major ? 2 * TICK : TICK, 1);
      if (major && v) ctx.fillText(String(v), p.l - 2 * TICK - 4, y);
    }
    ctx.textAlign = "center";
    ctx.textBaseline = "top";
    for (let k = X_MINOR; k < points.length; k += X_MINOR) {
      const x = xOf(k - 1, p), major = k % X_MAJOR === 0;
      ctx.fillStyle = major ? colors.fg : colors.dim;
      ctx.fillRect(x, p.b + 1, 1, major ? 2 * TICK : TICK);
      if (major) ctx.fillText(String(k), x, p.b + 2 * TICK + 6);
    }
    ctx.textAlign = "left";
    ctx.textBaseline = "middle";
    LIMITS.forEach((ms, k) => {
      const y = yOf(ms, p);
      ctx.fillStyle = colors.fg;
      if (k) for (let x = p.l; x < p.r; x += 6) ctx.fillRect(x, y, 3, 1);
      else ctx.fillRect(p.l, y, p.r - p.l, 1);
      ctx.fillText(copy("budget.limit", { value: ms }), p.r + 12, y + (k ? -6 : 6));
    });

    const shown = Math.round(scan * points.length);
    for (const pass of [1, 0]) {
      ctx.fillStyle = pass ? colors.dim : colors.accent;
      ctx.beginPath();
      for (let i = 0; i < shown; i++) {
        if (points[i][1] !== pass) continue;
        const x = xOf(i, p);
        if (ys[i] > Y_MAX) {
          ctx.moveTo(x - 3, p.t - 2);
          ctx.lineTo(x, p.t - 8);
          ctx.lineTo(x + 3, p.t - 2);
          ctx.closePath();
        } else {
          const y = yOf(ys[i], p);
          ctx.moveTo(x + 1.5, y);
          ctx.arc(x, y, 1.5, 0, 2 * Math.PI);
        }
      }
      ctx.fill();
    }
    if (scan < 1) {
      ctx.fillStyle = colors.accent;
      ctx.fillRect(Math.round(p.l + scan * (p.r - p.l)), p.t, 1, p.b - p.t);
    }
    if (hover >= 0 && scan === 1) {
      const x = xOf(hover, p), y = ys[hover] > Y_MAX ? p.t : yOf(ys[hover], p);
      ctx.fillStyle = colors.fg;
      ctx.fillRect(x, p.t, 1, p.b - p.t);
      ctx.fillRect(p.l, y, p.r - p.l, 1);
      ctx.fillStyle = colors.bg;
      ctx.fillRect(x - 4, y - 4, 9, 9);
      ctx.fillStyle = points[hover][1] ? colors.fg : colors.accent;
      ctx.fillRect(x - 3, y - 3, 7, 7);
      const flip = x > (p.l + p.r) / 2;
      tip.style.transform = `translate(${flip ? x - 12 : x + 12}px, ${Math.max(p.t, y - 28)}px) translateX(${flip ? "-100%" : "0"})`;
    }
  }
  const draw = () => {
    if (queued) return;
    queued = true;
    tick(() => { paint(); return false; });
  };

  function readColors() {
    colors.fg = role(canvas, "--foreground");
    colors.dim = role(canvas, "--muted-foreground");
    colors.accent = role(canvas, "--accent");
    colors.bg = role(canvas, "--background");
    colors.mono = role(canvas, "--mono");
  }
  function resize() {
    const rect = canvas.getBoundingClientRect();
    size.dpr = devicePixelRatio || 1;
    size.w = Math.round(rect.width);
    size.h = Math.round(rect.height);
    size.left = parseFloat(getComputedStyle(canvas).getPropertyValue("--axis")) || 24;
    canvas.width = Math.round(size.w * size.dpr);
    canvas.height = Math.round(size.h * size.dpr);
    paint();
  }

  const fixed = (ms) => ms.toFixed(2);
  function showMax() {
    const t = perf.targets[target];
    const ms = hover >= 0 ? points[hover][0] : t.median;
    out.max.textContent = fixed(ms);
    out.max.parentElement.classList.toggle("alert", hover >= 0 ? !points[hover][1] : ms > LIMITS[0]);
    if (hover < 0) {
      tip.hidden = true;
      canvas.removeAttribute("aria-valuenow");
      canvas.removeAttribute("aria-valuetext");
      return;
    }
    tip.textContent = perf.names[points[hover][2]];
    tip.hidden = false;
    canvas.setAttribute("aria-valuenow", String(hover + 1));
    canvas.setAttribute("aria-valuetext", `${tip.textContent} ${copy("budget.limit", { value: fixed(ms) })}`);
  }
  function setHover(i) {
    i = i < 0 || !points.length ? -1 : clamp(i, 0, points.length - 1);
    if (i === hover) return;
    hover = i;
    showMax();
    draw();
  }

  function choose(next) {
    if (next === target) return;
    const old = points, oldYs = ys;
    target = next;
    const t = perf.targets[target];
    points = t.points;
    ys = new Float32Array(points.length);
    from = new Float32Array(points.length);
    for (let i = 0; i < points.length; i++) {
      ys[i] = points[i][0];
      from[i] = old.length ? oldYs[Math.round(i / Math.max(1, points.length - 1) * (old.length - 1))] : ys[i];
    }
    hover = -1;
    buttons.forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.target === target)));
    canvas.setAttribute("aria-valuemax", String(points.length));
    for (const [el, value] of [[out.scenarios, t.scenarios], [out.pass, t.pass]]) {
      if (seen) decode(el, String(value), 4);
      else el.textContent = String(value);
    }
    out.pass.parentElement.classList.toggle("alert", t.pass < t.scenarios / 2);
    showMax();
    cancelMove();
    if (!old.length || scan < 1) {
      draw();
      return;
    }
    const to = ys.slice();
    cancelMove = stepper(MOVE_STEPS, T1, (k) => {
      for (let i = 0; i < ys.length; i++) ys[i] = from[i] + (to[i] - from[i]) * k;
      draw();
    });
  }

  buttons.forEach((b) => b.addEventListener("click", () => choose(b.dataset.target)));
  canvas.addEventListener("pointermove", (e) => {
    const p = plot(), x = e.offsetX;
    if (x < p.l - 8 || x > p.r + 8 || scan < 1) return setHover(-1);
    setHover(Math.round((x - p.l) / (p.r - p.l) * (points.length - 1)));
  });
  canvas.addEventListener("pointerleave", () => setHover(-1));
  canvas.addEventListener("blur", () => setHover(-1));
  canvas.addEventListener("keydown", (e) => {
    const big = Math.max(1, Math.round(points.length / 20));
    const moves = { ArrowRight: 1, ArrowUp: 1, ArrowLeft: -1, ArrowDown: -1, PageUp: big, PageDown: -big };
    let i;
    if (e.key === "Home") i = 0;
    else if (e.key === "End") i = points.length - 1;
    else if (e.key in moves) i = (hover < 0 ? Math.floor(points.length / 2) : hover) + moves[e.key];
    else return;
    e.preventDefault();
    if (scan === 1) setHover(i);
  });

  readColors();
  theme.on(() => { readColors(); draw(); });
  new ResizeObserver(resize).observe(canvas);
  document.fonts.ready.then(draw);
  choose(TARGETS[0]);
  visible(canvas, () => {
    seen = true;
    decode(out.scenarios, out.scenarios.textContent, 4);
    decode(out.pass, out.pass.textContent, 4);
    if (scan === 1) return;
    stepper(SCAN_STEPS, T1, (k) => {
      scan = k;
      draw();
    });
  }, null, "0px 0px -20% 0px", true);
}

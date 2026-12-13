// Sheet 05: a hue dial with ten detents; turning it re-themes the page, a halftone dissolve when picked by click or key.
import { copy, decode, pad, reduced, reveal, theme, themes } from "./core.js";

// The hue readout sits in the middle; the needle runs from just outside it to the ticks.
const C = 272, RING = 160, NAMES = 178, HUB = 92;
const ROLES = [["background", 54], ["card", 18], ["muted", 9], ["muted-foreground", 5], ["foreground", 4], ["accent", 10]];

const f = (n) => Math.round(n * 100) / 100;
const polar = (r, deg) => [C + r * Math.sin(deg * Math.PI / 180), C - r * Math.cos(deg * Math.PI / 180)];
const tick = (r1, r2, deg, cls) => {
  const [x1, y1] = polar(r1, deg), [x2, y2] = polar(r2, deg);
  return `<line class="${cls}" x1="${f(x1)}" y1="${f(y1)}" x2="${f(x2)}" y2="${f(y2)}"/>`;
};

function dial() {
  const out = [`<circle class="ring" cx="${C}" cy="${C}" r="${RING}"/>`];
  for (let deg = 0; deg < 360; deg += 10) out.push(tick(RING - 8, RING, deg, "minor"));
  themes.forEach((t, k) => {
    out.push(`<g class="detent" data-k="${k}">${tick(RING - 20, RING + 6, t.hue, "major")}`);
    const [x, y] = polar(NAMES, t.hue), s = Math.sin(t.hue * Math.PI / 180);
    const anchor = Math.abs(s) < 0.25 ? "middle" : s > 0 ? "start" : "end";
    out.push(`<text class="name" x="${f(x)}" y="${f(y + 4)}" text-anchor="${anchor}">${t.name}</text></g>`);
  });
  out.push(`<line class="needle"/>`, `<text class="hue" x="${C}" y="${C}" text-anchor="middle" dominant-baseline="central"></text>`);
  out.push(`<g class="grip" tabindex="0" role="slider" aria-valuemin="0" aria-valuemax="${themes.length - 1}" aria-labelledby="themes-title">`,
    `<circle class="focus" cx="${C}" cy="${C}" r="${RING + 12}"/><circle class="hit" cx="${C}" cy="${C}" r="${RING + 24}"/></g>`);
  return out.join("");
}

export function mount(section) {
  const host = section.querySelector(".mount");
  section.querySelector(".sheet-title").id = "themes-title";
  host.innerHTML = `<div class="thm">
    <svg class="thm-dial" viewBox="0 0 ${C * 2} ${C * 2}" data-reveal="drop">${dial()}</svg>
    <div class="thm-side">
      <p class="thm-name"></p>
      <div class="thm-bar" data-reveal="wipe"></div>
      <ol class="thm-codes"></ol>
      <div class="thm-mode">${["light", "dark"].map((s) => `<button class="btn lamp" type="button" data-scheme="${s}" aria-pressed="false">${copy(`mode.${s}`)}</button>`).join("")}</div>
    </div></div>`;
  const svg = host.querySelector("svg"), grip = svg.querySelector(".grip"), needle = svg.querySelector(".needle"), hue = svg.querySelector(".hue");
  const name = host.querySelector(".thm-name"), bar = host.querySelector(".thm-bar"), codes = host.querySelector(".thm-codes");
  const modes = [...host.querySelectorAll(".thm-mode .btn")], detents = [...svg.querySelectorAll(".detent")], names = [...svg.querySelectorAll(".name")];
  let current = -1, dragging = false;

  function point(deg) {
    const [x1, y1] = polar(HUB, deg), [x2, y2] = polar(RING - 14, deg);
    Object.entries({ x1, y1, x2, y2 }).forEach(([k, v]) => needle.setAttribute(k, f(v)));
  }

  function sync() {
    const k = Math.max(0, themes.findIndex((t) => t.id === theme.id));
    if (!dragging) point(themes[k].hue);
    if (k !== current) {
      current = k;
      detents.forEach((d, i) => d.classList.toggle("on", i === k));
      hue.textContent = `${pad(themes[k].hue, 3)}°`;
      decode(name, themes[k].name, 4);
      grip.setAttribute("aria-valuenow", k);
      grip.setAttribute("aria-valuetext", themes[k].name);
    }
    // The bar shows the palette by area; roles that share a color merge into one cell with one code.
    const cells = [];
    for (const [r, w] of ROLES) {
      const v = theme.roles[r], last = cells[cells.length - 1];
      if (last && last[1] === v) last[0] += w;
      else cells.push([w, v]);
    }
    bar.innerHTML = cells.map(([w, v]) => `<span class="thm-cell" style="flex:${w};background:${v}"></span>`).join("");
    codes.innerHTML = cells.map(([w, v]) => `<li style="flex:${w}"><span class="thm-hex">${v}</span></li>`).join("");
    modes.forEach((b) => b.setAttribute("aria-pressed", String(b.dataset.scheme === theme.scheme)));
  }

  // A pick by click or key dissolves the page into the new theme through a stepped halftone screen.
  function pick(k, scheme) {
    const apply = () => theme.set(themes[k].id, scheme);
    if (reduced.matches || !document.startViewTransition) apply();
    else document.startViewTransition(apply);
  }

  const nearest = (deg) => themes.reduce((best, t, k) => {
    const d = Math.abs(((deg - t.hue + 540) % 360) - 180);
    return d < best.d ? { k, d } : best;
  }, { k: 0, d: 360 }).k;
  function degAt(e) {
    const p = new DOMPoint(e.clientX, e.clientY).matrixTransform(svg.getScreenCTM().inverse());
    return (Math.atan2(p.x - C, C - p.y) * 180 / Math.PI + 360) % 360;
  }
  let downDeg = 0, moved = false;
  grip.addEventListener("pointerdown", (e) => {
    if (e.pointerType !== "mouse") return;
    grip.setPointerCapture(e.pointerId);
    dragging = true;
    moved = false;
    downDeg = degAt(e);
    grip.classList.add("held");
    e.preventDefault();
  });
  // Dragging turns the page through the themes live, one detent at a time; a press without a turn picks a theme.
  grip.addEventListener("pointermove", (e) => {
    if (!dragging) return;
    const deg = degAt(e);
    if (!moved && Math.abs(((deg - downDeg + 540) % 360) - 180) < 3) return;
    moved = true;
    point(deg);
    const k = nearest(deg);
    if (k !== current) theme.set(themes[k].id);
  });
  grip.addEventListener("lostpointercapture", () => {
    dragging = false;
    grip.classList.remove("held");
    if (moved) point(themes[current].hue);
    else pick(nearest(downDeg));
  });
  grip.addEventListener("click", (e) => {
    if (e.pointerType !== "mouse") pick(nearest(degAt(e)));
  });
  grip.addEventListener("keydown", (e) => {
    const moves = { ArrowRight: 1, ArrowUp: 1, ArrowLeft: -1, ArrowDown: -1 };
    let k;
    if (e.key in moves) k = (current + moves[e.key] + themes.length) % themes.length;
    else if (e.key === "Home") k = 0;
    else if (e.key === "End") k = themes.length - 1;
    else return;
    e.preventDefault();
    pick(k);
  });
  detents.forEach((d) => d.addEventListener("click", () => pick(+d.dataset.k)));
  modes.forEach((b) => b.addEventListener("click", () => pick(current, b.dataset.scheme)));

  // Names keep their printed size at every width, so the viewBox is fitted around the ring and the measured names.
  let width = 0;
  function fit() {
    const rw = svg.getBoundingClientRect().width;
    if (!rw || rw === width) return;
    width = rw;
    let box = [0, 0, C * 2, C * 2];
    for (let i = 0; i < 4; i++) {
      svg.style.setProperty("--k", String(box[2] / rw));
      let x0 = C - RING - 8, x1 = C + RING + 8, y0 = x0, y1 = x1;
      for (const n of names) {
        const b = n.getBBox();
        x0 = Math.min(x0, b.x); x1 = Math.max(x1, b.x + b.width);
        y0 = Math.min(y0, b.y); y1 = Math.max(y1, b.y + b.height);
      }
      box = [x0 - 8, y0 - 8, x1 - x0 + 16, y1 - y0 + 16];
    }
    svg.setAttribute("viewBox", box.map(f).join(" "));
  }
  new ResizeObserver(fit).observe(svg);
  document.fonts.ready.then(() => { width = 0; fit(); });
  theme.on(sync);
  sync();
  reveal(host);
}

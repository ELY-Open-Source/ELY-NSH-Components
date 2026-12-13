// Sheet 02: a knob in third-angle projection; turning its front view moves the top and side projections with it.
import { copy, decode, pad, reduced, reveal, stepper, visible, T1 } from "./core.js";

const CX = 216, CY = 376, SKIRT = 120, CAP = 88, FACE = 76, RIB = [20, 76, 4], RING = [132, 144, 152], ARC = 168;
// Depths from the panel: skirt top, chamfer start, face, rib top.
const D = { skirt: 16, chamfer: 68, face: 80, rib: 86 };
const GAP = 56, REACH = 176;
const TOP = CY - REACH - GAP - D.rib, SIDE = CX + REACH + GAP + D.rib;
const DETENTS = 11, START = -135, STEP = 27;

const f = (n) => Math.round(n * 100) / 100;
const line = (x1, y1, x2, y2, cls, i = 0) => `<line class="${cls}" x1="${f(x1)}" y1="${f(y1)}" x2="${f(x2)}" y2="${f(y2)}" style="--i:${i}"/>`;
const poly = (points, cls, i = 0) => `<polygon class="${cls}" points="${points.map((p) => p.map(f).join(",")).join(" ")}" pathLength="1" data-plot style="--i:${i}"/>`;
const circle = (r, cls, i = 0) => `<circle class="${cls}" cx="${CX}" cy="${CY}" r="${r}" pathLength="1" data-plot style="--i:${i}"/>`;
const polar = (r, deg) => [CX + r * Math.sin(deg * Math.PI / 180), CY - r * Math.cos(deg * Math.PI / 180)];

function drawing() {
  const out = [`<defs><pattern id="proj-hatch" width="8" height="8" patternUnits="userSpaceOnUse" patternTransform="rotate(45)"><line class="hatch-line" x1="0" y1="0" x2="0" y2="8"/></pattern></defs>`];
  // Hatched panel edges and the panel lines of the top and side views.
  out.push(`<rect class="hatch" x="${CX - 152}" y="${TOP - 12}" width="304" height="12"/>`, `<rect class="hatch" x="${SIDE}" y="${CY - 152}" width="12" height="304"/>`);
  out.push(`<g data-step style="--i:0">`, line(CX - 152, TOP, CX + 152, TOP, "edge"), line(SIDE, CY - 152, SIDE, CY + 152, "edge"),
    line(CX - REACH + 32, CY, CX + REACH - 32, CY, "center"), line(CX, CY - REACH + 32, CX, CY + REACH - 32, "center"),
    line(CX, TOP - 8, CX, TOP + D.rib + 8, "center"), line(SIDE - D.rib - 8, CY, SIDE + 8, CY, "center"), "</g>");
  // Visible outlines: the front view's circles, the top and side silhouettes with their 45-degree chamfers.
  const top = [[CX - SKIRT, TOP], [CX - SKIRT, TOP + D.skirt], [CX + SKIRT, TOP + D.skirt], [CX + SKIRT, TOP]];
  const cap = [[CX - CAP, TOP + D.skirt], [CX - CAP, TOP + D.chamfer], [CX - FACE, TOP + D.face], [CX + FACE, TOP + D.face], [CX + CAP, TOP + D.chamfer], [CX + CAP, TOP + D.skirt]];
  const side = top.map(([x, y]) => [SIDE - (y - TOP), CY + (x - CX)]), sideCap = cap.map(([x, y]) => [SIDE - (y - TOP), CY + (x - CX)]);
  out.push(`<g class="outline">`, circle(SKIRT, "edge", 1), circle(CAP, "edge", 2), circle(FACE, "thin", 3),
    poly(top, "edge", 2), poly(cap, "edge", 3), poly(side, "edge", 4), poly(sideCap, "edge", 5), "</g>");
  // Construction: projection lines between the views and the 45-degree miter that turns depth from top to side.
  const c = [`<g data-step style="--i:6">`];
  for (const [r, depth] of [[SKIRT, D.skirt], [CAP, D.chamfer], [FACE, D.face]]) {
    c.push(line(CX - r, TOP + depth + 4, CX - r, CY - 4, "construct"), line(CX + r, TOP + depth + 4, CX + r, CY - 4, "construct"));
    c.push(line(CX + 4, CY - r, SIDE - depth - 4, CY - r, "construct"), line(CX + 4, CY + r, SIDE - depth - 4, CY + r, "construct"));
  }
  for (const [half, depth] of [[SKIRT, 0], [SKIRT, D.skirt], [CAP, D.chamfer], [FACE, D.face]]) {
    c.push(line(CX + half + 4, TOP + depth, SIDE - depth, TOP + depth, "construct"), line(SIDE - depth, TOP + depth, SIDE - depth, CY - half - 4, "construct"));
  }
  c.push(line(SIDE + 8, TOP - 8, SIDE - D.rib - 16, TOP + D.rib + 16, "miter"), "</g>");
  out.push(...c);
  // The detent scale: eleven ticks over 270 degrees.
  out.push(`<g data-step style="--i:7">`);
  for (let k = 0; k < DETENTS; k++) {
    const [x1, y1] = polar(RING[0], START + k * STEP), [x2, y2] = polar(RING[1], START + k * STEP);
    out.push(`<line class="tick" data-k="${k}" x1="${f(x1)}" y1="${f(y1)}" x2="${f(x2)}" y2="${f(y2)}"/>`);
  }
  out.push("</g>");
  // Live parts, redrawn on every detent.
  out.push(`<g class="live" data-step style="--i:8">`,
    `<polygon class="rib front"/>`, `<rect class="rib top-rib"/>`, `<rect class="rib side-rib"/>`,
    `<g class="live-lines"></g>`, `<path class="dim arc"/>`, `<g class="dim-ticks"></g>`,
    `<text class="dim-text arc-text"></text>`, `<text class="dim-text top-text" text-anchor="middle"></text>`,
    `<text class="dim-text side-text" text-anchor="end"></text>`, "</g>");
  // View titles under their views, and the hit area of the front view.
  out.push(`<g data-step style="--i:9">`,
    `<text class="view" id="view-front" x="${CX}" y="${CY + REACH + 40}" text-anchor="middle">${copy("view.front")}</text>`,
    `<text class="view" x="${CX - REACH}" y="${TOP + D.rib / 2 + 4}">${copy("view.top")}</text>`,
    `<text class="view" x="${SIDE - D.rib / 2}" y="${CY + REACH + 40}" text-anchor="middle">${copy("view.side")}</text>`, "</g>");
  out.push(`<g class="knob" tabindex="0" role="slider" aria-labelledby="view-front" aria-valuemin="0" aria-valuemax="${DETENTS - 1}">`,
    `<circle class="focus" cx="${CX}" cy="${CY}" r="${SKIRT + 6}"/>`, `<circle class="hit" cx="${CX}" cy="${CY}" r="${RING[2]}"/>`, "</g>");
  return out.join("");
}

export function mount(section) {
  const host = section.querySelector(".mount");
  host.innerHTML = `<div class="proj"><div class="proj-read"><span class="numeral" aria-hidden="true"></span></div>
    <svg class="proj-svg" viewBox="24 30 548 584" data-reveal="plot">${drawing()}</svg></div>`;
  const svg = host.querySelector("svg"), knob = svg.querySelector(".knob"), numeral = host.querySelector(".numeral");
  const [front, topRib, sideRib] = svg.querySelectorAll(".rib");
  const lines = svg.querySelector(".live-lines"), ticks = [...svg.querySelectorAll(".tick")];
  const arc = svg.querySelector(".arc"), arcTicks = svg.querySelector(".dim-ticks");
  const arcText = svg.querySelector(".arc-text"), topText = svg.querySelector(".top-text"), sideText = svg.querySelector(".side-text");
  let value = -1;

  function set(next, quiet = false) {
    next = Math.max(0, Math.min(DETENTS - 1, next));
    if (next === value) return;
    value = next;
    const deg = START + value * STEP, a = deg * Math.PI / 180, u = [Math.sin(a), -Math.cos(a)], n = [Math.cos(a), Math.sin(a)];
    const corners = [[RIB[0], -RIB[2]], [RIB[1], -RIB[2]], [RIB[1], RIB[2]], [RIB[0], RIB[2]]]
      .map(([r, w]) => [CX + u[0] * r + n[0] * w, CY + u[1] * r + n[1] * w]);
    front.setAttribute("points", corners.map((p) => p.map(f).join(",")).join(" "));
    const xs = corners.map((p) => p[0]), ys = corners.map((p) => p[1]);
    const xa = Math.min(...xs), xb = Math.max(...xs), ya = Math.min(...ys), yb = Math.max(...ys);
    Object.entries({ x: xa, y: TOP + D.face, width: xb - xa, height: D.rib - D.face }).forEach(([k, v]) => topRib.setAttribute(k, f(v)));
    Object.entries({ x: SIDE - D.rib, y: ya, width: D.rib - D.face, height: yb - ya }).forEach(([k, v]) => sideRib.setAttribute(k, f(v)));
    const at = (pick) => corners.reduce((best, p) => (pick(p) ? p : best), corners[0]);
    const left = at((p) => p[0] === xa), right = at((p) => p[0] === xb), high = at((p) => p[1] === ya), low = at((p) => p[1] === yb);
    const dimY = TOP + D.rib + 24, dimX = SIDE - D.rib - 24;
    lines.innerHTML = [
      line(xa, TOP + D.rib + 4, xa, left[1] - 4, "live-line"), line(xb, TOP + D.rib + 4, xb, right[1] - 4, "live-line"),
      line(high[0] + 4, ya, SIDE - D.rib - 4, ya, "live-line"), line(low[0] + 4, yb, SIDE - D.rib - 4, yb, "live-line"),
      line(xa, dimY, xb, dimY, "dim"), line(xa - 4, dimY + 4, xa + 4, dimY - 4, "dim"), line(xb - 4, dimY + 4, xb + 4, dimY - 4, "dim"),
      line(dimX, ya, dimX, yb, "dim"), line(dimX - 4, ya + 4, dimX + 4, ya - 4, "dim"), line(dimX - 4, yb + 4, dimX + 4, yb - 4, "dim"),
    ].join("");
    topText.setAttribute("x", f((xa + xb) / 2));
    topText.setAttribute("y", f(dimY - 8));
    topText.textContent = Math.round(xb - xa);
    sideText.setAttribute("x", f(dimX - 8));
    sideText.setAttribute("y", f((ya + yb) / 2 + 4));
    sideText.textContent = Math.round(yb - ya);
    const [sx, sy] = polar(ARC, START), [ex, ey] = polar(ARC, deg);
    arc.setAttribute("d", value ? `M${f(sx)},${f(sy)} A${ARC},${ARC} 0 ${deg - START > 180 ? 1 : 0} 1 ${f(ex)},${f(ey)}` : "");
    arcTicks.innerHTML = [START, deg].map((d) => {
      const [x1, y1] = polar(ARC - 6, d - 3), [x2, y2] = polar(ARC + 6, d + 3);
      return line(x1, y1, x2, y2, "dim");
    }).join("");
    const mid = (START + deg) / 2, [tx, ty] = polar(ARC + 20, mid);
    arcText.setAttribute("x", f(tx));
    arcText.setAttribute("y", f(ty + 4));
    arcText.setAttribute("text-anchor", Math.abs(Math.sin(mid * Math.PI / 180)) < 0.2 ? "middle" : mid > 0 ? "start" : "end");
    arcText.textContent = `${deg - START}°`;
    ticks.forEach((t, k) => t.classList.toggle("on", k === value));
    knob.setAttribute("aria-valuenow", value);
    knob.setAttribute("aria-valuetext", pad(value));
    if (quiet) numeral.textContent = pad(value);
    else decode(numeral, pad(value), 2);
  }

  function angle(e) {
    const r = svg.getBoundingClientRect(), box = svg.viewBox.baseVal, k = box.width / r.width;
    const x = box.x + (e.clientX - r.left) * k - CX, y = box.y + (e.clientY - r.top) * k - CY;
    let deg = Math.atan2(x, -y) * 180 / Math.PI;
    if (deg > 135 + STEP / 2) deg = 135;
    if (deg < -135 - STEP / 2) deg = -135;
    return Math.round((deg - START) / STEP);
  }
  knob.addEventListener("pointerdown", (e) => {
    if (e.pointerType !== "mouse") return;
    knob.setPointerCapture(e.pointerId);
    knob.classList.add("held");
    set(angle(e));
    e.preventDefault();
  });
  knob.addEventListener("click", (e) => {
    if (e.pointerType && e.pointerType !== "mouse") set(angle(e));
  });
  knob.addEventListener("pointermove", (e) => {
    if (knob.hasPointerCapture(e.pointerId)) set(angle(e));
  });
  knob.addEventListener("lostpointercapture", () => knob.classList.remove("held"));
  knob.addEventListener("keydown", (e) => {
    const moves = { ArrowRight: 1, ArrowUp: 1, ArrowLeft: -1, ArrowDown: -1, PageUp: 2, PageDown: -2 };
    if (e.key in moves) set(value + moves[e.key]);
    else if (e.key === "Home") set(0);
    else if (e.key === "End") set(DETENTS - 1);
    else return;
    e.preventDefault();
  });

  const scale = () => svg.style.setProperty("--k", String(svg.viewBox.baseVal.width / (svg.getBoundingClientRect().width || 1)));
  new ResizeObserver(scale).observe(svg);
  set(0, true);
  reveal(host);
  visible(svg, () => {
    if (reduced.matches) return set(6, true);
    setTimeout(() => stepper(6, T1 * 2, (p) => set(Math.round(p * 6))), T1 * 10);
  }, null, "0px 0px -30% 0px", true);
}

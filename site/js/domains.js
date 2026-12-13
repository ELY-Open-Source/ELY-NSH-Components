// Sheet 04: every component as one dot; each domain on its own rows beside its name, subcategories in alternating tones.
import { copy, data, decode, fine, galleryUrl, pad, reduced, reveal, role, stepper, theme, visible, T1 } from "./core.js";

const COLS = 57;

// The domain runs are printed into the page, so the board takes its full height before the names arrive.
const domains = JSON.parse(document.getElementById("domains-data").textContent);

export function mount(section) {
  const host = section.querySelector(".mount");
  const total = domains.reduce((sum, d) => sum + d.count, 0);
  let names = null;
  // Per component: its slot on the board, domain and subcategory tone; a domain starts on a fresh row.
  const slot = new Int32Array(total), domainOf = new Uint8Array(total), tone = new Uint8Array(total);
  let rows = 0;
  domains.forEach((d, k) => {
    d.row = rows;
    d.rows = Math.ceil(d.count / COLS);
    d.groups.forEach(([first, count], g) => {
      for (let n = first; n < first + count; n++) {
        slot[n - 1] = d.row * COLS + (n - d.first);
        domainOf[n - 1] = k;
        tone[n - 1] = g % 2;
      }
    });
    rows += d.rows;
  });
  const owner = new Int32Array(rows * COLS).fill(-1);
  slot.forEach((s, i) => { owner[s] = i; });

  host.innerHTML = `<div class="dom">
    <p class="dom-read" aria-live="polite"><a class="dom-link"><span class="dom-no"></span><span class="dom-name"></span></a><span class="label dim dom-domain"></span></p>
    <ol class="dom-list">${domains.map((d, k) => `<li style="--r:${d.row + 1} / span ${d.rows}"><a class="dom-item" data-k="${k}" href="${galleryUrl(d.first)}"><span class="dom-label">${copy(`domain.${d.key}`)}</span><span class="dom-count">${d.count}</span></a></li>`).join("")}</ol>
    <div class="dom-plot"><canvas class="dom-field" aria-hidden="true"></canvas></div></div>`;
  const canvas = host.querySelector("canvas"), ctx = canvas.getContext("2d");
  const link = host.querySelector(".dom-link"), no = host.querySelector(".dom-no"), name = host.querySelector(".dom-name");
  const domainLabel = host.querySelector(".dom-domain"), items = [...host.querySelectorAll(".dom-item")];
  let pitch = 0, shown = 0, hover = -1, lit = -1, colors = {};

  function paint() {
    colors = { on: role(canvas, "--foreground"), alt: role(canvas, "--muted-foreground"), off: role(canvas, "--ely-led-off"),
      accent: role(canvas, "--accent"), line: role(canvas, "--muted") };
    draw();
  }

  function layout() {
    // The pitch fills the column but keeps the readout and the whole board within one screen.
    const css = getComputedStyle(document.documentElement);
    const room = innerHeight - (parseFloat(css.getPropertyValue("--band-t")) || 0) - (parseFloat(css.getPropertyValue("--band-b")) || 0) - 192;
    const next = Math.max(4, Math.min(16, Math.floor(canvas.parentElement.clientWidth / COLS), Math.floor(room / rows)));
    if (next === pitch && canvas.width) return;
    pitch = next;
    const dpr = Math.min(2, devicePixelRatio || 1);
    canvas.style.width = `${COLS * pitch}px`;
    canvas.style.height = `${rows * pitch}px`;
    canvas.width = COLS * pitch * dpr;
    canvas.height = rows * pitch * dpr;
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    host.style.setProperty("--pitch", `${pitch}px`);
    host.style.setProperty("--rows", rows);
    draw();
  }

  function draw() {
    if (!colors.on) return;
    ctx.clearRect(0, 0, COLS * pitch, rows * pitch);
    const r = pitch / 4, h = pitch / 2;
    if (hover >= 0) {
      const s = slot[hover];
      ctx.fillStyle = colors.line;
      ctx.fillRect(0, Math.floor(s / COLS) * pitch + h - 0.5, COLS * pitch, 1);
      ctx.fillRect((s % COLS) * pitch + h - 0.5, 0, 1, rows * pitch);
    }
    const batches = { off: [], on: [], alt: [], accent: [] };
    for (let s = 0; s < Math.min(shown, rows) * COLS; s++) {
      const i = owner[s];
      batches[i < 0 ? "off" : i === hover || domainOf[i] === lit ? "accent" : tone[i] ? "alt" : "on"].push(s);
    }
    for (const [key, cells] of Object.entries(batches)) {
      ctx.fillStyle = colors[key];
      ctx.beginPath();
      for (const s of cells) {
        const x = (s % COLS) * pitch + h, y = Math.floor(s / COLS) * pitch + h;
        ctx.moveTo(x + r, y);
        ctx.arc(x, y, r, 0, Math.PI * 2);
      }
      ctx.fill();
    }
  }

  function read(i, quiet = false) {
    link.href = galleryUrl(i + 1);
    const text = [pad(i + 1, 4), names ? names[i].toUpperCase() : "", copy(`domain.${domains[domainOf[i]].key}`)];
    if (quiet || reduced.matches) [no.textContent, name.textContent, domainLabel.textContent] = text;
    else [no, name, domainLabel].forEach((el, k) => decode(el, text[k], 2));
  }

  function pick(e) {
    const r = canvas.getBoundingClientRect();
    const x = Math.floor((e.clientX - r.left) / pitch), y = Math.floor((e.clientY - r.top) / pitch);
    return x >= 0 && x < COLS && y >= 0 && y < rows ? owner[y * COLS + x] : -1;
  }
  canvas.addEventListener("pointermove", (e) => {
    if (e.pointerType !== "mouse") return;
    const i = pick(e);
    if (i === hover) return;
    hover = i;
    canvas.style.cursor = i >= 0 ? "pointer" : "";
    if (i >= 0) read(i);
    draw();
  });
  canvas.addEventListener("pointerleave", () => {
    hover = -1;
    draw();
  });
  canvas.addEventListener("click", (e) => {
    const i = pick(e);
    if (i < 0) return;
    if (e.pointerType === "mouse" && fine.matches) location.href = galleryUrl(i + 1);
    else {
      hover = i;
      read(i);
      draw();
    }
  });
  for (const item of items) {
    const on = () => { lit = +item.dataset.k; draw(); };
    const off = () => { lit = -1; draw(); };
    item.addEventListener("pointerenter", on);
    item.addEventListener("pointerleave", off);
    item.addEventListener("focus", on);
    item.addEventListener("blur", off);
  }

  theme.on(paint);
  new ResizeObserver(layout).observe(host);
  addEventListener("resize", layout);
  read(0, true);
  data("catalog").then((c) => {
    names = c.names;
    read(hover >= 0 ? hover : 0, true);
  });
  layout();
  paint();
  reveal(host);
  if (reduced.matches) shown = rows;
  else visible(canvas, () => stepper(8, T1, (p) => {
    shown = Math.ceil(p * rows);
    draw();
    items.forEach((item) => {
      const d = domains[+item.dataset.k];
      if (d.row < shown && !item.dataset.on) {
        item.dataset.on = "1";
        decode(item.querySelector(".dom-label"), undefined, 3);
      }
    });
  }), null, "0px 0px -25% 0px", true);
  draw();
}

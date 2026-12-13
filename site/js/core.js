// The landing page core: frame ticker, smooth scroll, scroll tracking, intent, stepped motion, theme, copy and data.
export const reduced = matchMedia("(prefers-reduced-motion: reduce)");
export const fine = matchMedia("(pointer: fine)");
export const T1 = 80, T2 = 160, T3 = 240, T4 = 480, T5 = 1200;
export const clamp = (v, lo, hi) => Math.min(hi, Math.max(lo, v));
export const pad = (n, width = 2) => String(n).padStart(width, "0");
export const quantize = (p, n) => Math.floor(clamp(p, 0, 1) * n) / n;

const COPY = JSON.parse(document.getElementById("copy").textContent);
/** Writer's copy by key with `{name}` filled from `vars`; a missing key throws so no text is invented. */
export function copy(key, vars) {
  const text = COPY[key];
  if (text === undefined) throw new Error(`no copy for ${key}`);
  return vars ? text.replace(/\{(\w+)\}/g, (_, name) => vars[name]) : text;
}

const loaded = new Map();
/** A JSON file under `data/`, fetched once. */
export function data(name) {
  if (!loaded.has(name)) loaded.set(name, fetch(`data/${name}.json`).then((r) => {
    if (!r.ok) throw new Error(`data/${name}.json: ${r.status}`);
    return r.json();
  }));
  return loaded.get(name);
}

/** The gallery address of component `number`, opened on its page. */
export const galleryUrl = (number) => `gallery/#${pad(number, 4)}`;

// ---------- one requestAnimationFrame loop for everything; a job returning false leaves it.
const jobs = new Set();
let frame = 0, last = 0;
function loop(time) {
  const dt = last ? Math.min(time - last, 64) : 1000 / 60;
  last = time;
  frame = 0;
  for (const job of [...jobs]) if (job(time, dt) === false) jobs.delete(job);
  if (jobs.size) frame = requestAnimationFrame(loop);
  else last = 0;
}
/** Runs `job(time, dt)` every frame until it returns false or the returned stop is called. */
export function tick(job) {
  jobs.add(job);
  if (!frame) frame = requestAnimationFrame(loop);
  return () => jobs.delete(job);
}

// ---------- smooth scroll: the document keeps its native position; wheel and keys move a target it follows.
export const scroll = { y: scrollY, target: scrollY, velocity: 0, limit: 0, smooth: false, locked: false, aim: null };
const watchers = new Set(), tracked = new Set();
let written = scrollY, running = false;
const LERP = 0.1;

function measure() {
  scroll.limit = Math.max(0, document.documentElement.scrollHeight - innerHeight);
  scroll.target = clamp(scroll.target, 0, scroll.limit);
  for (const item of tracked) place(item);
  if (scroll.aim) reaim();
  emit();
}
const band = () => parseFloat(getComputedStyle(document.documentElement).getPropertyValue("--band-t")) || 0;
const aimAt = (el) => clamp(el.getBoundingClientRect().top + scrollY - band(), 0, scroll.limit);
// An anchor jump follows its sheet when the page above it changes height on the way.
function reaim() {
  const y = aimAt(scroll.aim);
  if (Math.abs(y - scroll.target) < 1) return;
  scroll.target = y;
  if (scroll.smooth) run();
  else window.scrollTo({ top: y, behavior: reduced.matches ? "instant" : "smooth" });
}
function place(item) {
  const rect = item.el.getBoundingClientRect();
  item.top = rect.top + scrollY;
  item.height = rect.height;
}
function emit() {
  for (const watcher of watchers) watcher(scroll);
  const view = innerHeight;
  for (const item of tracked) {
    const y = scroll.y - item.top;
    if (y < -view * 2 || y > item.height + view) continue;
    item.fn({ y, height: item.height, view,
      sticky: clamp(y / Math.max(1, item.height - view), 0, 1),
      through: clamp((y + view) / (item.height + view), 0, 1) });
  }
}
function step(time, dt) {
  const before = scroll.y;
  scroll.y += (scroll.target - scroll.y) * (1 - Math.pow(1 - LERP, dt / (1000 / 60)));
  if (Math.abs(scroll.target - scroll.y) < 0.4) scroll.y = scroll.target;
  scroll.velocity = (scroll.y - before) / dt * (1000 / 60);
  written = scroll.y;
  window.scrollTo(0, scroll.y);
  emit();
  if (scroll.y !== scroll.target) return true;
  if (scroll.aim) {
    const y = aimAt(scroll.aim);
    scroll.aim = null;
    if (Math.abs(y - scroll.target) >= 1) {
      scroll.target = y;
      return true;
    }
  }
  running = false;
  scroll.velocity = 0;
  emit();
  return false;
}
function run() {
  if (running) return;
  running = true;
  tick(step);
}
/** Calls `fn(scroll)` on every scroll frame. */
export function onScroll(fn) {
  watchers.add(fn);
  return () => watchers.delete(fn);
}
/** Calls `fn({y, height, view, sticky, through})` near the view: sticky 0..1 while a child pins, through 0..1 in to out. */
export function track(el, fn) {
  const item = { el, fn, top: 0, height: 0 };
  tracked.add(item);
  place(item);
  emit();
  return () => tracked.delete(item);
}
/** Scrolls to `y` (or an element, under the top band) along the same smooth path as the wheel. */
export function scrollTo(to, immediate = false) {
  const y = typeof to === "number" ? clamp(to, 0, scroll.limit) : aimAt(to);
  scroll.aim = typeof to === "number" || immediate ? null : to;
  if (!scroll.smooth || immediate) {
    scroll.target = y;
    window.scrollTo({ top: y, behavior: immediate || reduced.matches ? "instant" : "smooth" });
    return;
  }
  scroll.target = y;
  run();
}
/** Stops wheel and key scrolling of the page while an overlay is open. */
export function lockScroll(on) {
  scroll.locked = on;
  document.documentElement.classList.toggle("locked", on);
}

function scrollsItself(el, dy) {
  for (; el && el !== document.body; el = el.parentElement) {
    if (el.hasAttribute?.("data-scroll-self")) return true;
    const style = getComputedStyle(el);
    if (!/(auto|scroll)/.test(style.overflowY) || el.scrollHeight <= el.clientHeight) continue;
    if (dy < 0 ? el.scrollTop > 0 : el.scrollTop + el.clientHeight < el.scrollHeight - 1) return true;
  }
  return false;
}
function wheel(e) {
  if (!scroll.smooth || e.ctrlKey || e.defaultPrevented) return;
  let dy = e.deltaY * (e.deltaMode === 1 ? 40 : e.deltaMode === 2 ? innerHeight : 1);
  if (!dy || scrollsItself(e.target, dy)) return;
  e.preventDefault();
  if (scroll.locked) return;
  scroll.aim = null;
  scroll.target = clamp(scroll.target + dy, 0, scroll.limit);
  run();
}
const KEYS_OWNED = "input, textarea, select, [contenteditable], [role=slider], [role=menu], [role=menubar], [role=menuitem], [role=listbox], [role=radiogroup], [role=tablist], [role=grid], [data-keys]";
function key(e) {
  if (!scroll.smooth || scroll.locked || e.defaultPrevented || e.altKey || e.ctrlKey || e.metaKey) return;
  const el = document.activeElement;
  if (el?.closest?.(KEYS_OWNED)) return;
  if (e.key === " " && el?.closest?.("button, a, summary, [role=button]")) return;
  const page = innerHeight * 0.85;
  const moves = { ArrowDown: 96, ArrowUp: -96, PageDown: page, PageUp: -page, " ": e.shiftKey ? -page : page };
  let y;
  if (e.key === "Home") y = 0;
  else if (e.key === "End") y = scroll.limit;
  else if (e.key in moves) y = scroll.target + moves[e.key];
  else return;
  e.preventDefault();
  scroll.aim = null;
  scroll.target = clamp(y, 0, scroll.limit);
  run();
}
function anchor(e) {
  const link = e.target.closest?.('a[href^="#"]');
  if (!link || e.defaultPrevented || e.button || e.metaKey || e.ctrlKey || e.shiftKey) return;
  const target = document.getElementById(decodeURIComponent(link.hash.slice(1)));
  if (!target) return;
  e.preventDefault();
  history.replaceState(null, "", link.hash);
  scrollTo(target);
  target.focus({ preventScroll: true });
}

function setSmooth() {
  scroll.smooth = fine.matches && !reduced.matches;
  document.documentElement.classList.toggle("smooth", scroll.smooth);
  scroll.y = scroll.target = written = scrollY;
}
setSmooth();
fine.addEventListener("change", setSmooth);
reduced.addEventListener("change", setSmooth);
addEventListener("wheel", wheel, { passive: false });
addEventListener("keydown", key);
addEventListener("click", anchor);
// A native smooth jump (touch, reduced motion) checks its sheet once it stops; a touch drag gives it up.
addEventListener("scrollend", () => {
  if (scroll.smooth || !scroll.aim) return;
  const y = aimAt(scroll.aim);
  scroll.aim = null;
  if (Math.abs(y - scrollY) >= 1) window.scrollTo({ top: y, behavior: "instant" });
});
addEventListener("touchstart", () => { if (!scroll.smooth) scroll.aim = null; }, { passive: true });
addEventListener("scroll", () => {
  if (Math.abs(scrollY - written) <= 1.5) return;
  scroll.y = scroll.target = written = scrollY;
  emit();
}, { passive: true });
addEventListener("resize", measure);
new ResizeObserver(measure).observe(document.body);
measure();

// ---------- visibility
/** Calls `enter` when `el` comes within `margin` of the view and `leave` when it goes; `once` stops after entering. */
export function visible(el, enter, leave, margin = "0px", once = false) {
  const io = new IntersectionObserver(([entry]) => {
    if (entry.isIntersecting) {
      enter?.(entry);
      if (once) io.disconnect();
    } else leave?.(entry);
  }, { rootMargin: margin });
  io.observe(el);
  return () => io.disconnect();
}

// ---------- intent: `[data-intent]` regions show their `[data-secondary]` controls only when wanted.
const regions = new Set();
let pointer = null, pressed = null, pending = false;
function judge() {
  pending = false;
  for (const region of regions) {
    let on = region.el.matches(":focus-within") || pressed === region.el;
    if (!on && pointer) {
      const r = region.el.getBoundingClientRect(), near = region.near;
      on = pointer.x >= r.left - near && pointer.x <= r.right + near && pointer.y >= r.top - near && pointer.y <= r.bottom + near;
    }
    region.el.dataset.intent = on ? "on" : "off";
  }
}
function later() {
  if (!pending) {
    pending = true;
    requestAnimationFrame(judge);
  }
}
/** Makes `el` an intent region: on when the pointer is within `near` px, focus is inside or it is being pressed. */
export function intent(el, near = 48) {
  regions.add({ el, near });
  el.dataset.intent = "off";
  if (!fine.matches) visible(el, () => { el.dataset.intent = "on"; }, () => { el.dataset.intent = "off"; }, "-25% 0px -25% 0px");
}
addEventListener("pointermove", (e) => {
  if (e.pointerType !== "mouse") return;
  pointer = { x: e.clientX, y: e.clientY };
  later();
}, { passive: true });
document.documentElement.addEventListener("pointerleave", () => { pointer = null; later(); });
addEventListener("pointerdown", (e) => {
  pressed = [...regions].find((r) => r.el.contains(e.target))?.el ?? null;
  later();
});
addEventListener("pointerup", () => { pressed = null; later(); });
addEventListener("focusin", later);
addEventListener("focusout", later);
addEventListener("scroll", later, { passive: true });

// ---------- stepped motion
const NOISE = "0123456789ABCDEF#%&*+=";
/** Prints `text` into `el` as a dot-matrix refresh: characters settle left to right in `steps` 80 ms steps. */
export function decode(el, text = el.dataset.text ?? el.textContent, steps = 6) {
  el.dataset.text = text;
  if (reduced.matches) {
    el.textContent = text;
    return;
  }
  clearInterval(el._decode);
  el.setAttribute("aria-label", text);
  const chars = [...text];
  let k = 0;
  const draw = () => {
    const settled = Math.ceil(chars.length * k / steps);
    el.textContent = chars.map((c, i) => c === " " || i < settled ? c
      : i < settled + 3 ? NOISE[(Math.random() * NOISE.length) | 0] : "·").join("");
  };
  draw();
  el._decode = setInterval(() => {
    k += 1;
    draw();
    if (k < steps) return;
    clearInterval(el._decode);
    el.textContent = text;
    el.removeAttribute("aria-label");
  }, T1);
}
/** Calls `fn(p)` with p stepping 1/steps..1 every `ms`; returns a cancel. Reduced motion jumps to 1. */
export function stepper(steps, ms, fn) {
  if (reduced.matches) {
    fn(1);
    return () => {};
  }
  let k = 0;
  const id = setInterval(() => {
    k += 1;
    fn(k / steps);
    if (k >= steps) clearInterval(id);
  }, ms);
  return () => clearInterval(id);
}
/** Adds `on` to every `[data-reveal]` under `root` once it is a fifth into the view; `decode` ones print. */
export function reveal(root = document) {
  for (const el of root.querySelectorAll("[data-reveal]")) {
    visible(el, () => {
      el.classList.add("on");
      if (el.dataset.reveal === "decode") decode(el);
    }, null, "0px 0px -20% 0px", true);
  }
}

// ---------- theme: shared with the gallery through its storage keys.
const ELY = window.ELY;
const themeWatchers = new Set();
export const themes = ELY.themes;
export const theme = {
  get id() { return ELY.theme; },
  get scheme() { return ELY.scheme; },
  get roles() { return themes.find((t) => t.id === ELY.theme)[ELY.scheme]; },
  /** Applies theme `id`, and `scheme` when given (then no longer following the system), stored for the gallery. */
  set(id = ELY.theme, scheme) {
    ELY.apply(id, scheme ?? ELY.scheme);
    if (scheme) ELY.stored = scheme;
    try {
      localStorage.setItem(ELY.key + "theme", ELY.theme);
      if (scheme) localStorage.setItem(ELY.key + "scheme", scheme);
    } catch { /* private mode keeps the choice for this page only */ }
    for (const fn of themeWatchers) fn(theme);
  },
  /** Calls `fn(theme)` after every change. */
  on(fn) {
    themeWatchers.add(fn);
    return () => themeWatchers.delete(fn);
  },
};
matchMedia("(prefers-color-scheme: dark)").addEventListener("change", (e) => {
  if (ELY.stored !== "light" && ELY.stored !== "dark") {
    ELY.apply(ELY.theme, e.matches ? "dark" : "light");
    for (const fn of themeWatchers) fn(theme);
  }
});
/** The current value of a CSS custom property on `el`, e.g. `role(el, "--accent")`. */
export const role = (el, name) => getComputedStyle(el).getPropertyValue(name).trim();

// The instruments sheet: a working groovebox drawn as a flat instrument panel; sound starts only on RUN.
import { clamp, copy, intent, pad, role, stepper, theme, tick, visible, T1, T5 } from "./core.js";

// ---------- the engine: four synthesised voices and a lookahead scheduler on the AudioContext clock; no samples.
const ROWS = ["kick", "snare", "hat", "synth"];
const STEPS = 16;
const LEVELS = 8;
const SCALE = [0, 3, 5, 7, 10, 12, 15, 17];
const ROOT = 110;
const LOOKAHEAD = 25, AHEAD = 0.1;
const gainOf = (db) => Math.pow(10, db / 20);

/** An engine playing `song` ({pattern, pitch, bpm, gain, cutoff, reso, wave}); the AudioContext is made on the first start. */
function engine(song) {
  let ctx = null, out, comp, drums, hats, filter, noise, timer = 0, sleep = 0, step = 0, next = 0, held = -1;
  const queue = [], pending = [];
  const api = { running: false, left: null, right: null, scope: null, start, stop, position, set };

  function analyser(size) {
    const node = ctx.createAnalyser();
    node.fftSize = size;
    node.smoothingTimeConstant = 0;
    return node;
  }
  function build() {
    ctx = new AudioContext({ latencyHint: "interactive" });
    out = ctx.createGain();
    out.channelCount = 2;
    out.channelCountMode = "explicit";
    comp = ctx.createDynamicsCompressor();
    comp.threshold.value = -10;
    comp.knee.value = 6;
    comp.ratio.value = 4;
    comp.attack.value = 0.003;
    comp.release.value = 0.15;
    drums = ctx.createGain();
    drums.gain.value = 0.8;
    hats = new StereoPannerNode(ctx, { pan: 0.35 });
    filter = ctx.createBiquadFilter();
    filter.type = "lowpass";
    const synthPan = new StereoPannerNode(ctx, { pan: -0.25 });
    drums.connect(comp);
    hats.connect(comp);
    filter.connect(synthPan).connect(comp);
    comp.connect(out).connect(ctx.destination);
    const split = ctx.createChannelSplitter(2);
    out.connect(split);
    api.left = analyser(1024);
    api.right = analyser(1024);
    api.scope = analyser(2048);
    split.connect(api.left, 0);
    split.connect(api.right, 1);
    out.connect(api.scope);
    noise = ctx.createBuffer(1, ctx.sampleRate, ctx.sampleRate);
    const samples = noise.getChannelData(0);
    for (let i = 0; i < samples.length; i++) samples[i] = Math.random() * 2 - 1;
    set();
  }

  function envelope(t, peak, length, attack = 0.002) {
    const g = ctx.createGain();
    g.gain.setValueAtTime(0, t);
    g.gain.linearRampToValueAtTime(peak, t + attack);
    g.gain.exponentialRampToValueAtTime(0.0001, t + length);
    return g;
  }
  function noiseFrom(t, length) {
    const src = ctx.createBufferSource();
    src.buffer = noise;
    src.start(t, Math.random() * 0.5, length);
    return src;
  }
  function kick(t) {
    const osc = ctx.createOscillator();
    osc.frequency.setValueAtTime(160, t);
    osc.frequency.exponentialRampToValueAtTime(42, t + 0.12);
    osc.connect(envelope(t, 1, 0.42)).connect(drums);
    osc.start(t);
    osc.stop(t + 0.45);
    return [osc];
  }
  function snare(t) {
    const src = noiseFrom(t, 0.2), band = ctx.createBiquadFilter();
    band.type = "highpass";
    band.frequency.value = 1200;
    src.connect(band).connect(envelope(t, 0.55, 0.18)).connect(drums);
    const tone = ctx.createOscillator();
    tone.type = "triangle";
    tone.frequency.setValueAtTime(190, t);
    tone.frequency.exponentialRampToValueAtTime(150, t + 0.1);
    tone.connect(envelope(t, 0.4, 0.1)).connect(drums);
    tone.start(t);
    tone.stop(t + 0.12);
    return [src, tone];
  }
  function hat(t) {
    const src = noiseFrom(t, 0.06), high = ctx.createBiquadFilter();
    high.type = "highpass";
    high.frequency.value = 8000;
    src.connect(high).connect(envelope(t, 0.32, 0.05, 0.001)).connect(hats);
    return [src];
  }
  function synth(t, degree, length) {
    const osc = ctx.createOscillator();
    osc.type = song.wave;
    osc.frequency.value = ROOT * Math.pow(2, SCALE[degree] / 12);
    const level = song.wave === "sine" ? 0.5 : 0.3;
    osc.connect(envelope(t, level, length * 1.6, 0.005)).connect(filter);
    osc.start(t);
    osc.stop(t + length * 1.7);
    return [osc];
  }
  function play(s, t) {
    const length = 60 / song.bpm / 4, p = song.pattern, sources = [];
    if (p.kick[s]) sources.push(...kick(t));
    if (p.snare[s]) sources.push(...snare(t));
    if (p.hat[s]) sources.push(...hat(t));
    if (p.synth[s]) sources.push(...synth(t, song.pitch[s], length));
    if (sources.length) pending.push({ t, sources });
  }
  function schedule() {
    const now = ctx.currentTime;
    while (pending.length && pending[0].t < now) pending.shift();
    while (next < now + AHEAD) {
      play(step, next);
      queue.push({ step, t: next });
      next += 60 / song.bpm / 4;
      step = (step + 1) % STEPS;
    }
  }

  /** Starts from the step after the held one; must run inside a user gesture the first time. */
  function start() {
    if (api.running) return;
    if (!ctx) build();
    clearTimeout(sleep);
    ctx.resume();
    queue.length = 0;
    next = ctx.currentTime + 0.04;
    api.running = true;
    schedule();
    timer = setInterval(schedule, LOOKAHEAD);
  }
  /** Holds on the step now sounding: notes queued past it are cancelled and the context sleeps. */
  function stop() {
    if (!api.running) return;
    api.running = false;
    clearInterval(timer);
    held = position();
    const now = ctx.currentTime;
    for (const { t, sources } of pending) if (t > now) for (const src of sources) src.stop(0);
    pending.length = 0;
    queue.length = 0;
    step = (held + 1) % STEPS;
    sleep = setTimeout(() => ctx.suspend(), 600);
  }
  /** The step sounding now by the audio clock, or the held step. */
  function position() {
    if (!api.running) return held;
    const now = ctx.currentTime;
    while (queue.length > 1 && queue[1].t <= now) queue.shift();
    return queue.length && queue[0].t <= now ? queue[0].step : held;
  }
  /** Applies gain, cutoff and resonance from `song`. */
  function set() {
    if (!ctx) return;
    const t = ctx.currentTime;
    out.gain.setTargetAtTime(gainOf(song.gain), t, 0.01);
    filter.frequency.setTargetAtTime(song.cutoff, t, 0.01);
    filter.Q.setTargetAtTime(song.reso, t, 0.01);
  }
  return api;
}

const SVG = "http://www.w3.org/2000/svg";
const SEGMENTS = 24, FLOOR = -48, SCALE_DB = [0, -6, -12, -24, -36, -48];
const TEMPO = { min: 60, max: 180, travel: 2 };
const TRAVEL = 192;
const PATTERN = {
  kick: "x...x...x...x...",
  snare: "....x.......x...",
  hat: "..x...x...x...x.",
  synth: "x..x..x.x.xx..x.",
};
const PITCH = [0, 0, 0, 2, 0, 0, 4, 0, 3, 0, 1, 2, 0, 0, 5, 0];
const WAVES = ["sine", "square", "saw"];
const OSC = { sine: "sine", square: "square", saw: "sawtooth" };
const signed = (v) => (v > 0 ? "+" : v < 0 ? "−" : "") + Math.abs(v);
const KNOBS = [
  { key: "gain", steps: 36, value: 24, map: (k) => k - 30, text: (v) => copy("readout.db", { value: signed(v) }) },
  { key: "cutoff", steps: 48, value: 30, map: (k) => Math.round(80 * Math.pow(150, k / 48)), text: (v) => copy("readout.hz", { value: v }) },
  { key: "reso", steps: 40, value: 8, map: (k) => 0.5 + k * 0.45, text: (v) => copy("readout.q", { value: v.toFixed(1) }) },
];

function el(tag, cls, attrs = {}, ...kids) {
  const node = document.createElement(tag);
  if (cls) node.className = cls;
  for (const [k, v] of Object.entries(attrs)) node.setAttribute(k, v);
  node.append(...kids);
  return node;
}
function svg(tag, attrs = {}) {
  const node = document.createElementNS(SVG, tag);
  for (const [k, v] of Object.entries(attrs)) node.setAttribute(k, v);
  return node;
}

/** Vertical drag and slider keys on `target`: `get()` and `set(v)` in whole steps of 0..max, `px` per step. */
function slide(target, max, px, get, set, page = Math.max(2, Math.round(max / 10))) {
  let from = 0, start = 0;
  target.addEventListener("pointerdown", (e) => {
    if (e.button) return;
    e.preventDefault();
    target.focus({ preventScroll: true });
    target.setPointerCapture(e.pointerId);
    from = e.clientY;
    start = get();
    target.classList.add("drag");
  });
  target.addEventListener("pointermove", (e) => {
    if (target.hasPointerCapture(e.pointerId)) set(clamp(start + Math.round((from - e.clientY) / px), 0, max));
  });
  const end = () => target.classList.remove("drag");
  target.addEventListener("pointerup", end);
  target.addEventListener("pointercancel", end);
  target.addEventListener("keydown", (e) => {
    const moves = { ArrowUp: 1, ArrowRight: 1, ArrowDown: -1, ArrowLeft: -1, PageUp: page, PageDown: -page };
    let v;
    if (e.key === "Home") v = 0;
    else if (e.key === "End") v = max;
    else if (e.key in moves) v = get() + moves[e.key];
    else return;
    e.preventDefault();
    set(clamp(v, 0, max));
  });
}

export function mount(section) {
  const song = {
    bpm: 112, wave: "", gain: 0, cutoff: 0, reso: 0,
    pattern: Object.fromEntries(ROWS.map((r) => [r, [...PATTERN[r]].map((c) => c === "x")])),
    pitch: [...PITCH],
  };
  const knobs = KNOBS.map((k) => ({ ...k, k: k.value }));
  for (const k of knobs) song[k.key] = k.map(k.k);
  const audio = engine(song);
  const root = el("div", "ins");

  // ---------- transport: RUN / HOLD and the tempo readout
  const transport = el("div", "ins-transport");
  const run = el("button", "btn lamp ins-run", { type: "button", "aria-pressed": "false" }, copy("transport.run"));
  const hold = el("button", "btn lamp ins-hold", { type: "button", "aria-pressed": "true" }, copy("transport.hold"));
  const [, unit] = copy("seq.bpm", { value: "\u0000" }).split("\u0000");
  const numeral = el("span", "numeral ins-numeral", { "aria-hidden": "true" });
  const tempoRuler = el("span", "ins-ruler", { "aria-hidden": "true", "data-secondary": "" });
  for (let v = TEMPO.min; v <= TEMPO.max; v += 10) {
    const mark = el("i", (v - TEMPO.min) % 60 ? "" : "major");
    mark.style.left = `calc(${(v - TEMPO.min) / (TEMPO.max - TEMPO.min)} * (100% - 1px))`;
    tempoRuler.append(mark);
  }
  const tempoMarker = el("i", "marker");
  tempoRuler.append(tempoMarker);
  const tempo = el("div", "ins-tempo", { role: "slider", tabindex: "0", "aria-label": unit.trim(), "aria-valuemin": TEMPO.min, "aria-valuemax": TEMPO.max },
    numeral, el("span", "label ins-unit", { "aria-hidden": "true" }, unit.trim()), tempoRuler);
  const setTempo = (v) => {
    song.bpm = v;
    numeral.textContent = String(v);
    tempo.setAttribute("aria-valuenow", v);
    tempo.setAttribute("aria-valuetext", copy("seq.bpm", { value: v }));
    tempoMarker.style.left = `calc(${(v - TEMPO.min) / (TEMPO.max - TEMPO.min)} * (100% - 1px))`;
  };
  slide(tempo, TEMPO.max - TEMPO.min, TEMPO.travel, () => song.bpm - TEMPO.min, (v) => setTempo(v + TEMPO.min), 10);
  setTempo(song.bpm);
  transport.append(el("div", "ins-keys", {}, run, hold), tempo);
  intent(transport);

  // ---------- voice: GAIN / CUTOFF / RESO and the wave selector
  const voice = el("div", "ins-voice");
  const dials = el("div", "ins-knobs");
  for (const k of knobs) dials.append(knob(k));
  const waves = el("div", "ins-wave", { role: "radiogroup" });
  const waveButtons = WAVES.map((w) => el("button", "lamp", { type: "button", role: "radio", "data-wave": w }, copy("wave." + w)));
  const setWave = (w, focus) => {
    song.wave = OSC[w];
    for (const b of waveButtons) {
      const on = b.dataset.wave === w;
      b.setAttribute("aria-checked", String(on));
      b.tabIndex = on ? 0 : -1;
      if (on && focus) b.focus();
    }
  };
  waveButtons.forEach((b, i) => {
    b.addEventListener("click", () => setWave(b.dataset.wave));
    b.addEventListener("keydown", (e) => {
      const d = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[e.key];
      if (!d) return;
      e.preventDefault();
      setWave(WAVES[(i + d + WAVES.length) % WAVES.length], true);
    });
  });
  waves.append(...waveButtons);
  setWave("saw");
  voice.append(dials, waves);

  function knob(k) {
    const dial = el("div", "ins-dial", { role: "slider", tabindex: "0", "aria-label": copy("knob." + k.key), "aria-valuemin": 0, "aria-valuemax": k.steps });
    const face = svg("svg", { viewBox: "0 0 96 96", "aria-hidden": "true" });
    const ticks = [];
    for (let i = 0; i <= 27; i++) {
      const a = (-135 + i * 10) * Math.PI / 180, r0 = i % 2 ? 42 : 38;
      const line = svg("line", { x1: 48 + Math.sin(a) * r0, y1: 48 - Math.cos(a) * r0, x2: 48 + Math.sin(a) * 47, y2: 48 - Math.cos(a) * 47 });
      ticks.push(line);
      face.append(line);
    }
    const hand = svg("g", { class: "hand" });
    hand.append(svg("circle", { cx: 48, cy: 48, r: 28 }), svg("line", { x1: 48, y1: 26, x2: 48, y2: 40 }));
    face.append(hand);
    const value = el("span", "ins-value", { "aria-hidden": "true" });
    dial.append(face);
    const set = (v) => {
      k.k = v;
      const real = k.map(v), frac = v / k.steps, lit = Math.floor(frac * 27 + 1e-6);
      song[k.key] = real;
      audio.set();
      hand.setAttribute("transform", `rotate(${-135 + frac * 270} 48 48)`);
      ticks.forEach((t, i) => t.setAttribute("class", i < lit ? "lit" : i === lit ? "now" : ""));
      value.textContent = k.text(real);
      dial.setAttribute("aria-valuenow", v);
      dial.setAttribute("aria-valuetext", k.text(real));
    };
    slide(dial, k.steps, TRAVEL / k.steps, () => k.k, set);
    set(k.k);
    return el("div", "ins-knob", {}, dial, el("span", "label ins-name", { "aria-hidden": "true" }, copy("knob." + k.key)), value);
  }

  // ---------- scope and meters
  const scope = el("canvas", "ins-scope-canvas", { role: "img", "aria-label": copy("scope.label") });
  const scopeBox = el("div", "ins-scope", {}, scope);
  const meters = ["left", "right"].map((side) => ({ canvas: el("canvas", "", { "aria-hidden": "true" }), side, level: FLOOR, lit: -1, peak: 0, at: 0, drawn: "" }));
  const scale = el("div", "ins-scale", { "aria-hidden": "true" });
  for (const db of SCALE_DB) {
    const mark = el("span", "", {}, db ? signed(db) : "0");
    mark.style.bottom = `calc(${(db - FLOOR) / -FLOOR} * (100% + 4px) - 2px)`;
    scale.append(mark);
  }
  const vu = el("div", "ins-vu",
    {}, ...meters.map((m) => el("div", "ins-meter ins-meter-" + m.side, {}, el("div", "ins-bar", {}, m.canvas), el("span", "label", {}, copy("vu." + m.side)))));
  vu.insertBefore(scale, vu.lastChild);

  // ---------- sequencer
  const seq = el("div", "ins-seq", { "data-keys": "" });
  const ruler = el("div", "ins-track ins-steps-ruler", { "aria-hidden": "true" }, el("span"));
  const rulerSteps = el("div", "ins-steps");
  const cells = [];
  for (let g = 0; g < 4; g++) {
    const group = el("div", "ins-group");
    for (let i = g * 4; i < g * 4 + 4; i++) {
      const cell = el("span", "ins-cell", {}, i % 4 ? "" : pad(i + 1));
      cells.push(cell);
      group.append(cell);
    }
    rulerSteps.append(group);
  }
  ruler.append(rulerSteps);
  seq.append(ruler);
  const pads = [], lamps = [];
  let focusRow = 0, focusStep = 0, dragged = false;
  ROWS.forEach((row, r) => {
    const name = copy("seq." + row);
    const lamp = el("span", "label lamp ins-row", { "aria-hidden": "true" }, name);
    const steps = el("div", "ins-steps", { role: "group", "aria-label": name });
    const line = [];
    for (let g = 0; g < 4; g++) {
      const group = el("div", "ins-group");
      for (let i = g * 4; i < g * 4 + 4; i++) {
        const b = el("button", "ins-pad", { type: "button", "aria-label": `${name} ${pad(i + 1)}`, tabindex: r || i ? "-1" : "0" });
        if (row === "synth") b.append(el("i"));
        b.addEventListener("click", () => {
          if (dragged) return;
          song.pattern[row][i] = !song.pattern[row][i];
          paint(r, i);
        });
        b.addEventListener("focus", () => { focusRow = r; focusStep = i; });
        if (row === "synth") pitchDrag(b, i);
        line.push(b);
        group.append(b);
      }
      steps.append(group);
    }
    pads.push(line);
    lamps.push(lamp);
    seq.append(el("div", "ins-track", {}, lamp, steps));
  });
  function paint(r, i) {
    const b = pads[r][i], on = song.pattern[ROWS[r]][i];
    b.setAttribute("aria-pressed", String(on));
    if (ROWS[r] === "synth") b.style.setProperty("--p", song.pitch[i] / (LEVELS - 1));
  }
  function pitch(i, d) {
    song.pitch[i] = clamp(song.pitch[i] + d, 0, LEVELS - 1);
    paint(3, i);
  }
  function pitchDrag(b, i) {
    let from = null, start = 0;
    b.addEventListener("pointerdown", (e) => {
      dragged = false;
      if (e.pointerType === "touch" || e.button || !song.pattern.synth[i]) return;
      b.setPointerCapture(e.pointerId);
      from = e.clientY;
      start = song.pitch[i];
    });
    b.addEventListener("pointermove", (e) => {
      if (from === null || !b.hasPointerCapture(e.pointerId)) return;
      const dy = from - e.clientY;
      if (Math.abs(dy) < 6 && !dragged) return;
      dragged = true;
      song.pitch[i] = start;
      pitch(i, Math.round(dy / 8));
    });
    const end = () => { from = null; setTimeout(() => { dragged = false; }); };
    b.addEventListener("pointerup", end);
    b.addEventListener("pointercancel", end);
  }
  seq.addEventListener("keydown", (e) => {
    if (!e.target.classList.contains("ins-pad")) return;
    if (e.shiftKey && (e.key === "ArrowUp" || e.key === "ArrowDown")) {
      if (focusRow === 3 && song.pattern.synth[focusStep]) pitch(focusStep, e.key === "ArrowUp" ? 1 : -1);
      e.preventDefault();
      return;
    }
    const moves = { ArrowLeft: [0, -1], ArrowRight: [0, 1], ArrowUp: [-1, 0], ArrowDown: [1, 0] };
    let r = focusRow, i = focusStep;
    if (e.key in moves) {
      r = clamp(r + moves[e.key][0], 0, ROWS.length - 1);
      i = (i + moves[e.key][1] + STEPS) % STEPS;
    } else if (e.key === "Home") i = 0;
    else if (e.key === "End") i = STEPS - 1;
    else return;
    e.preventDefault();
    pads[focusRow][focusStep].tabIndex = -1;
    pads[r][i].tabIndex = 0;
    pads[r][i].focus();
  });
  ROWS.forEach((_, r) => { for (let i = 0; i < STEPS; i++) paint(r, i); });

  root.append(transport, voice, scopeBox, vu, seq);
  section.querySelector(".mount").append(root);

  // ---------- playhead: column, ruler cell and row lamps follow the step sounding now
  let shown = -1;
  function playhead(s, force) {
    if (s === shown && !force) return;
    if (shown >= 0) {
      cells[shown].classList.remove("now");
      for (const line of pads) line[shown].classList.remove("now");
    }
    shown = s;
    lamps.forEach((lamp, r) => lamp.classList.toggle("on", s >= 0 && audio.running && song.pattern[ROWS[r]][s]));
    if (s < 0) return;
    cells[s].classList.add("now");
    for (const line of pads) line[s].classList.add("now");
  }

  // ---------- canvases: sized by observer, coloured by role, drawn only while something moves
  let colors = {}, dpr = 1, grat = null;
  const wave = new Float32Array(2048), level = new Float32Array(1024);
  const readColors = () => {
    for (const name of ["--foreground", "--muted", "--muted-foreground", "--accent", "--ely-led-off"]) colors[name] = role(root, name);
  };
  function fit(canvas) {
    const r = canvas.getBoundingClientRect();
    dpr = Math.min(devicePixelRatio || 1, 3);
    canvas.width = Math.max(1, Math.round(r.width * dpr));
    canvas.height = Math.max(1, Math.round(r.height * dpr));
  }
  function graticule() {
    const { width: w, height: h } = scope;
    grat = Object.assign(document.createElement("canvas"), { width: w, height: h });
    const g = grat.getContext("2d"), line = Math.max(1, Math.round(dpr)), o = line % 2 ? 0.5 : 0;
    const x = (i) => Math.round(i * (w - line) / 10) + o + (line - 1) / 2, y = (j) => Math.round(j * (h - line) / 8) + o + (line - 1) / 2;
    g.lineWidth = line;
    g.strokeStyle = colors["--muted"];
    g.beginPath();
    for (let i = 0; i <= 10; i++) { g.moveTo(x(i), 0); g.lineTo(x(i), h); }
    for (let j = 0; j <= 8; j++) { g.moveTo(0, y(j)); g.lineTo(w, y(j)); }
    g.stroke();
    g.strokeStyle = colors["--muted-foreground"];
    g.beginPath();
    const minor = 4 * dpr;
    for (let i = 0; i < 50; i++) {
      const px = Math.round(i * (w - line) / 50) + o;
      g.moveTo(px, y(4) - minor); g.lineTo(px, y(4) + minor);
    }
    for (let j = 0; j < 40; j++) {
      const py = Math.round(j * (h - line) / 40) + o;
      g.moveTo(x(5) - minor, py); g.lineTo(x(5) + minor, py);
    }
    g.stroke();
  }
  function drawScope(live) {
    const c = scope.getContext("2d"), { width: w, height: h } = scope;
    c.clearRect(0, 0, w, h);
    if (grat) c.drawImage(grat, 0, 0);
    c.strokeStyle = colors["--accent"];
    c.lineWidth = 1.5 * dpr;
    c.lineJoin = "round";
    c.beginPath();
    if (!live || !audio.scope) {
      c.moveTo(0, h / 2);
      c.lineTo(w, h / 2);
      c.stroke();
      return;
    }
    audio.scope.getFloatTimeDomainData(wave);
    const span = 1024;
    let start = 0;
    for (let i = 1; i < wave.length - span; i++) if (wave[i - 1] < 0 && wave[i] >= 0) { start = i; break; }
    for (let i = 0; i < span; i++) {
      const px = i / (span - 1) * w, py = h / 2 - clamp(wave[start + i] * 1.6, -1, 1) * (h / 2 - c.lineWidth);
      if (i) c.lineTo(px, py);
      else c.moveTo(px, py);
    }
    c.stroke();
  }
  function meter(m, time, dt) {
    const node = audio.running ? audio[m.side] : null;
    let db = FLOOR - 1;
    if (node) {
      node.getFloatTimeDomainData(level);
      let peak = 0;
      for (let i = 0; i < level.length; i++) peak = Math.max(peak, Math.abs(level[i]));
      db = peak > 0 ? 20 * Math.log10(peak) : FLOOR - 1;
    }
    m.level = db > m.level ? db : Math.max(db, m.level - 0.036 * dt);
    const lit = clamp(Math.ceil((m.level - FLOOR) / 2), 0, SEGMENTS);
    if (lit >= m.peak) { m.peak = lit; m.at = time; }
    else if (time - m.at > T5) { m.peak -= 1; m.at += T1; }
    const key = lit + ":" + m.peak;
    if (key === m.drawn) return lit > 0 || m.peak > 0;
    m.drawn = key;
    drawMeter(m, lit);
    return lit > 0 || m.peak > 0;
  }
  function drawMeter(m, lit) {
    const canvas = m.canvas, c = canvas.getContext("2d"), { width: w, height: h } = canvas;
    const vertical = h > w, gap = 4 * dpr, length = vertical ? h : w;
    const pitch = (length + gap) / SEGMENTS;
    c.clearRect(0, 0, w, h);
    for (let i = 0; i < SEGMENTS; i++) {
      c.fillStyle = i === m.peak - 1 ? colors["--accent"] : i < lit ? colors["--foreground"] : colors["--ely-led-off"];
      const a = Math.round(i * pitch), b = Math.round((i + 1) * pitch - gap);
      if (vertical) c.fillRect(0, h - b, w, b - a);
      else c.fillRect(a, 0, b - a, h);
    }
  }

  let stopJob = null, seen = false;
  function frame(time, dt) {
    if (!seen) {
      stopJob = null;
      return false;
    }
    playhead(audio.position());
    drawScope(audio.running);
    let moving = false;
    for (const m of meters) moving = meter(m, time, dt) || moving;
    if (audio.running || moving) return true;
    stopJob = null;
    return false;
  }
  const animate = () => { if (seen) stopJob ??= tick(frame); };
  function repaint() {
    readColors();
    if (scope.width > 1) graticule();
    drawScope(false);
    for (const m of meters) { m.drawn = ""; drawMeter(m, 0); }
    if (audio.running) animate();
  }
  new ResizeObserver(() => {
    fit(scope);
    for (const m of meters) fit(m.canvas);
    repaint();
  }).observe(root);
  theme.on(repaint);

  // ---------- transport state: sound starts only from RUN; leaving the view or hiding the tab holds
  function setRun(on) {
    if (on === audio.running) return;
    if (on) audio.start();
    else audio.stop();
    run.setAttribute("aria-pressed", String(on));
    hold.setAttribute("aria-pressed", String(!on));
    playhead(audio.position(), true);
    animate();
  }
  run.addEventListener("click", () => setRun(true));
  hold.addEventListener("click", () => setRun(false));
  visible(section, null, () => setRun(false));
  visible(root, () => { seen = true; animate(); }, () => { seen = false; });
  document.addEventListener("visibilitychange", () => { if (document.hidden) setRun(false); });

  // ---------- power-on: one sweep of the playhead across the columns when the panel first comes into view
  visible(seq, () => {
    if (audio.running) return;
    stepper(STEPS + 1, T1, (p) => {
      const s = Math.round(p * (STEPS + 1)) - 1;
      if (!audio.running) playhead(s < STEPS ? s : -1);
    });
  }, null, "0px 0px -20% 0px", true);
}

// Usage (from video/, needs Chrome, Playwright, ffmpeg): node score/render.mjs [--keep] [--reuse] [--scope] — renders score.js through the site's voices, plus the bundled whoosh (Pixabay licence) on the four sheet feeds, into assets/audio/score.wav (−14 LUFS, ≤ −1 dBTP) and writes assets/lib/scope.js (--scope: only scope.js, from the existing score.wav).
import { createRequire } from "node:module";
import { execFileSync, spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, writeFileSync, rmSync } from "node:fs";
import { pathToFileURL } from "node:url";
import { resolve } from "node:path";

const require = createRequire(import.meta.url);
const { chromium } = require(process.env.LOCALAPPDATA + "/npm-cache/_npx/e41f203b7505f1fb/node_modules/playwright");
const RATE = 48000, TARGET = -14, CEILING = -3, TMP = ".tmp-score", RAW = `${TMP}/raw.f32`, WAV = "assets/audio/score.wav";
const SCOPE = { start: 96, end: 136, fps: 60, points: 200, window: 960, fill: 0.9 }, SCOPE_ONLY = process.argv.includes("--scope");
// Sheet feeds (film s, 24 frames each): the whoosh peaks one frame after a feed's fastest frame (its 12th), OVER dB over the bed, which dips (at most DIP dB, 20 ms ramps) where a whoosh that loud would hit the limiter.
const FEEDS = [96.0, 144.0, 200.0, 247.6], SFX = "assets/sfx/whoosh.mp3", SFX_PEAK = 0.162, OVER = 4.5, DIP = 12, MIX = `${TMP}/mix.f32`;

mkdirSync(TMP, { recursive: true });
mkdirSync("assets/audio", { recursive: true });

// 1. Offline render in Chrome (about 4 minutes); --reuse keeps the last raw render while tuning the mix.
if (!SCOPE_ONLY && !(process.argv.includes("--reuse") && existsSync(RAW))) {
const browser = await chromium.launch({ channel: "chrome" });
const page = await browser.newPage();
page.on("pageerror", (e) => { throw e; });
await page.goto(pathToFileURL(resolve("score/render.html")).href);
const floats = await page.evaluate(() => render());
const bytes = floats * 4, parts = [];
for (let at = 0; at < bytes; at += 8 << 20) parts.push(Buffer.from(await page.evaluate(([a, b]) => slice(a, b), [at, Math.min(bytes, at + (8 << 20))]), "base64"));
await browser.close();
writeFileSync(RAW, Buffer.concat(parts));
}

const ff = (args) => execFileSync("ffmpeg", ["-hide_banner", "-nostats", ...args], { stdio: ["ignore", "pipe", "pipe"], maxBuffer: 1 << 30 });
function loudness(args) {
  const r = spawnSync("ffmpeg", ["-hide_banner", "-nostats", ...args, "-af", "loudnorm=I=-14:TP=-1:print_format=json", "-f", "null", "-"], { encoding: "utf8", maxBuffer: 1 << 26 });
  const json = JSON.parse(r.stderr.match(/\{[^{}]*"input_i"[^{}]*\}/)[0]);
  return { i: +json.input_i, tp: +json.input_tp, lra: +json.input_lra };
}

if (!SCOPE_ONLY) {
// 2. Master the bed: cut it at 20 kHz (the render's noise reaches 24 kHz, where peak meters disagree), then gain to −14 LUFS through a true-peak limiter, measured again until both hold.
const UP = 4, LOOK = RATE * 0.004, PAD = 16, REL = 1 - Math.exp(-1 / (RATE * 0.08)), SAFE = Math.pow(10, (CEILING - 0.1) / 20);
const f32 = (path) => ["-f", "f32le", "-ar", String(RATE), "-ac", "2", "-i", path], BED = `${TMP}/bed.wav`, CUT = `${TMP}/cut.f32`;
const decode = (path) => { const b = ff(["-i", path, "-f", "f32le", "-ar", String(RATE), "-ac", "2", "-"]); return new Float32Array(b.buffer.slice(b.byteOffset, b.byteOffset + b.length)); };
/** Per sample of `input` (n frames), the highest |x| of either channel over the UP oversampled points from it to the next. */
function peaks(input, n) {
  const b = ff([...input, "-af", `aresample=${RATE * UP}:resampler=soxr`, "-f", "f32le", "-"]), up = new Float32Array(b.buffer, b.byteOffset, b.length / 4), env = new Float32Array(n);
  for (let j = 0; j < up.length; j++) { const k = Math.min(n - 1, Math.floor(j / (2 * UP))), v = Math.abs(up[j]); if (v > env[k]) env[k] = v; }
  return env;
}
/** `x` with `db` of gain, its oversampled peaks `env` held under SAFE: each peak's gain holds PAD frames either side, is reached by a LOOK-frame ramp and released at REL. */
function limit(x, env, db) {
  const n = env.length, g = Math.pow(10, db / 20), need = (i) => Math.min(1, SAFE / (env[i] * g)), queue = new Int32Array(n), sum = new Float64Array(n + 1), y = new Float32Array(2 * n);
  let head = 0, tail = 0, held = 1;
  for (let i = 0; i < n; i++) {
    while (tail > head && need(queue[tail - 1]) >= need(i)) tail--;
    queue[tail++] = i;
    if (queue[head] <= i - LOOK - 2 * PAD) head++;
    held = Math.min(need(queue[head]), held + (1 - held) * REL);
    sum[i + 1] = sum[i] + held;
  }
  for (let i = 0; i < n; i++) {
    const a = Math.min(n - 1, i + PAD), b = Math.min(n, i + PAD + LOOK), k = g * (sum[b] - sum[a]) / (b - a);
    y[2 * i] = x[2 * i] * k;
    y[2 * i + 1] = x[2 * i + 1] * k;
  }
  return y;
}
ff(["-y", ...f32(RAW), "-af", `aresample=44100:resampler=soxr,aresample=${RATE}:resampler=soxr`, "-f", "f32le", CUT]);
const cutFile = readFileSync(CUT), cut = new Float32Array(cutFile.buffer, cutFile.byteOffset, cutFile.length / 4), cutEnv = peaks(f32(CUT), cut.length / 2);
let gain = TARGET - loudness(f32(CUT)).i, mastered;
for (let pass = 0; ; pass++) {
  writeFileSync(MIX, Buffer.from(limit(cut, cutEnv, gain).buffer));
  ff(["-y", ...f32(MIX), "-c:a", "pcm_s16le", BED]);
  mastered = loudness(["-i", BED]);
  console.log(`pass ${pass}: gain ${gain.toFixed(2)} dB -> ${mastered.i} LUFS, ${mastered.tp} dBTP`);
  if (Math.abs(mastered.i - TARGET) <= 0.2 && mastered.tp <= CEILING) break;
  if (pass === 7) throw new Error(`bed ${mastered.i} LUFS, ${mastered.tp} dBTP after 8 passes, want ${TARGET} ± 0.2 LUFS under ${CEILING} dBTP`);
  gain += 1.4 * (TARGET - mastered.i);
}

// 3. The sheet feeds: each whoosh OVER dB over the bed it plays on (K-weighted, BS.1770, +0.1 to +0.4 s); where that would drive its peak into the limiter, the bed dips under it instead.
const bed = decode(BED), fx = decode(SFX), whoosh = new Float32Array(fx.length);
whoosh.set(fx);
const K = [[[1.53512485958697, -2.69169618940638, 1.19839281085285], [-1.69065929318241, 0.73248077421585]], [[1, -2, 1], [-1.99004745483398, 0.99007225036621]]];
/** K-weighted power of `get(i, channel)` over samples [from, to), with half a second of filter warm-up before it. */
function kpower(get, from, to) {
  let sum = 0;
  for (let c = 0; c < 2; c++) {
    const z = K.map(() => [0, 0, 0, 0]);
    for (let i = from - RATE / 2; i < to; i++) {
      let x = get(i, c);
      K.forEach(([b, a], n) => { const [x1, x2, y1, y2] = z[n], y = b[0] * x + b[1] * x1 + b[2] * x2 - a[0] * y1 - a[1] * y2; z[n] = [x, x1, y, y1]; x = y; });
      if (i >= from) sum += x * x;
    }
  }
  return sum / (to - from);
}
const LEN = whoosh.length / 2, RAMP = RATE / 50, maxDb = CEILING - 1 - 20 * Math.log10(whoosh.reduce((m, v) => Math.max(m, Math.abs(v)), 0));
const feeds = FEEDS.map((feed) => {
  const start = Math.round((feed + 13 / 60 - SFX_PEAK) * RATE), from = Math.round((feed + 0.1) * RATE), to = Math.round((feed + 0.4) * RATE);
  const dip = (i, d) => { const x = i - start, w = x < -RAMP || x > LEN + RAMP ? 0 : x < 0 ? 0.5 + 0.5 * Math.cos(Math.PI * x / RAMP) : x > LEN ? 0.5 + 0.5 * Math.cos(Math.PI * (x - LEN) / RAMP) : 1; return Math.pow(10, -d * w / 20); };
  const pFx = kpower((i, c) => whoosh[2 * (i - start) + c] || 0, from, to), level = (d) => OVER - 10 * Math.log10(pFx / kpower((i, c) => bed[2 * i + c] * dip(i, d), from, to));
  const d = Math.max(0, level(0) - maxDb);
  return { feed, start, from, to, d, level, dip };
});
let mix, out, final;
for (let round = 0; round < 8; round++) {
mix = bed.slice();
for (const f of feeds) {
  f.d = Math.min(DIP, f.d); f.g = f.level(f.d);
  for (let i = f.start - RAMP; i < f.start + LEN + RAMP; i++) for (let c = 0; c < 2; c++) mix[2 * i + c] = mix[2 * i + c] * f.dip(i, f.d) + (whoosh[2 * (i - f.start) + c] || 0) * Math.pow(10, f.g / 20);
}
writeFileSync(MIX, Buffer.from(mix.buffer));
out = limit(mix, peaks(f32(MIX), mix.length / 2), 0);
for (const f of feeds) {
  // The limiter's gain, as 5 ms RMS of its output over its input, applied to whoosh and bed apart: the whoosh's level over the bed as heard.
  const lim = (i) => { let a = 0, b = 0; for (let j = i - 120; j < i + 120; j++) for (let c = 0; c < 2; c++) { a += out[2 * j + c] ** 2; b += mix[2 * j + c] ** 2; } return b > 0 ? Math.min(1, Math.sqrt(a / b)) : 1; };
  const gains = new Float32Array(f.to - f.from + RATE / 2).map((_, k) => lim(f.from - RATE / 2 + k)), at = (i) => gains[i - f.from + RATE / 2] ?? 1;
  const fxAt = (i, c) => (whoosh[2 * (i - f.start) + c] || 0) * Math.pow(10, f.g / 20) * at(i), bedAt = (i, c) => bed[2 * i + c] * f.dip(i, f.d) * at(i);
  f.heard = 10 * Math.log10(kpower(fxAt, f.from, f.to) / kpower(bedAt, f.from, f.to));
  f.most = -20 * Math.log10(Math.min(...gains));
}
console.log(`round ${round}: ${feeds.map((f) => `${f.feed}s dip ${f.d.toFixed(1)} -> ${f.heard.toFixed(1)} dB`).join(", ")}`);
if (feeds.every((f) => f.heard >= OVER - 0.3 || f.d >= DIP)) break;
for (const f of feeds) if (f.heard < OVER - 0.3) f.d += OVER - f.heard;
}
// Outside the feeds the film keeps the mastered bed as it was (a second limiter pass would move its peaks): the limited feeds are spliced in with 10 ms crossfades.
const film = bed.slice(), fade = RATE / 100;
for (const f of feeds) for (let i = f.start - RAMP - RATE / 10; i < f.start + LEN + RAMP + RATE / 10; i++) {
  const w = Math.min(1, (i - (f.start - RAMP - RATE / 10)) / fade, (f.start + LEN + RAMP + RATE / 10 - i) / fade);
  for (let c = 0; c < 2; c++) film[2 * i + c] = bed[2 * i + c] * (1 - w) + out[2 * i + c] * w;
}
writeFileSync(MIX, Buffer.from(film.buffer));
ff(["-y", "-f", "f32le", "-ar", String(RATE), "-ac", "2", "-i", MIX, "-c:a", "pcm_s16le", WAV]);
final = loudness(["-i", WAV]);
for (const f of feeds) {
  console.log(`sheet feed ${f.feed}s: whoosh ${(f.start / RATE).toFixed(3)}–${((f.start + LEN) / RATE).toFixed(3)}s, peak ${(f.feed + 13 / 60).toFixed(3)}s, gain ${f.g.toFixed(1)} dB, bed dip ${f.d.toFixed(1)} dB, limiter up to ${f.most.toFixed(1)} dB, ${f.heard.toFixed(1)} dB over the bed`);
}
console.log(`bed ${mastered.i} LUFS ${mastered.tp} dBTP; final ${final.i} LUFS ${final.tp} dBTP LRA ${final.lra}`);
if (Math.abs(final.i - TARGET) > 0.2 || final.tp > CEILING) throw new Error(`${WAV}: ${final.i} LUFS, ${final.tp} dBTP, want ${TARGET} ± 0.2 LUFS under ${CEILING} dBTP`);
}


// 4. The scope trace (triggered on a rising zero crossing of the mono mix, one gain for the chapter: its highest point at SCOPE.fill of the half-height) and L/R levels for every chapter frame.
const pcm = ff(["-i", WAV, "-f", "f32le", "-ac", "2", "-"]);
const s = new Float32Array(pcm.buffer, pcm.byteOffset, pcm.length / 4);
const mono = (i) => (s[2 * i] + s[2 * i + 1]) / 2;
const frames = (SCOPE.end - SCOPE.start) * SCOPE.fps;
const traces = new Float32Array(frames * SCOPE.points), wave = new Int8Array(frames * SCOPE.points), vu = new Uint8Array(frames * 2);
for (let f = 0; f < frames; f++) {
  const at = Math.round((SCOPE.start + f / SCOPE.fps) * RATE);
  let trigger = at, armed = false, smooth = mono(at);
  for (let i = at; i < at + 1600; i++) {
    smooth += (mono(i) - smooth) * 0.2;
    if (smooth < -0.02) armed = true;
    else if (armed && smooth >= 0) { trigger = i; break; }
  }
  for (let p = 0; p < SCOPE.points; p++) {
    const v = mono(trigger + Math.round(p * SCOPE.window / (SCOPE.points - 1)));
    traces[f * SCOPE.points + p] = v;
  }
  for (let c = 0; c < 2; c++) {
    let sum = 0;
    for (let i = at - 14400; i < at; i++) sum += s[2 * i + c] * s[2 * i + c];
    const db = 10 * Math.log10(sum / 14400 + 1e-12) + 3;
    vu[f * 2 + c] = Math.max(0, Math.min(255, Math.round(-db * 4)));
  }
}
const peak = traces.reduce((m, v) => Math.max(m, Math.abs(v)), 0), gain = SCOPE.fill / peak;
traces.forEach((v, i) => { wave[i] = Math.round(v * gain * 127); });
console.log(`scope: chapter peak ${peak.toFixed(4)} (${(20 * Math.log10(peak)).toFixed(2)} dBFS), trace gain ${gain.toFixed(4)}`);
// VU trim: the full groove of bars 54–59 reads about −3 VU on the needle.
const loud = [];
for (let f = (54 - 48) * 2 * SCOPE.fps; f < (60 - 48) * 2 * SCOPE.fps; f++) loud.push(-vu[f * 2] / 4);
loud.sort((a, b) => a - b);
const trim = Math.round(-3 - loud[loud.length >> 1]);
writeFileSync("assets/lib/scope.js", `// Generated by score/render.mjs from assets/audio/score.wav: the instruments chapter's scope trace (one GAIN for the chapter) and L/R meter levels per frame; TRIM sets the VU needle's 0.
(function () {
  const START = ${SCOPE.start}, FPS = ${SCOPE.fps}, FRAMES = ${frames}, POINTS = ${SCOPE.points};
  const bytes = (b64) => Uint8Array.from(atob(b64), (c) => c.charCodeAt(0));
  const WAVE = new Int8Array(bytes("${Buffer.from(wave.buffer).toString("base64")}").buffer);
  const VU = bytes("${Buffer.from(vu).toString("base64")}");
  const frame = (t) => Math.max(0, Math.min(FRAMES - 1, Math.round((t - START) * FPS)));
  window.SCOPE = {
    START, FPS, FRAMES, POINTS, TRIM: ${trim}, GAIN: ${gain.toFixed(4)}, PEAK: ${peak.toFixed(4)}, WINDOW_MS: ${(SCOPE.window / RATE * 1000).toFixed(1)},
    /** The trace at film time t: POINTS samples of the mix × GAIN (1 = the screen's half-height; the chapter's PEAK reaches 0.9), from a rising zero crossing. */
    trace: (t) => { const f = frame(t); return Array.from(WAVE.subarray(f * POINTS, (f + 1) * POINTS), (v) => v / 127); },
    /** RMS level in dBFS (+3, a sine at full scale reads 0) over the last 300 ms (a VU's integration time) on channel 0 (L) or 1 (R). */
    level: (t, channel) => -VU[frame(t) * 2 + channel] / 4,
  };
})();
`);
if (!process.argv.includes("--keep")) rmSync(TMP, { recursive: true, force: true });
console.log("wrote", SCOPE_ONLY ? "assets/lib/scope.js" : `${WAV} and assets/lib/scope.js`);

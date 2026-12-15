"""Builds the film's music (assets/audio/music.wav) and its beat data (assets/lib/music-data.js) from "Riptide" (Kevin MacLeod, incompetech.com, CC BY 4.0).
`python video/tools/music.py update` builds the 60 s update film's cut instead (assets/audio/update.wav, assets/lib/music-update-data.js)."""
import json
import sys
import subprocess
import urllib.request
from pathlib import Path

import numpy as np
import pyloudnorm
from scipy.ndimage import minimum_filter1d
from scipy.signal import resample_poly

VIDEO = Path(__file__).resolve().parents[1]
URL = "https://incompetech.com/music/royalty-free/mp3-royaltyfree/Riptide.mp3"
SOURCE = VIDEO / "assets" / "audio" / "riptide.mp3"
WAV = VIDEO / "assets" / "audio" / "music.wav"
DATA = VIDEO / "assets" / "lib" / "music-data.js"
RATE, LENGTH = 48000, 300.0
# The beat grid measured by `hyperframes beats` (693 beats, fitted): first beat and bar length in seconds.
T0, BAR = 0.0239, 1.875012
CUT = (46, 60)
# The update film: 32 bars of the source joined on downbeats: its riff (bars 0-7), the long riff (125-136) and the last riff to the track's own ending (162 on).
UPDATE = {"length": 60.0, "segments": [(0, 8), (125, 137), (162, None)],
          "wav": VIDEO / "assets" / "audio" / "update.wav", "data": VIDEO / "assets" / "lib" / "music-update-data.js"}
PRE, FADE = 0.03, 0.02
TARGET, CEILING = -14.0, -2.0
BANDS = [60, 120, 250, 500, 1000, 2000, 4000, 8000, 16000]
ENV_RATE = 100


def decode():
    if not SOURCE.exists():
        SOURCE.parent.mkdir(parents=True, exist_ok=True)
        request = urllib.request.Request(URL, headers={"User-Agent": "Mozilla/5.0"})
        SOURCE.write_bytes(urllib.request.urlopen(request, timeout=120).read())
        print(f"downloaded {SOURCE.name}: {SOURCE.stat().st_size} bytes")
    raw = subprocess.run(["ffmpeg", "-v", "error", "-i", str(SOURCE), "-f", "f32le", "-ac", "2", "-ar", str(RATE), "-"],
                         check=True, capture_output=True).stdout
    return np.frombuffer(raw, dtype=np.float32).reshape(-1, 2).astype(np.float64)


def edit(x):
    """Removes bars CUT[0]..CUT[1]-1, joining PRE s before each downbeat with an equal-power crossfade of FADE s."""
    a, b = (round((T0 + n * BAR - PRE) * RATE) for n in CUT)
    n = round(FADE * RATE)
    k = np.linspace(0, np.pi / 2, n)[:, None]
    joint = x[a:a + n] * np.cos(k) + x[b:b + n] * np.sin(k)
    y = np.concatenate([x[:a], joint, x[b + n:]])
    y = y[:round(LENGTH * RATE)]
    y[-round(0.05 * RATE):] *= np.linspace(1, 0, round(0.05 * RATE))[:, None]
    print(f"cut {(b - a) / RATE:.4f} s at {a / RATE:.4f} s; {len(y) / RATE:.2f} s")
    return y


def splice(x, segments, length):
    """Joins source bars [a, b) end to end, each join PRE s before its downbeat with an equal-power crossfade of FADE s."""
    n = round(FADE * RATE)
    k = np.linspace(0, np.pi / 2, n)[:, None]
    at = lambda bar: round((T0 + bar * BAR - PRE) * RATE)
    parts = []
    for i, (a, b) in enumerate(segments):
        start, stop = (0 if a == 0 else at(a)), (len(x) if b is None else at(b))
        parts.append(x[start:stop + (n if b is not None else 0)].copy())
    y = parts[0]
    for part in parts[1:]:
        joint = y[-n:] * np.cos(k) + part[:n] * np.sin(k)
        y = np.concatenate([y[:-n], joint, part[n:]])
    y = y[:round(length * RATE)]
    y[-round(0.05 * RATE):] *= np.linspace(1, 0, round(0.05 * RATE))[:, None]
    print(f"spliced {len(segments)} segments; {len(y) / RATE:.2f} s")
    return y


def peaks(y):
    """Per sample, the highest |x| of either channel over its 4x oversampled points."""
    up = np.maximum(*(np.abs(resample_poly(y[:, c].astype(np.float32), 4, 1)) for c in range(2)))
    return up[: len(y) * 4].reshape(-1, 4).max(axis=1)


def true_peak(y):
    return 20 * np.log10(peaks(y).max())


def limit(y, ceiling):
    """A 2 ms lookahead limiter on the oversampled peak; its gain recovers 12 dB per 80 ms."""
    need = np.minimum(1.0, 10 ** (ceiling / 20) / np.maximum(peaks(y), 1e-9))
    look = round(0.002 * RATE)
    ahead = minimum_filter1d(need, size=look + 1, origin=-(look // 2), mode="nearest")
    cut = -20 * np.log10(ahead)
    step = 12 / (0.08 * RATE)
    n = np.arange(len(cut))
    held = np.maximum.accumulate(cut + step * n) - step * n
    gain = np.convolve(10 ** (-held / 20), np.ones(look + 1) / (look + 1), mode="full")[: len(y)]
    return y * gain[:, None], gain


def master(y):
    meter = pyloudnorm.Meter(RATE)
    gain = TARGET - meter.integrated_loudness(y)
    for _ in range(4):
        z, g = limit(y * 10 ** (gain / 20), CEILING - 0.1)
        loud, peak = meter.integrated_loudness(z), true_peak(z)
        print(f"gain {gain:+.2f} dB: {loud:.2f} LUFS, {peak:.2f} dBTP, limiter over 3 dB on {np.mean(g < 10 ** (-3 / 20)) * 100:.2f}% of samples")
        if abs(loud - TARGET) < 0.1 and peak <= CEILING:
            return z
        gain += TARGET - loud
    raise SystemExit(f"master did not settle: {loud:.2f} LUFS, {peak:.2f} dBTP")


def beat_bands(y):
    mono = y.mean(axis=1)
    beat = BAR / 4
    count = int((len(mono) / RATE - T0) // beat)
    rows = []
    for k in range(count):
        a = round((T0 + k * beat) * RATE)
        seg = mono[a:a + round(beat * RATE)] * np.hanning(round(beat * RATE))
        spec = np.abs(np.fft.rfft(seg)) ** 2
        f = np.fft.rfftfreq(len(seg), 1 / RATE)
        rows.append([10 * np.log10(spec[(f >= lo) & (f < hi)].mean() + 1e-12) for lo, hi in zip(BANDS, BANDS[1:])])
    db = np.array(rows)
    lo, hi = np.percentile(db, 5, axis=0), np.percentile(db, 99, axis=0)
    return np.clip((db - lo) / (hi - lo), 0, 1), count


def attack(y, count):
    """The median time from a fitted beat to its attack, over beats whose 1 ms envelope peaks at least 4x its level 40-60 ms before."""
    mono = np.abs(y.mean(axis=1))
    env = np.convolve(mono, np.ones(RATE // 1000) / (RATE // 1000), mode="same")
    w = round(0.06 * RATE)
    shifts = []
    for k in range(count):
        g = round((T0 + k * BAR / 4) * RATE)
        a = max(0, g - w)
        seg = env[a:g + w]
        base, top = np.median(seg[:round(0.02 * RATE)]), seg.max()
        if top >= 4 * base:
            shifts.append((a + np.argmax(seg > base + 0.5 * (top - base)) - g) / RATE)
    print(f"attack: {1000 * np.median(shifts):+.1f} ms from the grid, median of {len(shifts)} beats")
    return round(float(np.median(shifts)), 4)


def envelope(y):
    mono = np.abs(y.mean(axis=1))
    hop = RATE // ENV_RATE
    env = mono[: len(mono) // hop * hop].reshape(-1, hop).max(axis=1)
    return [round(v, 2) for v in np.clip(env / np.percentile(env, 99.5), 0, 1)]


def main(update=False):
    global WAV, DATA
    if update:
        WAV, DATA = UPDATE["wav"], UPDATE["data"]
        y = master(splice(decode(), UPDATE["segments"], UPDATE["length"]))
    else:
        y = master(edit(decode()))
    WAV.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "f32le", "-ac", "2", "-ar", str(RATE), "-i", "-", "-c:a", "pcm_s24le", str(WAV)],
                   input=y.astype(np.float32).tobytes(), check=True)
    bands, count = beat_bands(y)
    data = {"bpm": 128, "t0": T0, "bar": BAR, "attack": attack(y, count), "beats": count, "bands": [[round(v, 2) for v in row] for row in bands], "envRate": ENV_RATE, "env": envelope(y)}
    DATA.write_text("// Generated by video/tools/music.py from the edited track: its beat grid, where its attacks sit against the grid (s), each beat's energy in eight bands (0-1) and its envelope at envRate per second.\n"
                    "window.MUSIC = " + json.dumps(data, separators=(",", ":")) + ";\n", encoding="utf-8")
    print(f"{WAV.relative_to(VIDEO)}; {DATA.relative_to(VIDEO)}: {count} beats")


if __name__ == "__main__":
    main(update=sys.argv[1:] == ["update"])

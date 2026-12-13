"""Measures assets/audio/score.wav (from video/: python score/measure.py): loudness, band shares per chapter, and sample steps at bar lines."""
import json
import re
import subprocess

import numpy as np

RATE, BAR, STEP = 48000, 2.0, 0.125
WAV = "assets/audio/score.wav"
CHAPTERS = [("open", 0, 8), ("list", 8, 20), ("mark", 20, 28), ("projection", 28, 48), ("instruments", 48, 68),
            ("domains", 68, 88), ("themes", 88, 108), ("budget", 108, 124), ("targets", 124, 138), ("finale", 138, 150)]
BANDS = [(0, 150), (150, 500), (500, 2000), (2000, 8000), (8000, 24000)]


def loudness():
    run = subprocess.run(["ffmpeg", "-hide_banner", "-nostats", "-i", WAV, "-af", "loudnorm=I=-14:TP=-1:print_format=json",
                          "-f", "null", "-"], capture_output=True, text=True)
    data = json.loads(re.search(r"\{[^{}]*\"input_i\"[^{}]*\}", run.stderr).group(0))
    return {"lufs": float(data["input_i"]), "true_peak_dbtp": float(data["input_tp"]), "lra": float(data["input_lra"])}


def samples():
    raw = subprocess.run(["ffmpeg", "-hide_banner", "-nostats", "-i", WAV, "-f", "f32le", "-ac", "2", "-"], capture_output=True).stdout
    return np.frombuffer(raw, dtype=np.float32).reshape(-1, 2)


def bands(mono):
    out = {}
    for name, a, b in CHAPTERS:
        seg = mono[int(a * BAR * RATE):int(b * BAR * RATE)]
        power = np.abs(np.fft.rfft(seg * np.hanning(len(seg)))) ** 2
        freq = np.fft.rfftfreq(len(seg), 1 / RATE)
        total = power.sum()
        out[name] = [round(float(100 * power[(freq >= lo) & (freq < hi)].sum() / total), 1) for lo, hi in BANDS]
    return out


def under(mono, hz):
    power = np.abs(np.fft.rfft(mono)) ** 2
    return round(float(100 * power[np.fft.rfftfreq(len(mono), 1 / RATE) < hz].sum() / power.sum()), 1)


def joins(stereo):
    """The largest sample step within 1 ms of a bar line against the film's 99.9th-percentile and largest steps; a splice would stand out."""
    d1 = np.abs(np.diff(stereo, axis=0)).max(axis=1)
    half = int(0.001 * RATE)
    at = [float(d1[int(bar * BAR * RATE) - half:int(bar * BAR * RATE) + half].max()) for bar in range(1, 150)]
    worst = int(np.argmax(at))
    return {"max_step_at_bar_lines": round(max(at), 4), "at_bar": worst + 1, "film_p999_step": round(float(np.percentile(d1, 99.9)), 4),
            "film_max_step": round(float(d1.max()), 4)}


def main():
    stereo = samples()
    mono = stereo.mean(axis=1)
    print(json.dumps({"loudness": loudness(), "sample_peak_dbfs": round(float(20 * np.log10(np.abs(stereo).max())), 2),
                      "bands_hz": [f"{a}-{b}" for a, b in BANDS], "band_share_percent": bands(mono),
                      "film_under_150hz_percent": float(under(mono, 150)),
                      "bar_joins": joins(stereo)}, indent=None))


if __name__ == "__main__":
    main()

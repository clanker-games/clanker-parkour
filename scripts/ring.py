"""The steps and landings of the island as they sound under it, where walls and a vault give
them back.

    python scripts/ring.py

Each is a sound of `scripts/foley.py` with what comes back of it laid after it: a few times,
each later, quieter and duller, and none of noise. After that one is changed, run this again.
It needs numpy.
"""

import wave
from pathlib import Path

import numpy as np

ASSETS = Path(__file__).resolve().parent.parent / "assets"
SOUNDS = {"step_soft_1": "step_deep_1", "step_soft_2": "step_deep_2", "step_soft_3": "step_deep_3", "step_soft_4": "step_deep_4", "land_1": "land_deep_1", "land_2": "land_deep_2"}
# How much later it comes back, how loud, and what is left of its pitches under so many hertz.
BACK = [(0.061, 0.36, 1300), (0.103, 0.27, 1050), (0.167, 0.2, 850), (0.241, 0.13, 700), (0.337, 0.08, 600)]


def dull(x, under, rate):
    """Without most of what is over `under`: a gentle slope of 12 decibels an octave."""
    hz = np.fft.rfftfreq(len(x), 1 / rate)
    return np.fft.irfft(np.fft.rfft(x) / (1 + (hz / under) ** 2), len(x))


for of, name in SOUNDS.items():
    with wave.open(str(ASSETS / f"{of}.wav")) as file:
        assert file.getsampwidth() == 2 and file.getnchannels() == 1
        rate = file.getframerate()
        dry = np.frombuffer(file.readframes(file.getnframes()), "<i2") / 32768
    x = np.concatenate([dry, np.zeros(int(0.5 * rate))])
    whole = x.copy()
    for late, level, under in BACK:
        at = int(late * rate)
        whole[at:] += level * dull(x, under, rate)[:-at]
    fall = int(0.12 * rate)
    whole[-fall:] *= np.cos(np.linspace(0, np.pi / 2, fall))
    with wave.open(str(ASSETS / f"{name}.wav"), "wb") as file:
        file.setnchannels(1)
        file.setsampwidth(2)
        file.setframerate(rate)
        file.writeframes((np.clip(whole, -1, 1) * 32767).round().astype("<i2").tobytes())
    print(f"{name:12} {len(whole) / rate:.2f} s  peak {np.abs(whole).max():.3f}")

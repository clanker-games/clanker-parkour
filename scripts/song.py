"""A song that is someone else's, made to go round on the radio.

    python scripts/song.py "C:/Users/me/Downloads/Pack/Track 4 (The Cafe).wav" cafe

Writes `assets/radio_NAME.wav`: one channel at 22,050 Hz, as loud as the songs of
`examples/music`, and just as many bars long as `SONGS` says, with what is left after them laid
over its start. Its credit in `CREDITS.txt` is written by hand. It needs numpy and scipy.
"""

import sys
import wave
from pathlib import Path

import numpy as np
from scipy.signal import lfilter, resample_poly

GAME = Path(__file__).resolve().parent.parent
RATE = 22050
# How loud, in decibels with less of what is under 250 Hz, as `tests/sound.rs` weighs them.
LOUD = -22.3
# Beats a minute, and how many beats it goes before it comes round.
SONGS = {"cafe": (90, 64)}


def main():
    path, name = sys.argv[1:]
    with wave.open(path) as file:
        assert file.getsampwidth() == 2, "16 bits"
        rate = file.getframerate()
        x = np.frombuffer(file.readframes(file.getnframes()), "<i2").reshape(-1, file.getnchannels()).mean(1) / 32768
    beats, count = SONGS[name]
    long = round(count * 60 / beats * rate)
    over = len(x) - long
    assert 0 < over < rate // 10, f"{len(x) / rate} s is not {count} beats"
    tail, x = x[long:], x[:long].copy()
    x[:over] = x[:over] * np.linspace(0, 1, over) + tail * np.linspace(1, 0, over)
    # Round, so that the filter hears the end before the start.
    edge = rate // 10 * 2
    x = resample_poly(np.concatenate([x[-edge:], x, x[:edge]]), RATE, rate)[edge * RATE // rate:][:long * RATE // rate]
    keep = 1 / (1 + 2 * np.pi * 250 / RATE)
    x *= 10 ** ((LOUD - 10 * np.log10((lfilter([keep, -keep], [1, -keep], x) ** 2).mean())) / 20)
    assert np.abs(x).max() < 0.9, np.abs(x).max()
    with wave.open(str(GAME / "assets" / f"radio_{name}.wav"), "wb") as file:
        file.setnchannels(1)
        file.setsampwidth(2)
        file.setframerate(RATE)
        file.writeframes((x * 32767).round().astype("<i2").tobytes())
    print(f"radio_{name}  {len(x) / RATE:.3f} s  peak {np.abs(x).max():.2f}  seam {abs(x[0] - x[-1]):.3f} of {np.abs(np.diff(x)).max():.3f}")


if __name__ == "__main__":
    main()

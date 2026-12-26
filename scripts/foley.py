"""The recorded sounds of the game, cut from other people's recordings and laid together.

    python scripts/foley.py              writes every sound of SOUNDS to assets/
    python scripts/foley.py jump kick    those alone

Each is made of pieces of recordings in FSD50K, a set of Freesound's clips, all of them given
to the public domain (CC0 1.0). A recording that is not in `out/foley` yet is fetched there from
huggingface.co. It also writes their lines in `CREDITS.txt`. It needs numpy and scipy.

After a change, read `cargo sim sound NAME`, and have the owner hear it: what is under a sound
in `docs/sound.md` is what was said of the last.
"""

import subprocess
import sys
import wave
from pathlib import Path

import numpy as np
from scipy.signal import butter, resample_poly, sosfilt, sosfiltfilt

GAME = Path(__file__).resolve().parent.parent
KEPT = GAME / "out" / "foley"
FROM = "https://huggingface.co/datasets/Fhrozen/FSD50k/resolve/main/clips"
RATE = 44100

# Each recording that is used: its part of the set, its title and who made it.
RECORDINGS = {
    170501: ("dev", "Footsteps, Tile, Male Tennis Shoes, Fast Pace.wav", "SpliceSound"),
    170505: ("dev", "Footsteps, Tile, Male Sneakers, Fast Pace.wav", "SpliceSound"),
    182899: ("dev", "kitchen window 10 - 3.2.11.wav", "toiletrolltube"),
    182905: ("dev", "kitchen window 3 - 3.2.11.wav", "toiletrolltube"),
    212143: ("dev", "SPLASH (by blaukreuz)", "qubodup"),
    330967: ("dev", "Bird Flap B 05.wav", "Adam_N"),
    346692: ("dev", "Body fall_04.wav", "Adam_N"),
    346694: ("dev", "Body fall_02.wav", "Adam_N"),
    346695: ("dev", "Body fall_01.wav", "Adam_N"),
    365620: ("dev", "Standing up from the floor.mp3", "Caitlin_100"),
    369088: ("dev", "VSH-30-hand-slap-metal pipe-short.wav", "newagesoup"),
    369089: ("dev", "VSH-45-fist-kick-short.wav", "newagesoup"),
    369117: ("dev", "VSH-15-hand-slap-concrete wall-short.wav", "newagesoup"),
    389170: ("eval", "Fabric Flap.wav", "akennedybrewer"),
    392647: ("dev", "Ambience EXT day beach medium waves splash (estoril portugal).flac", "corkob"),
    395564: ("dev", "Running in forest/grass.MP3", "SoundsForHim"),
    422854: ("dev", "Footsteps_Dirt_02.wav", "IPaddeh"),
    50623: ("dev", "water_splash_10shots.wav", "vibe_crc"),
}


def piece(of, start, long, level=1.0, at=0.0, low=80, high=5000, rise=0.004, fall=0.06, pitch=1.0):
    """A stretch of a recording: from where, how long, how loud, when it comes, what is left of
    its pitches, how it comes and goes, and how much slower or faster it is played."""
    return dict(of=of, start=start, long=long, level=level, at=at, low=low, high=high, rise=rise, fall=fall, pitch=pitch)


# Under two and a half thousand hertz is a shoe in grass, and over it a hiss.
def grass(start, long, dirt, level=1.0):
    return [piece(395564, start, long, level, 0.0, 90, 2500, 0.03, 0.12), piece(422854, dirt, 0.13, 0.5, 0.02, 90, 2500, 0.01, 0.06)]


# One splash, the one the owner called good, a little lower and higher.
def drop(pitch):
    return [piece(50623, 7.20, 0.36, high=3200, rise=0.01, fall=0.18, pitch=pitch)]


# Each sound: how loud it is heard, in the decibels of `loud` in `cargo sim sound`, and its pieces.
SOUNDS = {
    "step_soft_1": (-52, grass(1.74, 0.24, 0.53)),
    "step_soft_2": (-52, grass(2.42, 0.24, 1.13)),
    "step_soft_3": (-52, grass(3.10, 0.22, 1.71)),
    "step_soft_4": (-52, grass(8.50, 0.24, 2.36)),
    "step_water_1": (-48, drop(0.88)),
    "step_water_2": (-48, drop(1.0)),
    "step_water_3": (-48, drop(1.12)),
    "step_water_4": (-48, drop(0.94)),
    # A sole that pushes off, and the shirt that goes with it.
    "jump_1": (-42, [piece(170505, 2.49, 0.16, 1.0, 0.0, 80, 2600), piece(389170, 0.12, 0.34, 0.4, 0.04, 90, 2000, 0.03, 0.15)]),
    "jump_2": (-42, [piece(170505, 1.69, 0.16, 1.0, 0.0, 80, 2600), piece(389170, 0.12, 0.34, 0.4, 0.05, 90, 2000, 0.03, 0.15, 0.93)]),
    "jump_3": (-42, [piece(170501, 1.67, 0.16, 1.0, 0.0, 80, 2600), piece(389170, 0.12, 0.34, 0.4, 0.04, 90, 2000, 0.03, 0.15, 1.08)]),
    # Down on both feet, on anything dry: the weight of a body, low, and no slap of a sole.
    "land_1": (-42, [piece(346692, 0.46, 0.28, 1.0, 0.0, 110, 600, 0.014, 0.17)]),
    "land_2": (-42, [piece(346695, 0.60, 0.28, 1.0, 0.0, 110, 600, 0.014, 0.17)]),
    # The same from far up: two of them, one after the other, and deeper.
    "land_heavy": (-37, [piece(346692, 0.46, 0.34, 1.0, 0.0, 80, 600, 0.014, 0.2, 0.8), piece(346695, 0.60, 0.30, 0.6, 0.05, 90, 600, 0.014, 0.2, 0.9)]),
    # All of a body down hard: a hip, a shoulder, and what comes after.
    "tumble": (-37, [piece(346694, 0.46, 0.34, 1.0, 0.0, 90, 800, 0.014, 0.2, 0.85), piece(346692, 0.46, 0.30, 0.6, 0.13, 90, 700, 0.014, 0.2), piece(346695, 0.60, 0.28, 0.35, 0.3, 90, 600, 0.014, 0.18)]),
    # A sole that meets a wall.
    "on_wall": (-48, [piece(170505, 1.69, 0.16, 1.0, 0.0, 110, 700, 0.01, 0.1)]),
    # Hands take an edge: the weight that comes on them, low and with no slap in it.
    "catch": (-50, [piece(346694, 0.46, 0.26, 1.0, 0.0, 140, 500, 0.012, 0.17)]),
    # From one hold to the next: a sole pushes off the wall, with no air in it.
    "leap": (-49, [piece(170505, 2.49, 0.16, 1.0, 0.0, 110, 600, 0.008, 0.1)]),
    "splash": (-34, [piece(212143, 0.0, 1.5, 1.0, 0.0, 100, 3000, 0.004, 0.7)]),
    # A palm on the stone, the body over it, and a sole that brushes it.
    "vault": (-37, [piece(369117, 0.0, 0.26, 1.0, 0.0, 150, 3000, 0.002, 0.14), piece(330967, 0.36, 0.5, 0.45, 0.06, 90, 1600, 0.04, 0.3), piece(170501, 2.03, 0.14, 0.25, 0.24, 90, 2400)]),
    "kick": (-37, [piece(369089, 0.02, 0.26, 0.8, 0.0, 130, 2500, 0.002, 0.16), piece(170505, 2.87, 0.17, 0.8, 0.0, 90, 2600)]),
    # Down on a hip: a body, and its clothes. It is all there is of a slide.
    "slide_in": (-39, [piece(346694, 0.46, 0.30, 0.8, 0.0, 150, 1600, 0.01, 0.16), piece(330967, 0.36, 0.5, 0.5, 0.03, 110, 1500, 0.04, 0.3)]),
    # A back, a shoulder and the feet, in cloth.
    "roll": (-38, [piece(346694, 0.46, 0.36, 1.0, 0.0, 130, 1800, 0.01, 0.16), piece(330967, 0.36, 0.55, 0.5, 0.04, 90, 1500, 0.05, 0.3), piece(346692, 0.46, 0.26, 0.55, 0.24, 130, 1800, 0.01, 0.14), piece(170501, 1.67, 0.14, 0.3, 0.44, 90, 2200)]),
    "get_up": (-43, [piece(365620, 7.42, 0.32, 1.0, 0.0, 90, 2200, 0.03, 0.14), piece(365620, 1.44, 0.24, 0.5, 0.26, 90, 2200, 0.03, 0.12)]),
    "under_bar": (-38, [piece(369088, 0.02, 0.5, 0.6, 0.0, 90, 2000, 0.003, 0.36), piece(330967, 0.36, 0.55, 0.8, 0.08, 90, 1500, 0.05, 0.3)]),
}

# The sounds that go round: how loud, how long, and their pieces, each in and out slowly enough
# that one goes over into the next, the last into the first.
GUST = dict(rise=0.8, fall=0.8)
ROUND = {
    # Gusts at a window, heard in a long fall alone.
    "wind": (-38, 7.0, [
        piece(182899, 0.0, 2.6, 1.0, 0.0, 140, 600, **GUST), piece(182905, 0.4, 3.4, 1.0, 1.8, 140, 600, **GUST),
        piece(182899, 4.4, 3.4, 1.0, 4.4, 140, 600, **GUST)]),
    "sea": (-42, 24.0, [piece(392647, 0.5, 26.0, 1.0, 0.0, 80, 2600, 2.0, 2.0)]),
}


def recording(of):
    path = KEPT / f"{of}.wav"
    if not path.exists():
        KEPT.mkdir(parents=True, exist_ok=True)
        subprocess.run(["curl", "-sfL", "-m", "120", "-o", str(path), f"{FROM}/{RECORDINGS[of][0]}/{of}.wav"], check=True)
    with wave.open(str(path)) as file:
        assert file.getsampwidth() == 2 and file.getframerate() == RATE, path
        samples = np.frombuffer(file.readframes(file.getnframes()), "<i2").reshape(-1, file.getnchannels())
    return samples.mean(1) / 32768


def cut(p):
    """The samples of a piece, its highest at its level."""
    x = recording(p["of"])
    x = sosfilt(butter(4, p["low"], "high", fs=RATE, output="sos"), x)
    # Both ways, so that nothing comes later than it did.
    x = sosfiltfilt(butter(2, p["high"], "low", fs=RATE, output="sos"), x)
    from_ = int(p["start"] * RATE)
    x = x[from_:from_ + int(p["long"] * RATE)].copy()
    if p["pitch"] != 1.0:
        x = resample_poly(x, 100, round(100 * p["pitch"]))
    rise, fall = int(p["rise"] * RATE), int(p["fall"] * RATE)
    # Quarters of a sine: two that cross are as loud as one.
    x[:rise] *= np.sin(np.linspace(0, np.pi / 2, rise))
    x[-fall:] *= np.cos(np.linspace(0, np.pi / 2, fall))
    return x * p["level"] / np.abs(x).max()


def loud(x):
    """How loud it is heard: the engine's `Sound::loud_db`."""
    window = int(0.2 * RATE)
    y = np.concatenate([x, np.zeros(max(0, window - len(x)))])
    sums = np.concatenate([[0], np.cumsum(y * y)])
    at = int(np.argmax(sums[window:] - sums[:-window]))
    power = np.abs(np.fft.rfft(y[at:at + window])) ** 2
    f2 = np.fft.rfftfreq(window, 1 / RATE) ** 2
    curve = 12194.0**2 * f2**2 / ((f2 + 20.6**2) * np.sqrt((f2 + 107.7**2) * (f2 + 737.9**2)) * (f2 + 12194.0**2))
    weighed = (power * (curve * 1.2589) ** 2).sum()
    return 10 * np.log10(2 * weighed / window / RATE)


def write(name, x, want, rate):
    x = x * 10 ** ((want - loud(x)) / 20)
    peak = np.abs(x).max()
    if peak > 0.9:
        x *= 0.9 / peak
    if rate != RATE:
        # Round, so that the filter hears the end before the start.
        edge = RATE // 10 * 2
        long = len(x) * rate // RATE
        x = resample_poly(np.concatenate([x[-edge:], x, x[:edge]]), rate, RATE)[edge * rate // RATE:][:long]
    with wave.open(str(GAME / "assets" / f"{name}.wav"), "wb") as file:
        file.setnchannels(1)
        file.setsampwidth(2)
        file.setframerate(rate)
        file.writeframes((np.clip(x, -1, 1) * 32767).round().astype("<i2").tobytes())
    print(f"{name:13} {len(x) / rate:5.2f} s  peak {np.abs(x).max():.2f}")


def credits():
    path = GAME / "CREDITS.txt"
    made = {**{name: pieces for name, (_, pieces) in SOUNDS.items()}, **{name: pieces for name, (_, _, pieces) in ROUND.items()}}
    lines = [line for line in path.read_text(encoding="utf-8").splitlines() if not any(line.startswith(f"assets/{name}.wav:") for name in made)]
    for name, pieces in made.items():
        of = dict.fromkeys(p["of"] for p in pieces)
        whose = "; ".join(f'"{RECORDINGS[one][1]}" by {RECORDINGS[one][2]}, https://freesound.org/s/{one}/' for one in of)
        lines.append(f"assets/{name}.wav: {whose} (Freesound, by way of FSD50K), CC0 1.0, https://creativecommons.org/publicdomain/zero/1.0/")
    path.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")


def main():
    wanted = sys.argv[1:] or [*SOUNDS, *ROUND]
    for name in wanted:
        if name in SOUNDS:
            want, pieces = SOUNDS[name]
            cuts = [(int(p["at"] * RATE), cut(p)) for p in pieces]
            x = np.zeros(max(at + len(c) for at, c in cuts))
            for at, c in cuts:
                x[at:at + len(c)] += c
            write(name, x, want, RATE)
        else:
            want, long, pieces = ROUND[name]
            # Even, since it is written at half the rate and its end is to meet its start.
            x = np.zeros(int(long * RATE) // 2 * 2)
            for p in pieces:
                c = cut(p)
                np.add.at(x, (int(p["at"] * RATE) + np.arange(len(c))) % len(x), c)
            write(name, x, want, RATE // 2)
    credits()


if __name__ == "__main__":
    main()

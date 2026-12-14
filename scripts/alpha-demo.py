"""Génère une carte et un son originaux pour la recette alpha, sans dépendance."""
import argparse
import math
import struct
import wave
import zlib
from pathlib import Path


def png_chunk(kind, contents):
    crc = zlib.crc32(kind + contents) & 0xFFFFFFFF
    return struct.pack(">I", len(contents)) + kind + contents + struct.pack(">I", crc)


def write_map(path):
    width, height = 960, 640
    colors = [(48, 65, 72), (45, 59, 67), (88, 98, 79), (52, 86, 102)]
    rows = bytearray()
    for y in range(height):
        rows.append(0)
        for x in range(width):
            bridge = abs(y - 320) < 38 and 380 < x < 610
            river = abs(x - 480 - 80 * math.sin(y / 120)) < 45
            index = 2 if bridge else 3 if river else (x // 48 + y // 48) % 2
            rows.extend(colors[index])
    with path.open("xb") as file:
        file.write(b"\x89PNG\r\n\x1a\n")
        file.write(png_chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)))
        file.write(png_chunk(b"IDAT", zlib.compress(rows)))
        file.write(png_chunk(b"IEND", b""))


def write_audio(path):
    sample_rate = 22050
    with path.open("xb") as file, wave.open(file, "wb") as track:
        track.setparams((1, 2, sample_rate, 0, "NONE", "not compressed"))
        frames = bytearray()
        for i in range(sample_rate * 3):
            time = i / sample_rate
            envelope = min(1.0, time * 10, (3 - time) * 10)
            signal = math.sin(2 * math.pi * 220 * time) + math.sin(2 * math.pi * 330 * time) / 2
            frames.extend(struct.pack("<h", round(signal * envelope * 2300)))
        track.writeframes(frames)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("destination", type=Path)
    folder = parser.parse_args().destination
    folder.mkdir(parents=True, exist_ok=True)
    write_map(folder / "Carte-du-Gue.png")
    write_audio(folder / "Ambiance-du-Gue.wav")
    print(folder.resolve())


if __name__ == "__main__":
    main()

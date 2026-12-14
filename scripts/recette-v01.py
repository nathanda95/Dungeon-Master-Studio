"""Crée des médias originaux pour la recette de projection, sans dépendance."""
import argparse
import runpy
import struct
import zlib
from pathlib import Path

alpha = runpy.run_path(str(Path(__file__).with_name("alpha-demo.py")))


def make_png(path, width, height, rows, rgba=False):
    encoder = zlib.compressobj(5)
    with path.open("xb") as output:
        output.write(b"\x89PNG\r\n\x1a\n")
        output.write(alpha["png_chunk"](b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 6 if rgba else 2, 0, 0, 0)))
        for row in rows:
            block = encoder.compress(b"\x00" + row)
            if block:
                output.write(alpha["png_chunk"](b"IDAT", block))
        output.write(alpha["png_chunk"](b"IDAT", encoder.flush()))
        output.write(alpha["png_chunk"](b"IEND", b""))


def large_map():
    dark = bytes([43, 61, 69]) * 128
    light = bytes([65, 81, 87]) * 128
    band = (dark + light) * 32
    alternate = (light + dark) * 32
    for y in range(8192):
        yield band if (y // 128) % 2 else alternate


def glyph(index):
    side = 160
    rgb = [(209, 157, 69), (108, 166, 216), (168, 112, 200), (114, 198, 164), (226, 141, 146)][index % 5]
    for y in range(side):
        row = bytearray()
        for x in range(side):
            dx, dy = abs(x - 80), abs(y - 80)
            edge = 50 < dx + dy < 63 + (index % 3) * 3
            squares = all((dx < 30, dy < 32, (x // (index + 7) + y // 11) % 3 == 0))
            row.extend((*rgb, 255 if edge or squares else 0))
        yield bytes(row)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("destination", type=Path)
    folder = parser.parse_args().destination
    folder.mkdir(parents=True, exist_ok=True)
    make_png(folder / "Carte-8192.png", 8192, 8192, large_map())
    for index in range(10):
        make_png(folder / f"Glyphe-{index + 1:02}.png", 160, 160, glyph(index), rgba=True)
    alpha["write_audio"](folder / "Signal-de-recette.wav")
    print(folder.resolve())


if __name__ == "__main__":
    main()

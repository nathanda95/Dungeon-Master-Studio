"""Generate original tones with FFmpeg (WAV PCM, MP3 and Ogg Vorbis)."""
import argparse
from pathlib import Path
import subprocess


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    args = parser.parse_args()
    args.folder.mkdir(parents=True, exist_ok=True)
    tracks = [
        ("musique.mp3", 220, 180, "libmp3lame"),
        ("ambiance-1.wav", 277, 30, "pcm_s16le"),
        ("ambiance-2.ogg", 330, 30, "libvorbis"),
        ("effet.wav", 440, 2, "pcm_s16le"),
    ]
    for name, frequency, duration, codec in tracks:
        subprocess.run(
            [
                "ffmpeg", "-hide_banner", "-loglevel", "error", "-n",
                "-f", "lavfi", "-i", f"sine=frequency={frequency}:sample_rate=44100:duration={duration}",
                "-c:a", codec, str(args.folder / name),
            ],
            check=True,
        )


if __name__ == "__main__":
    main()

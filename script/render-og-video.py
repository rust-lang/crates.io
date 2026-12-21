#!/usr/bin/env python3
"""Render the looping `og-video.mp4` from `og-image.svg`.

The SVG marks its moving parts with `class="conveyor"` and stores the
distance of one seamless loop in its `data-loop-offset` attribute. Each frame
moves the conveyor groups along that distance. Requires `rsvg-convert` and
`ffmpeg`.
"""

import re
import subprocess
from pathlib import Path

ASSETS = Path(__file__).resolve().parent.parent / "svelte" / "static" / "assets"
SVG_PATH = ASSETS / "og-image.svg"
MP4_PATH = ASSETS / "og-video.mp4"
FPS = 60
SECONDS = 6
CONVEYOR = 'class="conveyor" transform="translate(0 0)"'

FFMPEG = [
    "ffmpeg",
    # Print only errors.
    "-loglevel", "error",
    # Overwrite an existing output file without asking.
    "-y",
    # Read the frames as a stream of PNG images from stdin.
    "-f", "image2pipe",
    "-framerate", str(FPS),
    "-i", "-",
    "-codec:v", "libx264",
    # Spend more encoding time for a smaller file at the same quality.
    "-preset", "veryslow",
    # Constant quality mode. Lower values give higher quality and larger files.
    "-crf", "20",
    # Optimize for flat colors and sharp edges.
    "-tune", "animation",
    # Most players, including the ones in browsers, only decode 4:2:0 chroma.
    "-pix_fmt", "yuv420p",
    # Put the index at the start, so that playback can begin during the download.
    "-movflags", "+faststart",
    # Write no audio track.
    "-an",
    str(MP4_PATH),
]

# Reads SVG from stdin and writes PNG to stdout.
RSVG_CONVERT = ["rsvg-convert"]

svg = SVG_PATH.read_text()
dx, dy = map(float, re.search(r'data-loop-offset="([^"]+)"', svg)[1].split())

ffmpeg = subprocess.Popen(FFMPEG, stdin=subprocess.PIPE)

frames = FPS * SECONDS
for i in range(frames):
    # The last frame stops one step before the full offset, which would
    # repeat the first frame.
    progress = i / frames
    x, y = progress * dx, progress * dy
    moved = f'class="conveyor" transform="translate({x:.3f} {y:.3f})"'
    frame = svg.replace(CONVEYOR, moved).encode()
    png = subprocess.run(RSVG_CONVERT, input=frame, stdout=subprocess.PIPE, check=True)
    ffmpeg.stdin.write(png.stdout)

ffmpeg.stdin.close()
if ffmpeg.wait() != 0:
    raise SystemExit("ffmpeg failed")

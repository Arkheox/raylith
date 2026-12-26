"""Films the terminal during a command, for the README. Linux or macOS: pip install pyte, then
python examples/terminal.py docs/images/terminal.webp raylith render granite --out granite

Nothing is staged: the command runs in a terminal of its own, and each picture is shown as long as it was there."""
import fcntl
import os
import pty
import select
import struct
import sys
import tempfile
import termios
import time

import pyte
from PIL import Image, ImageDraw, ImageFont

COLUMNS, ROWS, SIZE = 86, 16, 22
FONT = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono{}.ttf"
COLORS = {"default": "#d7dbe0", "red": "#ff7b72", "green": "#56d364", "brown": "#e3b341", "cyan": "#56d4dd", "dim": "#8b949e"}


class Screen(pyte.Screen):
    """pyte does not know faint letters: they take a colour of their own."""

    def select_graphic_rendition(self, *codes, **more):
        super().select_graphic_rendition(*(c for c in codes if c != 2), **more)
        if 2 in codes:
            self.cursor.attrs = self.cursor.attrs._replace(fg="dim")


def picture(screen):
    plain, bold = (ImageFont.truetype(FONT.format(v), SIZE) for v in ("", "-Bold"))
    turning = ImageFont.truetype(FONT.format("").replace("Mono", ""), SIZE)
    wide, high = plain.getlength("m"), round(SIZE * 1.42)
    image = Image.new("RGB", (round(COLUMNS * wide) + 48, ROWS * high + 40), "#0d1117")
    draw = ImageDraw.Draw(image)
    for y, line in screen.buffer.items():
        for x, c in line.items():
            if c.data.strip():
                font = turning if "\u2800" <= c.data <= "\u28ff" else bold if c.bold else plain
                draw.text((24 + x * wide, 20 + y * high), c.data, COLORS.get(c.fg, COLORS["default"]), font)
    return image


def main(path, *command):
    screen = Screen(COLUMNS, ROWS)
    stream = pyte.ByteStream(screen)
    stream.feed(f"\x1b[32m$\x1b[0m {' '.join(command)}\r\n".encode())
    frames, times = [picture(screen)], [time.monotonic()]
    with tempfile.TemporaryDirectory(prefix="rocks_") as folder:
        child, terminal = pty.fork()
        if child == 0:
            os.chdir(folder)
            os.environ.update(TERM="xterm-256color", COLUMNS=str(COLUMNS))
            os.environ.pop("NO_COLOR", None)
            os.execvp(command[0], command)
        fcntl.ioctl(terminal, termios.TIOCSWINSZ, struct.pack("HHHH", ROWS, COLUMNS, 0, 0))
        while True:
            try:
                if select.select([terminal], [], [], 0.05)[0]:
                    text = os.read(terminal, 65536)
                    if not text:
                        break
                    stream.feed(text)
                    continue
            except OSError:  # how Linux says that the command is over
                break
            if time.monotonic() - times[-1] > 0.15:
                frames.append(picture(screen))
                times.append(time.monotonic())
        os.waitpid(child, 0)
    frames.append(picture(screen))
    times.append(time.monotonic())
    shown = [round(1000 * (b - a)) for a, b in zip(times, times[1:])] + [5000]
    frames[0].save(path, save_all=True, append_images=frames[1:], duration=shown, loop=0, lossless=True, method=4)
    print(path, len(frames), "pictures,", os.path.getsize(path) // 1024, "KB")


if __name__ == "__main__":
    main(*sys.argv[1:])

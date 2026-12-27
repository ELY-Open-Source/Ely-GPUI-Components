#!/usr/bin/env python3
"""Tests of what `scripts/pixels.py` refuses: a shot of one colour, on either side or both, and no `--accept` lets it through."""
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

from PIL import Image

SCRIPT = Path(__file__).with_name("pixels.py")
SIZE = (40, 30)
# The made-up failures stay out of the real job's summary.
ENV = {name: value for name, value in os.environ.items() if name != "GITHUB_STEP_SUMMARY"}


def drawn(mark=(0, 0, 0)):
    shot = Image.new("RGB", SIZE, (250, 250, 250))
    shot.paste(mark, (5, 5, 20, 20))
    return shot


def compare(base, head, *flags):
    with tempfile.TemporaryDirectory() as folder:
        for side, shot in (("base", base), ("head", head)):
            (Path(folder) / side).mkdir()
            shot.save(Path(folder) / side / "page-light.png")
        sides = [str(Path(folder) / name) for name in ("base", "head", "report")]
        run = subprocess.run([sys.executable, str(SCRIPT), *sides, *flags], capture_output=True, text=True, encoding="utf-8", env=ENV)
        kept = sorted(path.name for path in (Path(folder) / "report").glob("*.png"))
        return run.returncode, run.stdout + run.stderr, kept


class Blank(unittest.TestCase):
    def test_a_shot_of_one_colour_fails_whichever_side_it_is_on(self):
        for colour in ((0, 0, 0), (250, 250, 250)):
            blank = Image.new("RGB", SIZE, colour)
            for base, head in ((blank, blank), (blank, drawn()), (drawn(), blank)):
                for flags in ((), ("--accept",)):
                    code, said, kept = compare(base, head, *flags)
                    self.assertEqual(code, 1, said)
                    self.assertIn("one colour", said)
                    self.assertEqual(kept, ["page-light.base.png", "page-light.png"])

    def test_drawn_shots_compare_as_before(self):
        self.assertEqual(compare(drawn(), drawn())[0], 0)
        self.assertEqual(compare(drawn(), drawn((200, 0, 0)))[0], 1)
        self.assertEqual(compare(drawn(), drawn((200, 0, 0)), "--accept")[0], 0)


if __name__ == "__main__":
    unittest.main()

"""Tests that cpp/Makefile takes the libraries from where cargo builds them.

cpp/Makefile builds libtcsxtce and libtcsxtce-parse with cargo and copies
them into cpp/build. It once copied them from ../rust/target/c whatever
CARGO_TARGET_DIR said, so in a worktree built with a target directory of
its own, make test-cpp copied libraries that weren't there, or old ones
another build had left, and failed, or tested the wrong code. These tests
ask make what it would run (``make -n``), without building anything, and
check that every library is copied from the c directory, or for
link-time optimization the lto/c directory, of the target directory cargo
uses: rust/target by default, CARGO_TARGET_DIR where it is set, and a
relative CARGO_TARGET_DIR taken from rust/, where cargo runs.
"""

import os
import re
import subprocess
import unittest
from pathlib import Path

TOP = Path(__file__).resolve().parent.parent
CPP = TOP / "cpp"

# The targets that build and copy the libraries.
TARGETS = ("tcsxtce-lib", "parse-lib", "lto-libs")

# A copy of a library cargo built: cp, or copy_changed's cp to a .tmp file,
# from a path ending in /c/<library>.a or .so.
COPY = re.compile(r"\bcp (\S+/c/libtcsxtce\w*\.(?:a|so))\b")

# The target directory a link-time optimization build is given.
LTO_DIR = re.compile(r"CARGO_TARGET_DIR=(\S+)")


def commands(target_dir):
    """Gives the commands make would run to build the libraries.

    Args:
        target_dir: The CARGO_TARGET_DIR to give make, or None for none.

    Returns:
        make's output: the commands, one per line.
    """
    env = dict(os.environ)
    env.pop("CARGO_TARGET_DIR", None)
    if target_dir is not None:
        env["CARGO_TARGET_DIR"] = target_dir
    p = subprocess.run(["make", "-n", "-C", str(CPP), *TARGETS], env=env,
                       capture_output=True, text=True, check=False)
    if p.returncode != 0:
        raise AssertionError(f"make -n failed: {p.stderr}")
    return p.stdout


class CppTargetDirTest(unittest.TestCase):
    """cpp/Makefile copies the libraries cargo built, wherever cargo puts
    them."""

    def check(self, target_dir, want):
        """Checks where the libraries are copied from.

        Args:
            target_dir: The CARGO_TARGET_DIR to give make, or None.
            want:       The target directory they must come from.
        """
        out = commands(target_dir)
        # make runs the copies in cpp/, so a relative path is from there.
        copied = [os.path.normpath(CPP / p) for p in COPY.findall(out)]
        # Each library, .a and .so, and the two LTO archives.
        self.assertEqual(len(copied), 6, out)
        for path in copied:
            self.assertTrue(path in (f"{want}/c/{Path(path).name}",
                                     f"{want}/lto/c/{Path(path).name}"),
                            f"CARGO_TARGET_DIR={target_dir}: copies {path}, "
                            f"not from {want}")
        # cargo runs in rust/, so a relative path is from there.
        lto = [os.path.normpath(TOP / "rust" / p) for p in LTO_DIR.findall(out)]
        self.assertEqual(lto, [f"{want}/lto"] * 2, out)

    def test_default(self) -> None:
        """Without CARGO_TARGET_DIR, the libraries come from rust/target."""
        self.check(None, str(TOP / "rust" / "target"))

    def test_absolute(self) -> None:
        """An absolute CARGO_TARGET_DIR is where they come from."""
        self.check("/nonexistent/tcs-target", "/nonexistent/tcs-target")

    def test_relative(self) -> None:
        """A relative CARGO_TARGET_DIR is taken from rust/, where cargo
        runs."""
        self.check("other-target", str(TOP / "rust" / "other-target"))


if __name__ == "__main__":
    unittest.main()

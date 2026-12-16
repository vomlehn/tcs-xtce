"""Tests of python/pydoc-pages.py, for issues it once let pass.

pydoc-pages.py once wrote pages with pydoc.writedoc, which prints a
module's failure to import and goes on, so make embedded-docs succeeded
with the module's page left out; and it let Python's warnings pass.
"""

import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parent.parent / "python" / "pydoc-pages.py"


def run(files):
    """Runs pydoc-pages.py on a package made of some files.

    Args:
        files: Each file's path under the package directory, badpkg,
               mapped to its text.

    Returns:
        The finished process, its output captured as text.
    """
    with tempfile.TemporaryDirectory() as tmp:
        pkg = Path(tmp, "src", "badpkg")
        pkg.mkdir(parents=True)
        for name, text in files.items():
            (pkg / name).write_text(text, encoding="utf-8")
        env = dict(os.environ, PYTHONPATH=str(Path(tmp, "src")))
        return subprocess.run(
            [sys.executable, str(SCRIPT), str(Path(tmp, "out")), "badpkg"],
            env=env, capture_output=True, text=True, check=False)


class PydocPagesTest(unittest.TestCase):
    """pydoc-pages.py fails, naming the module, where a page can't be
    made cleanly."""

    def test_clean_package_succeeds(self) -> None:
        """A package that imports cleanly gets its pages."""
        p = run({"__init__.py": '"""A package."""\n'})
        self.assertEqual(p.returncode, 0, p.stderr)

    def test_module_failing_to_import_fails(self) -> None:
        """A module that can't be imported fails the run."""
        p = run({"__init__.py": '"""A package."""\n',
                 "sub.py": "import no_such_module_anywhere\n"})
        self.assertEqual(p.returncode, 1)
        self.assertIn("module badpkg.sub", p.stderr)

    def test_warning_fails(self) -> None:
        """A Python warning given while importing fails the run."""
        p = run({"__init__.py": "import warnings\n"
                                "warnings.warn('old', DeprecationWarning)\n"})
        self.assertEqual(p.returncode, 1)
        self.assertIn("module badpkg: warning: old", p.stderr)


if __name__ == "__main__":
    unittest.main()

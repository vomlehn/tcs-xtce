"""Checks that the directories of generated mission code stay ignored.

tcs-xtce writes the code it generates for the test missions into
rust/tests/mission, cpp/tests/mission and python/tests/mission. Nothing
there is hand-written, so git must track nothing in them and ignore
every file in them. When .gitignore named each generated file instead,
a file left behind by a mission since removed was no longer ignored: a
later `git add` took it into a commit, and the merge queue's checks
then read the stale file and failed on options it named that no longer
exist. This check fails if any file there is tracked, or would not be
ignored.

Run as ``python3 -I tests/generated_dirs_check.py`` from the top of a
checkout (``make xref-check`` runs it).
"""

import subprocess
import sys
from pathlib import Path

# The directories of generated mission code, relative to the checkout's
# top, in the order the languages are built.
GENERATED = ["rust/tests/mission", "cpp/tests/mission", "python/tests/mission"]


def git(root, *args):
    """Runs a git command in the checkout and gives its output.

    Args:
        root: The top of the checkout.
        *args: The git command's arguments.

    Returns:
        What the command wrote to standard output, as text.
    """
    return subprocess.run(["git", "-C", str(root), *args], check=False,
                          capture_output=True, text=True).stdout


def problems(root):
    """Lists what is wrong with the generated directories.

    Args:
        root: The top of the checkout.

    Returns:
        One message for each tracked file, and for each directory whose
        files git would not ignore.
    """
    found = []
    for d in GENERATED:
        for name in git(root, "ls-files", d).split("\n"):
            if name:
                found.append(f"{name} is tracked, but {d} holds only generated "
                             f"code: remove it with 'git rm --cached {name}'")
        probe = f"{d}/any_generated_file.rs"
        if not git(root, "check-ignore", "--no-index", probe).strip():
            found.append(f"{d} is not ignored as a whole: .gitignore should "
                         f"have the line '/{d}/', so that a file a removed "
                         "mission left behind stays ignored")
    return found


def main():
    """Runs the check on the checkout holding this file.

    Returns:
        0 if the generated directories are as they should be, 1 if not.
    """
    root = Path(__file__).resolve().parent.parent
    found = problems(root)
    for p in found:
        print(f"generated-dirs: {p}", file=sys.stderr)
    if found:
        return 1
    print(f"generated-dirs: {len(GENERATED)} directories of generated mission "
          "code, none tracked, all ignored")
    return 0


if __name__ == "__main__":
    sys.exit(main())

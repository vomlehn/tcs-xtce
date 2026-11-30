"""The resolutions of what XTCE leaves open, which ``--resolve-open``
chooses: for each issue, a tag, and the ways tcs-xtce can take it, the
first the default.  See "Where XTCE is undefined, ambiguous or
contradictory" in docs/tcs-xtce.rst.
"""

from typing import Iterable, Optional

from .model import Unsupported

# Each issue: its tag, then its resolutions, the default first.
ISSUES = {
    "bit-order": ("xtce", "ignore"), "little-endian": ("xtce", "yamcs", "spp"),
    "byte-order-mark": ("xtce", "yamcs", "none"),
    "charset-byte-order": ("charset", "byte-order", "refuse"),
    "fixed-value-short": ("pad", "refuse"), "container-size": ("pad", "none"),
    "unused-bits": ("ignore", "check"), "overlap": ("overwrite", "refuse"),
    "fixed-string": ("field", "zero"), "base-type": ("green-book", "yamcs"),
    "alarm-bounds": ("green-book", "yamcs"), "command-base": ("xtce", "yamcs"),
    "name-path": ("xtce", "yamcs"), "name-scope": ("upward", "local"),
    "repeat-count": ("xtce", "green-book"), "range-form": ("outside", "inside"),
    "instance-zero": ("last", "first"), "rounding": ("yamcs", "half-away")}


class Resolutions:
    """How each issue XTCE leaves open is resolved.

    Attributes:
        chosen: Each issue's resolution, by its tag: the default unless
                another was chosen.
    """

    def __init__(self, chosen: Optional[dict] = None):
        """Makes the resolutions.

        Args:
            chosen: Resolutions other than the defaults, by issue tag.

        Raises:
            Unsupported: An issue or resolution is unknown.
        """
        self.chosen = {k: v[0] for k, v in ISSUES.items()}
        for k, v in (chosen or {}).items():
            check(k, v)
            self.chosen[k] = v

    def __getitem__(self, issue: str) -> str:
        """Gives an issue's resolution.

        Args:
            issue: The issue's tag.

        Returns:
            Its resolution.
        """
        return self.chosen[issue]

    def changed(self) -> list:
        """Lists the resolutions that aren't the defaults.

        Returns:
            ``issue:resolution`` for each, in the order of ``ISSUES``.
        """
        return [f"{k}:{v}" for k, v in self.chosen.items() if v != ISSUES[k][0]]

    def __eq__(self, other) -> bool:
        """Compares with other resolutions.

        Args:
            other: The others.

        Returns:
            Whether every issue is resolved the same way.
        """
        return (isinstance(other, Resolutions) and self.chosen == other.chosen)


def check(issue: str, resolution: str) -> None:
    """Checks an issue and its resolution are known.

    Args:
        issue:      The issue's tag.
        resolution: The resolution.

    Raises:
        Unsupported: Either is unknown, naming the ones that are.
    """
    if issue not in ISSUES:
        raise Unsupported(f"--resolve-open: no issue {issue!r}; the issues are "
                          f"{', '.join(ISSUES)}")
    if resolution not in ISSUES[issue]:
        raise Unsupported(f"--resolve-open: {issue} has no resolution "
                          f"{resolution!r}; its resolutions are "
                          f"{', '.join(ISSUES[issue])}")


def parse(texts: Iterable[str]) -> Resolutions:
    """Parses ``--resolve-open`` values: each a comma-separated list of
    ``issue:resolution``; a later one for the same issue wins.

    Args:
        texts: The values, in the order given.

    Returns:
        The resolutions.

    Raises:
        Unsupported: An item isn't ``issue:resolution``, or names an
                     unknown issue or resolution.
    """
    chosen = {}
    for text in texts:
        for item in text.split(","):
            item = item.strip()
            if not item:
                continue
            issue, colon, resolution = item.partition(":")
            if not colon:
                raise Unsupported(f"--resolve-open: {item!r} is not "
                                  "issue:resolution")
            check(issue.strip(), resolution.strip())
            chosen[issue.strip()] = resolution.strip()
    return Resolutions(chosen)

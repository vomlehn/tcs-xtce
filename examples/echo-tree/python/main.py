"""echo-tree: reads a whole XTCE document into the tree of the library's
objects, then echoes it by walking the tree, and checks that the echo
matches the document.

``Document.from_bytes`` reads the document and gives its root, a
``SpaceSystemType`` holding every other element.  Nothing is echoed while
it reads; the walk afterwards echoes each element from its object, walking
each child in turn, from the top of the tree down.  ../../echo-common/
python/echo.py, which echo-callbacks shares, says what each element
type's echo holds.  The Rust, C, C++ and Python versions write the same
echo.

usage: main.py FILE.xtce
"""

import sys
from typing import Any, Callable

from tcsxtce_parse import Document

import echo


class Walk:
    """The walk over the tree: each child's echo is made by walking the
    child."""

    def child(self, v: Any, walk: Callable[..., echo.Piece]) -> echo.Piece:
        """Gives the echo of a child element by walking it.

        Args:
            v:    The child.
            walk: The walk for the child's type.

        Returns:
            The child's piece.
        """
        return walk(v, self)


def echo_document(data: bytes) -> str:
    """Reads a document into a tree, then echoes it by walking the tree.

    Args:
        data: The document's text.

    Returns:
        The echo.
    """
    root = Document.from_bytes(data).root
    return echo.document(echo.space_system(root, Walk()))


if __name__ == "__main__":
    sys.exit(echo.main("echo-tree", echo_document))

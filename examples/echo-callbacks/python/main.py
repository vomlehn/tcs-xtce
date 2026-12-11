"""echo-callbacks: echoes an XTCE document from the callbacks the reader
calls for each element, then checks that the echo matches the document.

``tcsxtce_parse.handler.parse`` reads the document bottom-up, calling the
handler's method for each element once it has called those of the
element's children.  Each method here echoes its element.  Its
children's echoes, made by their methods before it, are the last ones
made and not yet taken, so the method first walks the element once only
to count its children, then takes that many echoes, in order, for the
walk that echoes it.  When the root's method has run, its echo is the
whole document's.  ../../echo-common/python/echo.py, which echo-tree
shares, says what each element type's echo holds.  The Rust, C, C++ and
Python versions write the same echo.

usage: main.py FILE.xtce
"""

import sys
from typing import Any, Callable

from tcsxtce_parse.handler import parse

import echo

# The walk for each element type the sample holds, by the name of the
# handler's method for that type; the reader calls nothing for the
# others, whose elements the echo would then lack, and the comparison
# would find.
WALKS: dict[
    str, Callable[..., echo.Piece]] = {
    "space_system_type": echo.space_system, "header_type": echo.header,
    "telemetry_meta_data_type": echo.telemetry,
    "parameter_type_set_type": echo.parameter_types,
    "integer_parameter_type": echo.integer_type,
    "float_parameter_type": echo.float_type,
    "enumerated_parameter_type": echo.enumerated_type,
    "unit_set_type": echo.units, "unit_type": echo.unit,
    "integer_data_encoding_type": echo.integer_encoding,
    "float_data_encoding_type": echo.float_encoding,
    "enumeration_list_type": echo.enumerations,
    "value_enumeration_type": echo.enumeration,
    "parameter_set_type": echo.parameters, "parameter_type": echo.parameter,
    "parameter_properties_type": echo.properties,
    "container_set_type": echo.containers,
    "sequence_container_type": echo.container, "entry_list_type": echo.entries,
    "parameter_ref_entry_type": echo.entry}


class Count:
    """Children that only count the children a walk asks for."""

    def __init__(self) -> None:
        # How many children the walk has asked for.
        self.n = 0

    def child(self, v: Any, walk: Callable[..., echo.Piece]) -> echo.Piece:
        """Counts a child, giving an empty piece for it.

        Args:
            v:    The child.
            walk: The walk for the child's type.

        Returns:
            An empty piece.
        """
        self.n += 1
        return echo.Piece()


class Take:
    """Children whose echoes their callbacks made: taken in order."""

    def __init__(self, made: list[echo.Piece]) -> None:
        # The echoes of the element's children, in document order.
        self.made = iter(made)

    def child(self, v: Any, walk: Callable[..., echo.Piece]) -> echo.Piece:
        """Takes the next child's echo, checking that it is of the type
        the walk expects.

        Args:
            v:    The child.
            walk: The walk for the child's type.

        Returns:
            The child's piece.

        Raises:
            echo.EchoError: The echo is of another type.
        """
        p = next(self.made)
        if p.walk is not walk:
            raise echo.EchoError(f"a {walk.__name__} echo was wanted, and the "
                                 f"callbacks made a {p.walk.__name__}")
        return p


class Echo:
    """The handler that echoes: the echoes its methods have made and their
    parents' methods have not yet taken, in the order they were made."""

    def __init__(self) -> None:
        # The echoes not yet taken.
        self.made: list[echo.Piece] = []

    def seen(self, v: Any, walk: Callable[..., echo.Piece]) -> None:
        """Echoes an element in its callback, taking its children's echoes
        and keeping its own for its parent's callback.

        Args:
            v:    The element.
            walk: The echo of the element's type.

        Raises:
            echo.EchoError: The element can't be echoed.
        """
        count = Count()
        walk(v, count)
        if count.n > len(self.made):
            raise echo.EchoError(f"a {walk.__name__} has more children than "
                                 "the callbacks echoed")
        first = len(self.made) - count.n
        p = walk(v, Take(self.made[first:]))
        del self.made[first:]
        self.made.append(p)

    def __getattr__(self, name: str) -> Callable[[Any], None]:
        """Gives the method for an element type the sample holds.

        Args:
            name: The method's name.

        Returns:
            The method, which echoes the element it is called with.

        Raises:
            AttributeError: The type isn't one the sample holds.
        """
        if name not in WALKS:
            raise AttributeError(name)
        walk = WALKS[name]
        return lambda v: self.seen(v, walk)


def echo_document(data: bytes) -> str:
    """Echoes a document from the reader's callbacks.

    Args:
        data: The document's text.

    Returns:
        The echo.

    Raises:
        echo.EchoError: Not every echo was taken by its parent's.
    """
    h = Echo()
    # parse makes the tree too, as it calls the methods; the echo doesn't
    # use it.
    parse(data, h)
    if len(h.made) != 1 or h.made[0].walk is not echo.space_system:
        raise echo.EchoError("the callbacks' echoes don't make one document")
    return echo.document(h.made[0])


if __name__ == "__main__":
    sys.exit(echo.main("echo-callbacks", echo_document))

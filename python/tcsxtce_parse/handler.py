"""Reading XTCE with typed callbacks, one for each element type.

This is the Rust binding's ``tcsxtce_parse::handler::Observer``, through
the extension module ``tcsxtce_parse._native``; it does nothing the Rust
doesn't.  A handler is any object.  For each element type of the XTCE
schema it may have a method named as ``Observer`` names that type's
callback, the type's name in snake case (``parameter_type`` for
``ParameterType``, ``space_system_type`` for ``SpaceSystemType``;
``METHODS`` lists them all).  :func:`parse` calls it with each element of
that type as the element is made, children before their parents, as an
object of the class of :mod:`tcsxtce_parse.generated` that the tree uses.
A method the handler lacks is a type it ignores.  An exception a method
raises stops the read and is raised from :func:`parse`.  What a method
returns is ignored.

    >>> from tcsxtce_parse.handler import parse
    >>> class Names:
    ...     def __init__(self):
    ...         self.seen = []
    ...     def space_system_type(self, s):
    ...         self.seen.append(s.name)
    >>> ns = "http://www.omg.org/spec/XTCE/20250214"
    >>> names = Names()
    >>> root = parse(f'<SpaceSystem xmlns="{ns}" name="Demo"/>', names)
    >>> names.seen, root.name
    (['Demo'], 'Demo')
"""

from __future__ import annotations

import os
from typing import Any, Union

try:
    from ._native import handler as _handler
except ImportError as e:
    raise ImportError("tcsxtce_parse reads XTCE with its extension module, "
                      "tcsxtce_parse._native, which is not built: in a "
                      "tcs-xtce checkout, run make python; a wheel always has "
                      "it", name=__name__) from e

# The names of the methods a handler may have, one for each element type
# that can occur in a document.
METHODS: tuple[str, ...] = _handler.METHODS


def parse(data: Union[str, bytes], handler: Any) -> Any:
    """Reads an XTCE document, calling a handler for each element.

    Args:
        data:    The XML of the whole document, as ``str`` or bytes-like
                 UTF-8.
        handler: The handler, whose methods for the element types it
                 observes are named as ``METHODS`` names them.

    Returns:
        The root ``SpaceSystem``, a
        :class:`tcsxtce_parse.generated.SpaceSystemType`: the tree, as
        :class:`tcsxtce_parse.Document` reads it.

    Raises:
        XtceError: The XML is malformed or isn't valid XTCE.
        Exception: Whatever a method of the handler raised.
    """
    return _handler.parse(data, handler)


def parse_file(path: Union[str, os.PathLike], handler: Any) -> Any:
    """Reads a file's XTCE document, calling a handler for each element.

    Args:
        path:    The file.
        handler: The handler, as :func:`parse` takes it.

    Returns:
        The root ``SpaceSystem``, as :func:`parse` gives it.

    Raises:
        OSError:   The file can't be read.
        XtceError: The XML is malformed or isn't valid XTCE.
        Exception: Whatever a method of the handler raised.
    """
    with open(path, "rb") as f:
        return parse(f.read(), handler)


__all__ = ["METHODS", "parse", "parse_file"]

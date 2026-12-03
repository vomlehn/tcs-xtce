"""Reading and writing OMG XTCE documents: the tcsxtce-parse crate for
Python, operational code, run while a program initializes.

This package is only a bridge to the Rust: the extension module
``tcsxtce_parse._native`` does the work, and nothing here does anything the
Rust doesn't.  It reads a document two ways:

* into a tree of the data classes of :mod:`tcsxtce_parse.generated`, one
  for each type of the XTCE schema (``references/SpaceSystem.xsd``), from
  which the binding generator, ``tcs-xtce-binding``, writes them; do not
  edit them by hand.  :class:`Document` holds the tree, with the managed
  buffers it is read from and written to, which are preallocated and
  reused for as long as the document lives;
* with typed callbacks, :func:`tcsxtce_parse.handler.parse`: a handler's
  method for each element type, named as Rust's
  ``tcsxtce_parse::handler::Observer`` names it, is called with each
  element of that type as it is made.

:mod:`tcsxtce_parse.dynxtce` is the run-time codec, which packs and
unpacks a mission's packets with no code generated for them, and
:mod:`tcsxtce_parse.digest` the digest of what a document means, which two
programs compare to check that they were built from the same XTCE.  The
packet runtime that generated code runs on is :mod:`tcsxtce`; the parser
that generates the code is the ``tcs-xtce`` command, which is Rust.

The XML binding is loaded the first time one of its names is used, so that
the package can be imported before ``make generate`` has written it and
``make python`` built the extension module.

>>> from tcsxtce_parse import Document, SpaceSystemType
>>> doc = Document(SpaceSystemType(name="Demo"))
>>> data = doc.to_bytes()
>>> Document.from_bytes(data).root == doc.root
True
"""

from tcsxtce import DEFAULT_CAPACITY, ManagedBuffer
from tcsxtce import XtceError

# What the package itself gives, beside the XML binding's names.
_OWN = ["DEFAULT_CAPACITY", "Document", "ManagedBuffer", "XtceError",
        "from_xml", "to_xml"]

# The package's modules and subpackages, which an import loads rather than
# the XML binding: `from tcsxtce_parse import digest` asks for one of these
# by name before importing it.
_MODULES = {"_native", "digest", "document", "dynxtce", "generated", "handler"}


def __getattr__(name: str):
    """Gives a name of the XML binding, loading it the first time.

    Args:
        name: The name.

    Returns:
        What it names: ``Document``, ``from_xml`` or ``to_xml``, a data
        class or constant of the binding, or the list of every public name
        for ``__all__``.

    Raises:
        AttributeError: The package has no such name, or the name is one of
                        its modules, not yet imported.
        ImportError:    The binding has not been generated, or the
                        extension module that reads and writes it not
                        built.
    """
    if name in _MODULES or name.startswith("__") and name != "__all__":
        raise AttributeError("module 'tcsxtce_parse' has no attribute "
                             f"{name!r}")
    try:
        from . import document, generated
    except ModuleNotFoundError as e:
        if e.name != f"{__name__}.generated":
            raise
        raise ImportError(f"tcsxtce_parse.{name} is in the XML binding, "
                          "tcsxtce_parse/generated.py, which has not been "
                          "generated: run make generate", name=__name__) from e
    if name == "__all__":
        return _OWN + list(generated.__all__)
    if name in ("Document", "from_xml", "to_xml"):
        return getattr(document, name)
    if name in generated.__all__:
        return getattr(generated, name)
    raise AttributeError(f"module 'tcsxtce_parse' has no attribute {name!r}")


def __dir__() -> list:
    """Lists the package's names, the XML binding's included.

    Returns:
        The names, sorted.
    """
    return sorted(set(globals()) | set(__getattr__("__all__")))

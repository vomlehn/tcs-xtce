"""A SHA-256 digest of what an XTCE document means.

Two programs that exchange packets were built from the same packet
definitions if their XTCE documents have the same digest, so each can
send the other its digest and compare, rather than describing the data in
every message.

This is the Rust digest, ``tcsxtce_parse::digest``, through the extension
module ``tcsxtce_parse._native``; it does nothing the Rust doesn't, and C
and C++ compute the same digest with the same Rust, through
``libtcsxtce-parse``. The Rust module's documentation gives the encoding
whose SHA-256 hash it is.  In short, the digest covers the document's
elements, attributes and text, but not what leaves its meaning the same:
comments and processing instructions, whitespace between elements and at
the start and end of text, the order of attributes, the namespace
prefixes used, and the order of the children of elements that hold
unordered collections (``UNORDERED``), such as the parameters of a
``ParameterSet``.

The document is read as XML 1.0 in UTF-8.  It is an error, raised as
:class:`tcsxtce.XtceError`, for it to be malformed, to declare another
encoding, to have a DOCTYPE, or to have a root element other than
``SpaceSystem``; a file that can't be read raises ``OSError``.  A
document is given as ``str`` or as bytes-like UTF-8, a file as a ``str``
or ``os.PathLike`` path.

A mission whose definitions are split across several documents has one
digest for the set (``digest_set``, ``digest_files``): the SHA-256 hash of
the documents' encodings, sorted by their bytes and concatenated.  It
doesn't depend on the order the documents are given in, and the digest of
a set of one document is that document's digest.

A digest is ``DIGEST_SIZE`` (32) bytes, or twice as many lowercase hex
digits.

    >>> from tcsxtce_parse.digest import digest
    >>> ns = "http://www.omg.org/spec/XTCE/20250214"
    >>> one = f'<SpaceSystem xmlns="{ns}" name="A"/>'
    >>> two = f'<SpaceSystem name="A" xmlns="{ns}"><!-- c --></SpaceSystem>'
    >>> digest(one) == digest(two)
    True
"""

try:
    from ._native import digest as _digest
except ImportError as e:
    raise ImportError("tcsxtce_parse computes the digest with its extension "
                      "module, tcsxtce_parse._native, which is not built: in a "
                      "tcs-xtce checkout, run make python; a wheel always has "
                      "it", name=__name__) from e

DIGEST_SIZE = _digest.DIGEST_SIZE
UNORDERED = _digest.UNORDERED
checked_digest = _digest.checked_digest
digest = _digest.digest
digest_bytes = _digest.digest_bytes
digest_file = _digest.digest_file
digest_file_bytes = _digest.digest_file_bytes
digest_files = _digest.digest_files
digest_files_bytes = _digest.digest_files_bytes
digest_set = _digest.digest_set
digest_set_bytes = _digest.digest_set_bytes
digest_string = _digest.digest_string
encoding = _digest.encoding

__all__ = ["DIGEST_SIZE", "UNORDERED", "checked_digest", "digest",
           "digest_bytes", "digest_file", "digest_file_bytes", "digest_files",
           "digest_files_bytes", "digest_set", "digest_set_bytes",
           "digest_string", "encoding"]

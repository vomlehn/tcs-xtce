* - ``charset-byte-order``
  - ``reject``
  - A character set such as ``UTF-16LE`` whose byte order contradicts
    ``byteOrder``, or its default, ``mostSignificantByteFirst``, where
    it is absent, is refused as unsupported (`contradictory 1`_).
* -
  - ``charset-wins``
  - Such a character set keeps its own byte order, with a warning.
    Source: the schema's annotations of the character sets. It was the
    default before 1.0; ``tcsxtce-0`` takes it, without the warning
    where ``byteOrder`` is absent.
* -
  - ``attribute-wins``
  - ``byteOrder`` wins, or its default where it is absent, with a
    warning. Source: the schema's ``byteOrder``.
* -
  - ``written-wins``
  - A ``byteOrder`` written in the document wins, and the character
    set's own order wins over the default, with a warning. Source:
    tcs-xtce's own.

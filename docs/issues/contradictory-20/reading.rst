20. .. _reading-contradictory-20:

    **Segment** ``order`` (`contradictory 20`_). tcs-xtce refuses
    ``order="0"``, or any ``order`` below 1, as an issue in the document,
    as the schema does: ``order`` is a ``PositiveLongType``, at least 1
    (XTCE 1.3 schema, lines 6331 and 6336), whatever the segment entries'
    annotations and the Element Description's example say. There is no
    option, as the schema's type is explicit and a document can always
    number its segments from 1.

    The segment of lowest ``order``, or without ``order`` attributes the
    first in the entry list, holds the first bits of the value's encoded
    bits, as they would lie together in one field, and the value's
    encoding, little-endian or not, then decodes them: for a big-endian
    value, its most significant bits.

    Why no option: each segment entry's annotation says its segments
    come one after another in time, the first part of the thing first,
    and that ``order`` says which part each is when they don't
    (``ParameterSegmentRefEntryType``, ``ContainerSegmentRefEntryType``
    and ``StreamSegmentEntryType``, XTCE 1.3 schema, lines 631, 508 and
    756; XTCE 1.2 schema, lines 594, 471 and 719). For a container or a
    stream the first part can only be its first bits, and the parameter's
    annotation uses the same words, so segments in ``order`` rebuild the
    value's bits as they would be sent whole. Taking the first segment
    as the value's least significant part instead would reverse the bits
    of a big-endian value sent in segments in the order they come, which
    contradicts "the first part first". The parameter's annotation
    doesn't spell out what its first part is, so the point rests on the
    three annotations being read alike. Earlier versions had a
    ``--resolve-open`` option for the point, ``segment-order``, which
    refused a parameter in two or more segments by default; its reading
    ``msb-first``, tcs-xtce 0's, is what tcs-xtce now always does, and
    its reading ``lsb-first`` is gone, as no implementation is known to
    read the point so.

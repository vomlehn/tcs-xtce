20. .. _reading-contradictory-20:

    **Segment** ``order`` (`contradictory 20`_). tcs-xtce refuses
    ``order="0"``, or any ``order`` below 1, as an issue in the document,
    as the schema does: ``order`` is a ``PositiveLongType``, at least 1
    (XTCE 1.3 schema, lines 6331 and 6336), whatever the segment entries'
    annotations and the Element Description's example say. There is no
    option, as the schema's type is explicit and a document can always
    number its segments from 1.

    Which end of the value the segment of lowest ``order`` holds is
    refused by default (``--resolve-open segment-order:reject``);
    ``segment-order:msb-first``, tcs-xtce 0's reading, puts it in the
    most significant bits, and ``segment-order:lsb-first`` in the least.

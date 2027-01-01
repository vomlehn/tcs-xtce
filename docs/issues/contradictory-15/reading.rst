15. .. _reading-contradictory-15:

    ``RepeatEntry`` ``Count`` (`contradictory 15`_). In an XTCE 1.3
    document, tcs-xtce takes the count as the number of entries, always,
    as Yamcs does; a fixed count below 1 is refused, and one another
    value gives may be 0, for no entries. A repeated container with no
    entries takes only the bits of its copies' ``Offset``.

    Why no option for XTCE 1.3: its schema says the count is the
    "number of appearances", that "A Count of 1 indicates no
    repetition", and that it "must be positive where 1 is the same as
    not specifying a RepeatEntry" (XTCE 1.3 schema, ``RepeatType``, line
    5551, and its ``Count``, line 5556); ``ArgumentRepeatType`` is
    "Identical to RepeatType" (line 5568). The Element Description
    conflicts with it: it makes a count of one two entries, the entry
    and one repeat (660.1-G-2, 4.3.4.8.10.3.2, p. 4-148, and 5.3.3, p.
    5-8). tcs-xtce follows the schema: the XTCE 1.3 specification makes
    the schema its normative part (clause 2, p. 1, and 6.3, p. 16), and
    660.1-G-2 is an Informational Report. Earlier versions had a
    ``--resolve-open`` option for the point, ``repeat-count``, which
    refused every ``RepeatEntry`` by default; its reading ``count-all``,
    tcs-xtce 0's, is what tcs-xtce now always does for XTCE 1.3, and its
    reading ``count-extra`` is gone for XTCE 1.3.

    In an XTCE 1.2 document the point is open, as XTCE 1.2's "the count
    of repeated structures" (XTCE 1.2 schema, lines 5196 and 5201) fits
    both readings. By default tcs-xtce refuses an XTCE 1.2
    ``RepeatEntry`` as unsupported (``--resolve-open
    repeat-count-12:reject``); ``repeat-count-12:count-all`` takes the
    count as the number of entries, as XTCE 1.3 says, and
    ``repeat-count-12:count-extra`` as the number of repeats after the
    first, as the Element Description says, so that 1 is two entries and
    0 one: one is added to the count as the document is converted to XTCE
    1.3, to a ``FixedValue``, to each value of a ``DiscreteLookupList``,
    and to the intercept of a ``DynamicValue``'s ``LinearAdjustment``.

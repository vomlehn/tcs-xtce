22. .. _reading-ambiguous-22:

    **A boolean's engineering value** (`ambiguous 22`_). The Element
    Description writes a boolean's value as an ``xs:boolean`` ("For
    Boolean, xsd:boolean is used", 660.1-G-2, 3.4.3.2.6, p. 3-9), but the
    schema calls ``oneStringValue`` the "Enumeration string representing
    the 1 value" (XTCE 1.3 schema, ``BooleanDataType``, line 3410), which
    reads as the value being that text, as an enumeration's is its
    label. Under ``--resolve-open boolean-value:boolean``, tcs-xtce 0's
    reading, a boolean's engineering value is true for raw 1 and false
    for raw 0, in every language. Under ``boolean-value:string`` it is
    the text of ``oneStringValue`` for 1 and of ``zeroStringValue`` for
    0, both ways: the run-time codec's slots give and take that text, and
    refuse a boolean value, true or false, and any text that is neither
    string; text is compared with the strings only, so the text
    ``true`` is taken where ``oneStringValue`` is ``true``. Criteria, alarms
    and algorithms read the value as before, and the documents' boolean
    values are written as `reading-ambiguous-8`_ says. The generated
    code doesn't hold the text yet, and generating code for a mission
    with a boolean is refused under ``string``, as is the run-time
    codec's decoding or encoding of a value of such a type alone, outside
    a packet.

    By default tcs-xtce refuses every boolean type as unsupported
    (``--resolve-open boolean-value:reject``), as the readings give every
    boolean value differently. The reading of tcs-xtce 0 is
    ``boolean-value:boolean``, which ``boolean-value:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.

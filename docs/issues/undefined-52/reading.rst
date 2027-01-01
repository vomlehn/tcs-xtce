52. .. _reading-undefined-52:

    **A negative binary size** (`undefined 52`_). tcs-xtce refuses a
    negative ``SizeInBits``, ``-1`` among them, as invalid, with no
    option (the user's decision Q-dp-2, 2026-12-31). Why no option: the
    size is the "Number of bits this value occupies on the stream"
    (XTCE 1.3 schema, ``BinaryDataEncodingType``'s ``SizeInBits``, line
    3865, and ``ArgumentBinaryDataEncodingType``'s, line 3839; XTCE 1.2
    schema, lines 3704 and 3678), and no value occupies a negative
    number of bits. The ``long`` range of ``FixedValue`` comes from
    ``IntegerValueType`` (1.3, line 4923), a general type used for
    values that may well be negative, and says nothing of sizes; no XTCE
    document gives ``-1`` or any negative size a special meaning.

    ``--match-implementation negative-size:yamcs`` reads a negative
    size as Yamcs 5.14.2 does (see the manual's table of departures,
    and the user's decision Q-dp-7, 2027-01-01): encoding writes all
    the bytes of the value; data that a ``FromBinaryTransformAlgorithm``
    decodes is offered the rest of the packet, and the algorithm says
    how much it takes; other data, decoding, takes the size divided by
    8, rounded toward zero, bytes: none for ``-1`` to ``-7``, and a
    failure for ``-8`` or less. Entries may follow it. Its
    ``Yamcs:EmbeddedTc`` form is still refused, as is a negative size
    on a string, an array element, an aggregate member, in a repeated
    container or on a container's ``BinaryEncoding``, and one that
    doesn't fit 32 bits.

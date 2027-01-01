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

    ``--match-implementation negative-size:yamcs`` reads ``-1`` much as
    Yamcs does (see the manual's table of departures): encoding writes
    all the bytes of the value; data that a
    ``FromBinaryTransformAlgorithm`` decodes is offered the rest of the
    packet, and the algorithm says how much it takes, and entries may
    follow it; other data, decoding, takes the rest of the packet,
    whole bytes of it, and must be the packet's last entry. Its
    ``Yamcs:EmbeddedTc`` form is still refused, as is ``-1`` on a
    string, an array element, an aggregate member or a container's
    ``BinaryEncoding``, and any other negative size.

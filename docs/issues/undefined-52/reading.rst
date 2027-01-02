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
    failure for ``-8`` or less. Entries may follow it. An array's
    elements, an aggregate's members and the copies of a repeated
    telemetry container are each read so, one after another, as Yamcs
    decodes each element, member and copy by the same path as a lone
    value (``SequenceEntryProcessor.extractArray`` and
    ``extractAggregateDataType``, ``SequenceContainerProcessor.extract``)
    and encodes all the bytes of each element and member
    (``MetaCommandContainerProcessor.doEncodeRawValue``). Still refused:
    a negative size on a string, which Yamcs fails to decode
    (``DataEncodingDecoder.extractRawString``); in a container that a
    command repeats, as Yamcs's
    ``MetaCommandContainerProcessor.encode`` leaves out a
    ``RepeatEntry`` and the containers a ``ContainerRefEntry`` names,
    so that there is no behaviour of its to copy; the
    ``Yamcs:EmbeddedTc`` form, which Yamcs sizes by the embedded
    packet's own length (``PusCommandPostprocessor.findEmbeddedTcs``),
    a Yamcs extension; on a container's ``BinaryEncoding``; and one
    that doesn't fit 32 bits. Yamcs 5.14.2 is commit be5f7d1, read for
    its behaviour only.

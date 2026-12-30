16. .. _reading-contradictory-16:

    ``RepeatEntry`` ``Offset`` (`contradictory 16`_). tcs-xtce: 0, as the
    schema says, with no gap after the last repeat.

    Why no option: an XTCE 1.3 document's ``Offset`` has the default its schema
    states, 0, with no space reserved after the last repeat (lines 5551 and
    5561); the ``offsetSizeInBits`` with a default of 1 that the Element
    Description describes is XTCE 1.1's, and tcs-xtce doesn't read XTCE 1.1
    documents.

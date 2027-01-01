12. .. _reading-undefined-12:

    **What a string's size tag counts, and what its sizes include**
    (`undefined 12`_). The schema's ``LeadingSize`` gives "the size of the
    string contents" without a unit, and its ``Fixed`` size and
    ``maxSizeInBits`` don't say whether they count the size tag or the
    terminator (XTCE 1.3 schema, ``SizeInBitsType``, lines 4232 and 4245;
    ``VariableStringType``, line 4330); nor does the Element Description
    (660.1-G-2, 4.3.2.2.5.5.4 and 4.3.2.2.5.5.6, pp. 4-28 and 4-29).

    *What a size tag counts.* Under ``--resolve-open size-tag-unit:bytes``,
    tcs-xtce 0's reading, tcs-xtce's own, the tag counts the bytes of the
    string, a byte order mark's among them; under ``size-tag-unit:bits``
    it counts the string's bits, a byte order mark's among them, and
    decoding fails with ``InvalidValue`` where they aren't whole bytes.
    The two differ in every character set, ``US-ASCII``'s too: ``SAFE``
    has a tag of 4 under one and 32 under the other. Under
    ``size-tag-unit:characters`` it counts the string's characters, a
    byte order mark not among them, as it is no character of the text: a
    UTF-8 ``café`` has a tag of 4 and five bytes, and a UTF-16 character
    beyond U+FFFF, two code units, counts once. Decoding reads one
    character at a time, failing with ``InvalidString`` at a byte that
    starts no UTF-8 character, and with ``TooLong`` where the characters
    pass the string's size. By default tcs-xtce refuses a string
    with a ``LeadingSize``, in any character set, as unsupported
    (``--resolve-open size-tag-unit:reject``); ``size-tag-unit:tcsxtce-0``
    and ``all:tcsxtce-0`` give ``bytes``.

    *What a string's sizes include.* A fixed size counts the size tag and
    the terminator, with no option: the string, tag and terminator too,
    is the whole of its ``FixedValue``. Why no option: ``FixedValue``'s
    annotation makes it also the string's size in bits where it appears
    in a container (XTCE 1.3 schema, line 4232; XTCE 1.2 schema, line
    3977), and the Element Description says the string "fits within the
    'box' of FixedValue", beside both the terminator and the size tag
    (660.1-G-2, 4.3.2.2.5.5.5 and 4.3.2.2.5.5.6, p. 4-29); a tag or
    terminator outside that size would make the entry longer than its
    own size. Earlier versions let ``--resolve-open
    string-size-includes:counted-apart`` put them outside it; a fixed
    size no longer reads so, under that reading or any other.

    What ``maxSizeInBits`` includes stays open, as its annotation (lines
    4288 and 4330) doesn't say. Under ``--resolve-open
    string-size-includes:counted-in``, tcs-xtce 0's reading, tcs-xtce's
    own, the size tag and the terminator are inside ``maxSizeInBits`` and
    inside a size that a ``DynamicValue`` or ``DiscreteLookupList``
    gives. By default tcs-xtce refuses a ``Variable`` string as
    unsupported (``--resolve-open string-size-includes:reject``), as every
    one has a ``LeadingSize`` or a ``TerminationChar`` that its
    ``maxSizeInBits`` may or may not count.
    ``string-size-includes:tcsxtce-0`` and ``all:tcsxtce-0`` give
    ``counted-in``. Under ``string-size-includes:counted-apart``,
    ``maxSizeInBits`` counts the characters alone, and the size tag and
    the terminator take bits of their own beyond it: the tag just before
    the characters, the terminator just after them. A ``US-ASCII`` string
    with ``maxSizeInBits="32"`` and a 16-bit tag then holds four
    characters in 48 bits, where under ``counted-in`` it holds two in 32.

    A size that a ``DynamicValue`` or ``DiscreteLookupList`` gives a
    ``Variable`` string is not a count of its characters but the entry's
    whole allocation in bits, as the XTCE 1.3 schema's
    ``VariableStringType`` says ("the container entry list allocation in
    bits"), and the tag or terminator lies within it. ``counted-apart``
    puts them outside the size, so the two conflict: under
    ``counted-apart`` such a string, with a ``LeadingSize`` or a
    ``TerminationChar``, is refused as unsupported, whatever else is
    chosen, and the message names ``counted-in``, the reading that agrees
    with an allocation. This is a refusal only, because no reasonable
    reading fits both settings. ``counted-apart`` keeps its meaning where
    a size isn't an allocation: ``maxSizeInBits``.

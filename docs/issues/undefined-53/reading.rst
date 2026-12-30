53. .. _reading-undefined-53:

    **How an array's or an aggregate's JSON** ``initialValue`` **is
    read** (`undefined 53`_). tcs-xtce reads it strictly as RFC 8259
    defines JSON: no single quotes, trailing commas, comments or text
    after the value. Inside it, an integer is a JSON number without a
    fraction or exponent, a float any JSON number, a boolean ``true`` or
    ``false``, and a string, an enumeration's label, binary data's
    hexadecimal digits and a time in XTCE's form are JSON strings, with
    JSON's escapes. An array's gives exactly one value for each element;
    one whose count varies is refused unless ``--resolve-open
    initial-array-count:current`` reads it (`reading-undefined-62`_). An
    aggregate's may leave
    members out, which start with their own ``initialValue``, else their
    type's; a name the aggregate hasn't, or one given twice, is refused.
    Each member takes the first of these that gives it a value: the
    parameter's or argument's own JSON, the ``Member``'s own
    ``initialValue``, the aggregate type's JSON, the member type's
    ``initialValue``, a reading of tcs-xtce's own, from the schema's
    "JSON syntax". Yamcs, the one implementation found that reads this
    JSON, agrees on missing and unknown members.

    The readings differ on three forms that Yamcs reads and this one
    refuses: a boolean written as one of its type's strings, such as
    ``"True"``; a number whose digits spell one of an enumeration's
    labels, such as ``7`` for the label ``7``; and an array whose fixed
    dimension is given another number of elements. By default tcs-xtce
    refuses them as unsupported (``--resolve-open json-initial:reject``).
    ``json-initial:strict``, the reading above, tcs-xtce 0's, refuses
    them as issues in the document, and ``json-initial:tcsxtce-0`` and
    ``all:tcsxtce-0`` give it too. ``--match-implementation
    json-initial:yamcs`` reads them as Yamcs does (see `Matching other
    implementations: --match-implementation`_). A string that is neither
    of a boolean's strings, and a number that spells no label, are
    refused under every reading.

    An XTCE 1.2 ``Argument``'s ``initialValue``, where its type is an
    array or aggregate type, is refused as unsupported by default
    (``--resolve-open v12-argument-initial-value:reject``; see `Reading
    XTCE 1.2`_), as XTCE 1.2 lists no form for it;
    ``v12-argument-initial-value:json`` reads it as the JSON above.

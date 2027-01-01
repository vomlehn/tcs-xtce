10. .. _reading-contradictory-10:

    **An enumeration's value written as a number** (`contradictory 10`_).
    tcs-xtce takes an enumeration's value, in a comparison, an assignment
    or an ``initialValue``, as one of its labels, a label that is itself a
    number included, and refuses a value that is no label, such as a
    number that is no label, saying to write the label (the one whose
    value the number is, where there is one). How it refuses follows
    where XTCE makes the label a rule of validity, as only schema
    validation and an ``appinfo`` make a document invalid. An ``appinfo``
    does so for an ``initialValue``: a Parameter's and an Argument's ("The
    value type must match" the type, XTCE 1.3 schema, lines 1107 and
    1692), an aggregate ``Member``'s (line 3681) and an enumerated type's
    ("Label must be in the enumeration list to be valid", lines 3490 and
    3513); and for a ``ParameterToSet``'s ``NewValue`` (line 2268), whose
    type's ``appinfo`` says "Value type must match Parameter type" (line
    2256). There such a value is refused as invalid. Elsewhere only the
    schema's documentation says the value is a label, in an
    ``ArgumentAssignment``'s ``argumentValue`` (line 1364), a
    ``Comparison``'s ``value`` (line 4697) and a ``ComparisonCheck``'s
    ``Value`` (line 4651), so there such a value is refused as
    unsupported: XTCE doesn't make the document invalid, but gives the
    value no meaning tcs-xtce reads.

    Why no option: every place the XTCE 1.3 schema says how such a value
    is written gives a label: "enum data type using label name" for an
    ``initialValue`` (lines 1106 and 1691) and a ``ComparisonCheckType``'s
    ``Value`` (line 4651), and "enum=xs:string from EnumerationList" for an
    ``argumentValue`` (line 1364), a ``NewValue`` (line 2268) and a
    ``Comparison``'s ``value`` (line 4697). The Element Description's text
    says so too (660.1-G-2, 3.4.3.2.6, p. 3-9), as does its example in
    4.4.5.2.3.3 (p. 4-163), ``argumentValue="ON"``. One of its examples
    conflicts with them: 5.6.2 (p. 5-21) assigns ``argumentValue="1"`` and
    ``"0"`` to an argument of type ``ONorOFFEnum``, a type the Element
    Description never defines. tcs-xtce follows the schema: the XTCE 1.3
    specification makes the schema its normative part (clause 2, p. 1,
    and 6.3, p. 16), and 660.1-G-2 is an Informational Report. Earlier
    versions had a ``--resolve-open`` option for the point,
    ``enum-number``, whose readings ``label-first`` (tcs-xtce 0's), which
    took a number that is no label as a value, and ``value-first``, which
    took a number as a value even where a label is that number, are gone;
    its reading ``label`` is what tcs-xtce now always does.

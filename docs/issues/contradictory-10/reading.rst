10. .. _reading-contradictory-10:

    **An enumeration's value written as a number** (`contradictory 10`_).
    tcs-xtce takes an enumeration's value, in a comparison, an assignment
    or an ``initialValue``, as one of its labels, a label that is itself a
    number included, and refuses a value that is no label.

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

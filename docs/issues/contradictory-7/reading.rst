7. .. _reading-contradictory-7:

   **More than one size on a string** (`contradictory 7`_). tcs-xtce
   follows the schema: a size tag wins over a terminator, and a
   ``DynamicValue`` or ``DiscreteLookupList`` gives a terminated or tagged
   string's whole allocation in bits ("the container entry list allocation
   in bits", XTCE 1.3 schema, ``VariableStringType``), within which the
   terminator or tag ends its characters.

   In an XTCE 1.3 ``Variable`` string the second has no option, and
   nothing is refused. Why no option: XTCE 1.3's ``VariableStringType``
   makes the ``DynamicValue`` or ``DiscreteLookupList`` an optional
   choice of allocation and requires beside it a ``LeadingSize`` or a
   ``TerminationChar``, which it says is encoded or decoded within that
   allocation (XTCE 1.3 schema, lines 4299 and 4314). The Element
   Description's rule that more than one size is an error (660.1-G-2,
   4.3.2.2.5.5.7, p. 4-31) was written for XTCE 1.2, whose
   ``VariableStringType`` required the value and made the tag and
   terminator optional; read against 1.3 it would leave the optional
   allocation no use at all.

   By default tcs-xtce refuses as unsupported a fixed string with both a
   ``LeadingSize`` and a ``TerminationChar``, and an XTCE 1.2
   ``Variable`` string whose ``DynamicValue`` or ``DiscreteLookupList``
   comes with a ``LeadingSize`` or a ``TerminationChar``, whose 1.2
   schema doesn't say the tag or terminator lies within it
   (``--resolve-open string-sizes:reject``). The ``TerminationChar`` may
   be the document's own or the 00 that
   ``v12-variable-string:terminator-00`` supplies to a string with
   neither (`undefined 166`_). The reading above is
   ``string-sizes:tag-or-terminator``, which ``string-sizes:tcsxtce-0``
   and ``all:tcsxtce-0`` give too. tcs-xtce asks the 1.2 question as it
   converts the document to 1.3 (see "Reading XTCE 1.2").

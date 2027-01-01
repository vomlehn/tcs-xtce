.. _contradictory 7:

Contradictory 7: More than one size on a string
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema lets a string's ``SizeInBits`` hold a ``TerminationChar`` and a
``LeadingSize`` together: "If a LeadingSize is specified, then the
TerminationChar element does not have a functional meaning." In XTCE 1.3 a
``Variable`` string must have one of them and may have a ``DynamicValue``
too; in XTCE 1.2 it must have a ``DynamicValue`` or lookup and may have
either or both of them. The Element Description says "It is an error if
SizeInBits is set and both TerminationChar and LeadingSize are set", and
of a ``Variable`` string "It an error for more than one of these to be
set, even though the syntax allows it." The specification's text says
"either a termination character, or a leading size parameter".

Locations:

* XTCE 1.3 specification: 6.1.2.1, "ParameterTypeSet", p. 7: "the size in
  bits or variable size determined by either a termination character, or
  a leading size parameter".
* XTCE 1.3 schema: ``SizeInBitsType`` (line 4222): ``Fixed`` (line 4224),
  optional ``TerminationChar`` (line 4238) and ``LeadingSize`` (line
  4243), whose annotation (line 4245) says "If a LeadingSize is
  specified, then the TerminationChar element does not have a functional
  meaning."; ``VariableStringType`` (line 4292): an optional choice (line
  4297) of ``DynamicValue`` (line 4301) or ``DiscreteLookupList`` (line
  4306), then a required choice (line 4312) of ``LeadingSize`` (line 4316)
  or ``TerminationChar`` (line 4321).
* XTCE 1.2 specification: as XTCE 1.3, p. 7.
* XTCE 1.2 schema: ``SizeInBitsType`` (line 3969), the same:
  ``TerminationChar`` (line 3985), ``LeadingSize`` (lines 3990 and 3992);
  ``VariableStringType`` (line 4031): a required choice (line 4036) of
  ``DynamicValue`` (line 4037) or ``DiscreteLookupList`` (line 4042), then
  optional ``LeadingSize`` (lines 4048 and 4050) and ``TerminationChar``
  (line 4053).
* XTCE 1.1 specification: 7.1.2.1, "ParameterTypeSet", p. 9, as XTCE 1.3;
  A.2, "Schema Text", p. 61, reprints the 1.1 schema's choice.
* XTCE 1.1 schema: ``StringDataEncodingType``'s ``SizeInBits`` (line 2249)
  is a choice of one of ``Fixed``, ``TerminationChar`` and
  ``LeadingSize``, agreeing with the Element Description.
* 660.1-G-2: 4.3.2.2.5.5.4, "SizeInBits/Fixed/FixedValue Element", p.
  4-28: "If no other elements are set, then this is the specific size of
  the string."; 4.3.2.2.5.5.6, "SizeInBits/LeadingSize Element", p. 4-29:
  "RECOMMENDATION - It is an error if SizeInBits is set and both
  TerminationChar and LeadingSize are set."; 4.3.2.2.5.5.7, "Variable", p.
  4-31: "It an error for more than one of these to be set, even though the
  syntax allows it."
* 660.0-B-2: as XTCE 1.2, p. 17, and through Annex A, the XTCE 1.2 schema.

Partly settled for XTCE 1.3: its ``VariableStringType`` makes a
``DynamicValue`` or ``DiscreteLookupList`` an optional allocation beside
a required ``LeadingSize`` or ``TerminationChar``, encoded or decoded
within it (lines 4299 and 4314), so the Element Description's rule,
written for XTCE 1.2's ``VariableStringType``, would leave that
allocation no use there. A fixed string with both a size tag and a
terminator, and an XTCE 1.2 ``Variable`` string, stay open.

tcs-xtce's reading: `contradictory 7 in the manual
<tcs-xtce.html#reading-contradictory-7>`__.

Differences between XTCE versions that bear on it: `1213-053
<xtce-version-differences.html#v1213-053>`__.

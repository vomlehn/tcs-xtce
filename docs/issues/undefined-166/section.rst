.. _undefined 166:

Undefined 166: An XTCE 1.2 variable string with no leading size or terminator
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An XTCE 1.2 ``Variable`` string must take a size from a ``DynamicValue``
or a ``DiscreteLookupList``, and may have a ``LeadingSize`` and a
``TerminationChar``, each optional. With neither of the two, nothing says
where its content ends: at the end of the size looked up, or at a
terminator. ``TerminationChar`` is declared with ``default="00"`` and its
annotation calls null "the default", but an XML Schema default applies
only to an element that is present and empty, and here it is absent. The
Element Description lists the lookup, a leading size and a terminator as
separate ways to give the length. XTCE 1.3 requires one of ``LeadingSize``
and ``TerminationChar`` and makes the lookup optional. See also
`contradictory 7`_, on a string with more than one of them, and
`contradictory 73`_, on a ``Fixed`` string with neither.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.1, "ParameterTypeSet",
  p. 7, gives a string's "variable size determined by either a termination
  character, or a leading size parameter".
* XTCE 1.3 schema: ``VariableStringType`` (line 4292): an optional choice
  (line 4297) of ``DynamicValue`` (line 4301) or ``DiscreteLookupList``
  (line 4306), then a required choice (line 4312) of ``LeadingSize`` (line
  4316) or ``TerminationChar`` (line 4321).
* XTCE 1.2 specification: not addressed, as XTCE 1.3, p. 7.
* XTCE 1.2 schema: ``StringDataEncodingType``'s ``Variable`` (lines 4103
  and 4105), which asks for "the bit size of the string to use in
  containers with the dynamic elements"; ``VariableStringType`` (line
  4031): a required choice (line 4036) of ``DynamicValue`` (line 4037) or
  ``DiscreteLookupList`` (line 4042), then optional ``LeadingSize`` (line
  4048) and ``TerminationChar`` (lines 4053 and 4055), ``default="00"``:
  "For C and most strings, this is null (00), which is the default."
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: no such case; ``SizeInBits`` (line 2249) is a choice of
  one of ``Fixed`` (line 2252), an ``IntegerValueType`` that may be looked
  up, ``TerminationChar`` and ``LeadingSize``.
* 660.1-G-2: 4.3.2.2.5.5.7, "Variable", p. 4-31: the length may be given
  "by looking up another value (DynamicValue or DiscreteLookupList), by a
  leading size, or by a terminationChar", and "It an error for more than
  one of these to be set"; nothing on the terminator's default here.
* 660.0-B-2: as XTCE 1.2, p. 17, and through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 166 in the manual
<tcs-xtce.html#reading-undefined-166>`__.

Differences between XTCE versions that bear on it: `1213-053
<xtce-version-differences.html#v1213-053>`__.

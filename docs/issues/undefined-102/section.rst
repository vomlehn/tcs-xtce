.. _undefined 102:

Undefined 102: A terminated string with no terminator within its size
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``Variable`` string may take its size in the container from a
``DynamicValue`` or a ``DiscreteLookupList``, and have a
``TerminationChar`` that ends its contents within that size. Nothing
says what a decoder does when the bytes the size gives hold no
terminator: whether the packet is in error, or the string's contents run
to the end of its size, as those of a fixed-size string that fills its
field do. Nor does anything say whether an encoder may write a value that
fills the size without a terminator. Only a packet or a value without the
terminator relies on the point, not the document. Where the terminator
is counted apart from the size (`undefined 12`_), it always follows that
size, and the point doesn't arise.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.1, "ParameterTypeSet",
  p. 7, says only that a variable size is "determined by either a
  termination character, or a leading size parameter".
* XTCE 1.3 schema: ``VariableStringType`` (line 4292): an optional
  choice of ``DynamicValue`` (line 4301) or ``DiscreteLookupList`` (line
  4306), whose annotation (line 4299) calls the size they give the
  container's "allocation in bits"; then a choice (line 4312) whose
  annotation (line 4314) says the contents are encoded or decoded within
  that allocation, of ``LeadingSize`` or ``TerminationChar`` (line 4321),
  whose annotation (line 4323) says it marks the end of the contents,
  nothing on an allocation without one. ``ArgumentVariableStringType``
  (line 4250) is the same (lines 4257, 4272 and 4279).
* XTCE 1.2 specification: not addressed; 6.1.2.1, p. 7, as in 1.3.
* XTCE 1.2 schema: ``VariableStringType`` (line 4031): a required choice
  (line 4036) of ``DynamicValue`` (line 4037) or ``DiscreteLookupList``
  (line 4042), then an optional ``TerminationChar`` (line 4053), nothing
  on an allocation without one.
* XTCE 1.1 specification: not addressed; a string has no ``Variable``
  size.
* XTCE 1.1 schema: not addressed; ``StringDataEncodingType``'s
  ``SizeInBits`` (line 2249) has no ``Variable`` size.
* 660.1-G-2: 4.3.2.2.5.5.5, "SizeInBits/TerminationChar Element",
  p. 4-29: a fixed-size string "may be shorter due to the presence of
  the terminatingChar", so may fill its field; 4.3.2.2.5.5.7,
  "Variable", pp. 4-29 to 4-31, lists the ways a variable string's length
  is given, nothing on an allocation without a terminator.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema (not addressed).

tcs-xtce's reading: `undefined 102 in the manual
<tcs-xtce.html#reading-undefined-102>`__.

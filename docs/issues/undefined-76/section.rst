.. _undefined 76:

Undefined 76: An indirect entry that chooses a checksum field
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An ``IndirectParameterRefEntry`` includes whichever parameter its value
names, and a check's ``parameterRef`` names the parameter that holds the
check, but nothing says what a check is whose field only the value puts in
the packet: whether it covers the packet as laid out with the field, and
when it is computed, since which field is there is known only once the
value is.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``IndirectParameterRefEntryType`` (line 572), its
  annotation (line 574): "An entry whose name is given by the value of a
  ParamameterInstance"; the ``parameterRef`` of ``ChecksumType`` (lines
  2541 and 2543) and ``CRCType`` (lines 3970 and 3972), "the parameter that
  contains the value", with nothing on one an indirect entry chooses.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: not addressed; ``IndirectParameterRefEntryType`` (line
  535), and checks that name no parameter.
* XTCE 1.1 specification and schema: not addressed;
  ``IndirectParameterRefEntryType`` (schema line 524), and checks that
  name no parameter.
* 660.1-G-2: not addressed; 4.3.4.8.8, "IndirectParameterRefEntry",
  pp. 4-144 and 4-145, and 4.3.2.2.5.3, "ErrorDetectCorrect Element",
  pp. 4-24 and 4-25, say nothing of each other.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 76 in the manual
<tcs-xtce.html#reading-undefined-76>`__.

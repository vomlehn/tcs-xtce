.. _contradictory 42:

Contradictory 42: Element Description examples the schema refuses
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

XTCE says a document "must validate with the schema", but examples in
many places of the Element Description don't validate against the XTCE
1.3 or 1.2 schema. Those of 4.3.2.2.5.5.5, 4.3.2.2.5.5.6, 4.4.5.4.3,
4.3.2.3.5.3, 4.3.2.4.3.11.1, 4.3.2.4.2.8, 5.6.2 and 9.3.2.5 are valid
XTCE 1.1, whose schema has changed since; the other two are invalid in
every version. Each is
listed below with what refuses it:

* 4.3.2.2.3.3.2: a derived string type with an empty
  ``StringDataEncoding``, meant to inherit its base type's ("Empty or
  unspecified content does not override explicit content",
  4.3.2.2.3.1); the schema requires a ``SizeInBits`` or ``Variable``
  (XTCE 1.1: a ``SizeInBits``).
* 4.3.2.2.5.5.5: a ``SizeInBits`` holding only a ``TerminationChar``; the
  schema requires its ``Fixed``.
* 4.3.2.2.5.5.6: a ``SizeInBits`` holding only a ``LeadingSize``; the
  schema requires its ``Fixed``.
* 5.6.2 and 9.3.2.5: a ``FixedValueEntry`` with a ``binaryValue`` but no
  ``sizeInBits``, which the schema requires.
* 4.3.4.9.4: a ``NextContainer`` inside a ``ComparisonList``, which
  holds only ``Comparison`` elements (`contradictory 18`_).
* 4.4.5.4.3: a ``MetaCommandStep`` with an ``ArgumentList`` of
  ``Argument`` elements with ``name`` and ``value``; the schema has an
  ``ArgumentAssignmentList``.
* 4.3.2.3.5.3 and 4.3.2.4.3.11.1: an ``EnumerationAlarm`` with an
  ``enumerationValue``; the schema requires ``enumerationLabel``.
* 4.3.2.4.2.8: ``SizeRangeInCharacters`` with the bounds ``0x00`` and
  ``0x7F``, which ``long`` doesn't allow (see also `contradictory 8`_).

Others are invalid in every version of the schema, some not even well-formed
XML:

* 3.4.3.5: an ``algorithmLocation`` without quotation marks.
* 4.3.2.4.2.9.4: a ``StringParameterType`` with ``name=""``, which the XTCE
  1.2 and 1.3 ``NameType`` refuses (XTCE 1.1's allows it).
* 4.3.2.5.2, Table 4-12: ``<xtce: RelativeTimeParameterType`` with a space,
  a type closed by another's end tag, an end tag without its ``>``, and two
  types and two parameters of one name, which the schema's keys refuse.
* 4.3.2.5.3, Table 4-18: a self-closed ``IntegerDataEncoding`` followed by
  its ``DefaultCalibrator``, ended by ``</xtce:IntegerDataEncoding/>``.
* 4.3.2.5.4.1: ``BVArray`` closed by ``<xtce:ArrayParameterType>``.
* 5.4.2.3.2: ``containerRef=" MyTimeStampHeader "``, with spaces, which XTCE
  1.3's ``NameReferenceWithPathType`` refuses and no XTCE 1.2 name can
  match.
* 5.8.4: an ``xtce:EntryList>`` without its ``<``.

Locations:

* XTCE 1.3 specification: 6.3, The Schema, p. 16: "Any XML document
  compliant with this specification must validate with the schema".
* XTCE 1.3 schema:

  * ``StringDataEncodingType`` (line 4360), a ``choice`` (line 4366) of
    ``SizeInBits`` and ``Variable`` with no ``minOccurs="0"``;
  * ``SizeInBitsType`` (line 4222), whose ``Fixed`` (line 4224) is
    required and ``TerminationChar`` (line 4238) optional;
  * ``ComparisonListType`` (line 4659), a sequence of ``Comparison``
    only; ``RestrictionCriteriaType``'s ``NextContainer`` (line 852);
  * ``MetaCommandStepType`` (line 2028), ``ArgumentAssignmentList``
    (line 2033);
  * ``EnumerationAlarmLevelType`` (line 6037), ``enumerationLabel``
    (line 6046), ``use="required"``;
  * ``StringDataType``'s ``SizeRangeInCharacters`` (line 3749), of
    ``IntegerRangeType`` (line 6132), whose ``minInclusive`` and
    ``maxInclusive`` are ``type="long"`` (line 6136 and after);
  * ``SizeInBitsType``'s ``LeadingSize`` (line 4243), optional, after
    the required ``Fixed`` (line 4224);
  * ``ArgumentFixedValueEntryType`` (line 333), the type of
    ``CommandContainerEntryListType``'s ``FixedValueEntry`` (line 1854),
    whose ``sizeInBits`` (line 349) is ``use="required"``.

* XTCE 1.2 specification: 6.3, The Schema, p. 16: the same sentence.
* XTCE 1.2 schema: the same, ``StringDataEncodingType`` (lines 4091 and
  4097), ``SizeInBitsType`` (lines 3969, 3971 and 3985),
  ``ComparisonListType`` (line 4385) and ``NextContainer`` (line 815),
  ``MetaCommandStepType`` (line 1964) with the element spelled
  ``ArgumentAssigmentList`` (line 1969), ``enumerationLabel`` (line
  5628), ``IntegerRangeType`` (lines 5714 and 5718) of ``long``,
  ``SizeInBitsType``'s ``LeadingSize`` (line 3990), and
  ``ArgumentFixedValueEntryType`` (line 296), the type of
  ``FixedValueEntry`` (line 1795), with ``sizeInBits`` (line 312)
  ``use="required"``.
* XTCE 1.1 specification: "The Schema", p. 18: "Any XML document
  compliant with this specification must validate with the schema";
  Annex A.2, Schema Text, reprints the 1.1 schema: ``ArgumentList``
  (p. 23), ``NextContainer`` (p. 26), ``enumerationValue`` and
  ``IntegerRangeType`` of ``xtce:FixedIntegerValueType`` (p. 76),
  ``FixedValueEntry`` (p. 44) and ``LeadingSize`` (p. 61).
* XTCE 1.1 schema: ``StringDataEncodingType``'s ``SizeInBits`` (line
  2249) is required, a ``choice`` (line 2251) of ``Fixed``,
  ``TerminationChar`` (line 2253) and ``LeadingSize``, so it accepts
  4.3.2.2.5.5.5 and, as it also offers ``LeadingSize`` (line 2259)
  alone, 4.3.2.2.5.5.6, but not 4.3.2.2.3.3.2;
  ``CommandContainerEntryListType``'s ``FixedValueEntry`` (line 1263)
  has an optional ``sizeInBits`` (line 1268); ``MatchCriteriaType``'s
  ``ComparisonList`` (line 2692) holds only ``Comparison``, and
  ``NextContainer`` (line 340) is beside it; ``MetaCommandStep``'s
  ``ArgumentList`` (line 170) of ``Argument`` (line 173) with ``name``
  and ``value``; ``EnumerationAlarm``'s ``enumerationValue`` (line 3071);
  ``IntegerRangeType``'s ``minInclusive`` (line 3086) of
  ``FixedIntegerValueType`` (line 2546), which allows "0x" forms
  (``HexadecimalType``, line 2597). It accepts 4.4.5.4.3,
  4.3.2.3.5.3, 4.3.2.4.3.11.1, 4.3.2.4.2.8, 5.6.2 and 9.3.2.5.
* 660.1-G-2:

  * 4.3.2.2.3.3.2, StringParameterType Example, p. 4-20:
    ``<xtce:StringDataEncoding/>`` in ``PSU-B_MsgType``;
  * 4.3.2.2.5.5.5, SizeInBits/TerminationChar Element, p. 4-29:
    ``<xtce:SizeInBits>`` holding only
    ``<xtce:TerminationChar>0000</xtce:TerminationChar>``;
  * 4.3.2.2.5.5.6, SizeInBits/LeadingSize Element, p. 4-29:
    ``<xtce:SizeInBits>`` holding only ``<xtce:LeadingSize
    sizeInBitsOfSizeTag="17"/>``;
  * 5.6.2, MetaCommand/CommandContainer Inheritance, p. 5-20:
    ``<xtce:FixedValueEntry binaryValue="AA"/>``; 9.3.2.5, MetaCommand,
    p. 9-7: ``<xtce:FixedValueEntry binaryValue="1e"/>`` (the same
    example in 9.3.2.10, Full Example, p. A-3, has ``sizeInBits="8"``);
  * 4.3.4.9.4, NextContainer Element, p. 4-151:
    ``<xtce:NextContainer containerRef="Latch"/>`` inside
    ``<xtce:ComparisonList>``;
  * 4.4.5.4.3, BlockMetaCommand Element, pp. 4-180 and 4-181:
    ``<xtce:ArgumentList>`` with
    ``<xtce:Argument value="ON" name="ValveState"/>``;
  * 4.3.2.3.5.3, enumerationValue Attributes, p. 4-55:
    ``<xtce:EnumerationAlarm alarmLevel="warning"
    enumerationValue="NUM_RANGE_ERR"/>``; 4.3.2.4.3.11.1, General
    (EnumerationAlarm Element), p. 4-80: "The enumerationValue is a
    string." and ``enumerationValue="TRIPPED"``;
  * 4.3.2.4.2.8, SizeRangeInCharacters, p. 4-71: "The values are given
    as integers in hex, binary, or octal representation" and
    ``minInclusive="0x00" maxInclusive="0x7F"``.
  * 3.4.3.5, "CustomAlgorithm Element", p. 3-16; 4.3.2.4.2.9.4, p. 4-74;
    Table 4-12, pp. 4-114 and 4-115; Table 4-18, p. 4-120; 4.3.2.5.4.1, pp.
    4-120 and 4-121; 5.4.2.3.2, p. 5-12; 5.8.4, p. 5-29.

* 660.0-B-2: as XTCE 1.2, p. 26 (6.3, The Schema), and through Annex A,
  the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 42 in the manual
<tcs-xtce.html#reading-contradictory-42>`__.

Why no option: a document must validate with the schema (XTCE 1.3, 6.3, p. 16),
so an example the schema refuses is invalid, with nothing to read; those valid
in XTCE 1.1 matter only for XTCE 1.1 documents.

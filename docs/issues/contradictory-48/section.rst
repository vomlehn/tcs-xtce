.. _contradictory 48:

Contradictory 48: Slips in the Element Description
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Several places in the Element Description contradict the rest of it,
or the schema, in small ways:

* 4.3.4.8.5.2 says "Subsection 5.4.4 contains full explanation" of
  dynamic container matching, and 4.3.7.3 points to 5.4.4 for an
  example of a ``MathAlgorithm``; 5.4.4 is "CommandContainerSet
  Inheritance". The explanation is in 5.5, Dynamic Container Matching,
  and the example in 5.11, Defining Pseudo-Parameters.
* 4.3.2.3.4, on ``ContextAlarmList``, says "the final else is the
  DefaultCalibrator"; the section, and the paragraph before, are about
  the default alarm.
* 4.3.2.2.5.3, on ``Parity`` with ``reference="end"``, gives "offset=length
  of item -1" as both "the first bit in the stream of the item" and the
  "parity location"; the section then breaks off at "The Checksum...".
* Names the schema doesn't have: ``ArgumentStreamSegmentRefEntryType``
  (``ArgumentStreamSegmentEntryType``);
  ``FromBinaryTransformationAlgorithm`` and
  ``ToBinaryTransformationAlgorthm`` (``FromBinaryTransformAlgorithm`` and
  ``ToBinaryTransformAlgorithm``); ``CalibratorListType``
  (``ContextCalibratorListType``); ``EEE754_1985`` (``IEEE754_1985``);
  ``MultiRangeAlarm`` (``AlarmMultiRanges``); ``prevEntry``
  (``previousEntry``); ``persistance`` (``persistence``); ``ContainRef`` and
  ``@containRef``, XTCE 1.1's element (``ContainerRef`` and
  ``@containerRef``); ``StreamSegmentRefEntry`` (``StreamSegmentEntry``,
  which its own example uses); ``BinaryEncoding/SizeInContainer``
  (``SizeInBits``); ``commandReleased`` (``commandRelease``, which its own
  example uses); ``PercentageComplete`` (``PercentComplete``);
  ``ContextSignifanceLevel`` (``ContextSignificanceList``); and
  ``ParametersToSuspendAlarms`` and ``ParameterToSuspendAlarmsOnSet``
  (``ParametersToSuspendAlarmsOnSet``).
* 3.4.3.2.6 says "For BinaryType, '0x' and '0o' and '0b' are placed before
  the value"; only ``0b`` is ``BinaryType``'s.
* 4.3.2.2.5.6.2 lists an integer's encodings as unsigned,
  twosComplement, onesComplement, "Binary Coded Decimal (BCD)" and
  packedBCD, leaving out ``signMagnitude``, which every schema defines.
* 4.3.2.4.1 says "XTCE has ten ParameterTypes" and names nine, String twice,
  leaving out the two time types its 4.3.2.4.8 and 4.3.2.4.9 describe.
* 4.3.4.8.2 says "All the items in EntryList are 'RefEntry'-named items",
  but ``StreamSegmentEntry`` is among them.
* p. 4-175 says of the verifiers "Two have slight additions"; in XTCE 1.2
  and 1.3 three do, ``FailedVerifier`` having a ``ReturnParmRef``.
* 4.3.4.5's ``DefaultRateInStream`` example has ``minimumValue="1.5"
  maximumValue="0.5"``, a minimum rate above its maximum; what a document
  with such a rate means is `undefined 192`_.
* 3.3.1 points to Annex B "for proper 'keys' enforced by the XTCE1.1
  standard"; Annex B says its keys "properly enforce XTCE1.2's @name
  uniqueness policy" and were "updated from XTCE 1.1's version, which in
  many cases were broken".
* 5.9 says an array type gives the size of its dimensions "for XTCE1.2"
  and that "This differs from XTCE 1.2, in which the size of each
  dimension is defined at the 'point of use'": the second is XTCE 1.1,
  as `contradictory 58`_ shows.
* 4.3.2.4.2.9.4's example restricts a string of a fixed 40 bits, five
  8-bit characters, to ``restrictionPattern="^REDALERT"``, which only a
  string of at least eight characters matches.

Locations:

* XTCE 1.3, 1.2 and 1.1 specifications: not addressed.
* XTCE 1.3, 1.2 and 1.1 schemas: not addressed, but for the names they
  give and ``signMagnitude``: ``IntegerEncodingType`` (XTCE 1.3, line
  4175, ``signMagnitude`` at line 4178; XTCE 1.2, line 3939, at line
  3942), and ``IntegerDataEncodingType``'s ``encoding`` (XTCE 1.1, line
  2187, at line 2191).
* 660.1-G-2:

  * 4.3.4.8.5.2, Dynamic Container Matching, p. 4-143: "Subsection 5.4.4
    contains full explanation of this concept.";
  * 4.3.7.3, MathAlgorithm Element, p. 4-158: "(For an example, see
    5.4.4.)";
  * 5.4.4, CommandContainerSet Inheritance, p. 5-15; 5.5, Dynamic
    Container Matching, p. 5-15: "Dynamic container matching is briefly
    described in 4.3.4.8.5.2."; 5.11, Defining Pseudo-Parameters, pp.
    5-30 and 5-31, whose example has ``<xtce:MathAlgorithm
    name="FahrenheitToCelsius">``;
  * 4.3.2.3.4, ContextAlarmList, p. 4-53: "Finally if none of them are
    active or in the alarm state, the default alarm should be considered
    next."; p. 4-54: "each ContextAlarm is an if-then, and the final else
    is the DefaultCalibrator.";
  * 4.3.2.2.5.3, ErrorDetectCorrect Element, p. 4-25: under
    "Reference=end", "offset=length of item -1: the first bit in the
    stream of the item;" and "length of item -1: parity location."; and
    "The Checksum..." at the end of the section.
  * 3.5, p. 3-22; Table 4-1, p. 4-18; 4.3.2.2.5.6.5 and 4.3.2.2.5.7.1, p.
    4-33; 4.3.2.3.7.1, p. 4-56; 4.3.4.8.10.2.2, p. 4-147; 4.3.3.8, p. 4-128;
    4.3.5, p. 4-156; 4.3.4.8.7, p. 4-144; Table 4-19, p. 4-153; 4.4.5.3.6.9,
    p. 4-177; p. 4-175; 4.4.5.3.1, p. 4-170, and Table 4-20, p. 4-165;
  * 3.4.3.2.6, p. 3-8; 4.3.2.4.1, p. 4-65; 4.3.4.8.2, p. 4-139; 4.3.4.5, p.
    4-135.
  * 4.3.2.2.5.6.2, encoding Attribute, p. 4-33: "Choose one of the
    following for the encoding attribute:", then a list of "unsigned
    (default)", "twosComplement", "onesComplement", "Binary Coded Decimal
    (BCD)" and "packedBCD".
  * 3.3.1, General, p. 3-2: "(See annex B for proper 'keys' enforced by
    the XTCE1.1 standard.)"; Annex B, Keys, p. B-1: "The following keys
    properly enforce XTCE1.2's @name uniqueness policy. These have been
    updated from XTCE 1.1's version, which in many cases were broken.";
    1.3 k), p. 1-1, calls them "XTCE 1.1 schema keys that have been
    fixed";
  * 5.9, Array Parameters, p. 5-29: for XTCE1.2, an ArrayParameterType
    gives "the size of dimension directly", which "differs from XTCE
    1.2, in which the size of each dimension is defined at the 'point of
    use' in a container.";
  * 4.3.2.4.2.9.4, defaultAlarmLevel Attribute, p. 4-74:
    ``restrictionPattern="^REDALERT"`` and
    ``<xtce:FixedValue>40</xtce:FixedValue>``.

* 660.0-B-2: not addressed.

tcs-xtce's reading: `contradictory 48 in the manual
<tcs-xtce.html#reading-contradictory-48>`__.

Why no option: the slips are editorial but one. Where a ``Parity`` with
``reference="end"`` sits matters only for a ``Parity`` in a data encoding, which
`contradictory 14`_'s refusal covers (``--resolve-open
encoding-parity:reject``); a container's ``Parity`` is held in the field its
``parameterRef`` names.

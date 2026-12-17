====================================================
Differences in meaning between XTCE 1.1, 1.2 and 1.3
====================================================

.. contents:: Contents
   :depth: 2
   :local:

Purpose
=======

tcs-xtce is to read XTCE 1.1 and 1.2 documents as well as 1.3 ones.
To read an older document without changing what it says, tcs-xtce must
know every place where the older version means something other than
1.3 does. This is that list: every difference found between the XTCE
1.1 and 1.2 schemas, and between the 1.2 and 1.3 schemas, each sorted
by what it means for reading an older document. A 1.1 document passes
through both steps, so both lists apply to it; a 1.2 document only the
second.

It is the list the reading of older versions is built from, and a
record of the decisions that reading needs. It isn't yet what tcs-xtce
does: where an entry recommends a reading, that is a recommendation
waiting for a decision, not a reading tcs-xtce has adopted.

How the list was made
=====================

The three schemas OMG published were compared, two at a time, by a
program that walks both from the root ``SpaceSystem`` element at once,
matching each element by its name (and by the renames listed below)
and following every element either schema allows. At each element it
compares:

- the content model: which child elements may appear, how often and in
  what order;
- every attribute: whether it is present, its use (required or
  optional), its default and fixed value, and its simple type, with the
  type's base, enumeration values, patterns and ranges;
- simple content: the type of the element's text;
- the documentation of the element, of its type, of each attribute and
  of each enumeration value, sentence by sentence, leaving out
  sentences that were only moved from one place to another.

A difference shared by many places (an attribute type used throughout
the schema, say) is listed once, at the first place found, with the
number of other places that share it. Every difference was then read
against both schemas and sorted into one of the categories below. Each
entry gives the line in each schema where the item is declared, which
are the lines of the files named under `The schemas`_.

The comparison covers the schemas only. The specification documents'
own prose was not compared between versions; where it matters,
`Issues in the XTCE specifications <xtce-issues.html>`__ already
records it. Every complex type each schema uses is reached from
``SpaceSystem``; the few the 1.1 schema declares and never uses
(``BinaryAlarmConditionType``, ``ParameterToSetType``,
``TimeAlarmConditionType``) and 1.3's unused ``ByteType`` can't occur
in a document and so aren't compared.

The renames the comparison follows are those the editor's converter
knows, each the same element under another name:

- 1.1 to 1.2: ``Message/ContainRef`` to ``ContainerRef``;
  ``InputSet/ParameterInstanceRef`` to ``InputParameterInstanceRef``;
  a ``BinaryParameterType``'s ``ContextAlarmList`` to
  ``BinaryContextAlarmList``; a ``MetaCommandStep``'s ``ArgumentList``
  and ``Argument`` to ``ArgumentAssigmentList`` and
  ``ArgumentAssignment``.
- 1.2 to 1.3: ``RelativeTimeAgumentType`` to
  ``RelativeTimeArgumentType``; a ``BinaryParameterType``'s
  ``BinaryContextAlarmList`` back to ``ContextAlarmList``;
  ``ArgumentAssigmentList`` to ``ArgumentAssignmentList``.

The schemas
===========

.. list-table:: The schemas compared
   :header-rows: 1
   :widths: 15 45 40

   * - Version
     - Where OMG publishes it
     - Namespace
   * - 1.1
     - https://www.omg.org/spec/XTCE/20061101/06-11-06.xsd
     - ``http://www.omg.org/space/xtce``
   * - 1.2
     - https://www.omg.org/spec/XTCE/20180204/SpaceSystem.xsd
     - ``http://www.omg.org/spec/XTCE/20180204``
   * - 1.3
     - https://www.omg.org/spec/XTCE/20250214/SpaceSystem.xsd
     - ``http://www.omg.org/spec/XTCE/20250214``

OMG doesn't allow its schemas to be redistributed, so none is in this
repository; ``make -C references editor`` downloads them, as
``xtce-1.1.xsd``, ``xtce-1.2.xsd`` and ``xtce-1.3.xsd``. Everything
said here of them is in this document's own words.

The categories
==============

i. **Same meaning.** A rename or a rearrangement with the same effect,
   a corrected spelling, documentation that only explains what was
   already so, or something the newer version adds that an older
   document can't contain and whose absence means what the older
   version meant. Where the older version can hold something purely
   descriptive the newer can't, such as a name or a description, the
   entry says so (*descriptive*): such items are dropped when read,
   with a note.
ii. **Different meaning, with a 1.3 equivalent.** The older version
    means something else, and 1.3 can say the same thing another way,
    such as a value spelt differently or an older default written out.
    The entry gives the 1.3 form.
iii. **Open point.** The older version is undefined, incomplete,
     ambiguous or contradictory here, or it isn't clear whether the two
     versions mean the same. The entry says what is unclear, the
     readings, and which is recommended. Each becomes a
     ``--resolve-open`` point, refusing by default, once decided;
     where an existing issue covers the same point, its readings are
     reused.
iv. **Kept in the model.** The older version can say something that
    changes decoded or encoded values and 1.3 can't say at all. tcs-xtce
    keeps it in what it reads, rather than dropping it.

Two kinds of change are counted as the same meaning throughout. Where
a whole-number type narrows, such as an unbounded integer becoming a
64-bit one, an older value outside the newer range is refused when
read, never changed. Where a decimal becomes a double, the value is
held to double precision, as tcs-xtce holds every such value already.

Each entry is named by the step and a number, such as ``1112-097`` or
``1213-073``, which stay the same as long as the schemas do.

From XTCE 1.1 to 1.2
====================

Kept in the model: 1.3 cannot say it (category iv), 1.1-1.2
-----------------------------------------------------------

None.

Open points (category iii), 1.1-1.2
-----------------------------------

1. .. _v1112-002:

   **1112-002** ``SpaceSystem/@name`` (in ``SpaceSystemType``), and 44 other
   places; 1.1 line 2755, 1.2 line 5003.

   Names change from a 1.1 pattern of letters, digits, underscore and hyphen
   (which also allows an empty name) to 1.2's pattern of one or more characters
   other than '.', '/', ':', brackets and space; every non-empty 1.1 name is
   still valid, an empty one is not.

   Open: 1.1's pattern accepts an empty name, which 1.2 refuses; 1.1 gives no
   meaning to an item whose name is empty, and nothing can refer to it.

   - refuse-empty: refuse an empty name, naming the element

   - accept-unreferenceable: accept the item with an empty name and refuse any
     reference that would need to name it

   Recommended: refuse-empty, the restrictive default: an empty name is almost
   certainly an authoring slip, and accept-unreferenceable can be offered as an
   option.

2. .. _v1112-025:

   **1112-025** ``.../CustomAlgorithm/@priority`` (in
   ``InputOutputTriggerAlgorithmType``); 1.1 line 1566, 1.2 line 2494.

   A CustomAlgorithm's priority narrows from an unbounded integer in 1.1 to a
   32-bit int in 1.2.

   Open: A 1.1 priority outside the 32-bit range is valid there and has no
   1.2/1.3 form; nothing says whether only the relative order of priorities
   matters.

   - refuse-out-of-range: refuse a priority outside 32-bit range

   - keep-wide: hold the priority in a wider integer in the model, keeping its
     order against other algorithms

   Recommended: refuse-out-of-range as the default, since such values are
   implausible in practice, with keep-wide as an option.

3. .. _v1112-026:

   **1112-026** ``.../CustomAlgorithm/@priority`` (in
   ``InputOutputTriggerAlgorithmType``); 1.1 line 1566, 1.2 line 2494.

   1.1 gives an algorithm a priority with no word on which way it orders; 1.2
   adds that, among algorithms triggered by one container, the lowest priority
   is calculated first.

   Open: 1.1 does not say whether a smaller or larger number runs first, and
   1.2's 'lowest priority' itself may mean the smallest number or the least
   important.

   - lowest-number-first: algorithms triggered together run in increasing
     priority number, as 1.2 is commonly read

   - highest-number-first: a larger number is more urgent and runs first

   - unordered: priority is ignored and the order is unspecified

   Recommended: lowest-number-first, since it is 1.2's and 1.3's evident intent
   and 1.1 gives no contrary sign; tcs-xtce does not schedule algorithms today,
   so this affects only a processor built on it.

4. .. _v1112-046:

   **1112-046** ``.../CustomAlgorithm/TriggerSet`` (in ``TriggerSetType``); 1.1
   line 1632, 1.2 line 2614.

   1.1 says a trigger's rate limits firing 'to a 1/rate basis'; 1.2 says it is
   a maximum rate and names container receipt as a trigger too (the container
   trigger already existed in 1.1).

   Open: 1.1's sentence 'a 1/rate basis' can be read two ways, and what 0
   (allowed by nonNegativeInteger) means is unsaid: 1/0 suggests no limit or no
   firing.

   - max-per-second: at most triggerRate evaluations per second, 0 meaning no
     limit, as 1.2 says

   - period-in-seconds: at most one evaluation every triggerRate seconds

   - zero-refused: refuse triggerRate 0 in a 1.1 document

   Recommended: max-per-second, since it agrees with 1.1's default of 1 under
   either reading and is what 1.2 and 1.3 state; tcs-xtce does not run
   triggers, so it bears only on a processor.

5. .. _v1112-049:

   **1112-049** ``.../TriggerSet/@triggerRate`` (in ``TriggerSetType``); 1.1
   line 1657, 1.2 line 2640.

   1.2 documents triggerRate as a maximum rate per second, default once per
   second, 0 meaning no maximum; 1.1 has the same default of 1 but only the
   '1/rate basis' wording.

   Open: 1.1's sentence 'a 1/rate basis' can be read two ways, and what 0
   (allowed by nonNegativeInteger) means is unsaid: 1/0 suggests no limit or no
   firing.

   - max-per-second: at most triggerRate evaluations per second, 0 meaning no
     limit, as 1.2 says

   - period-in-seconds: at most one evaluation every triggerRate seconds

   - zero-refused: refuse triggerRate 0 in a 1.1 document

   Recommended: max-per-second, since it agrees with 1.1's default of 1 under
   either reading and is what 1.2 and 1.3 state; tcs-xtce does not run
   triggers, so it bears only on a processor.

6. .. _v1112-054:

   **1112-054** ``.../TriggerSet/OnParameterUpdateTrigger`` (in
   ``OnParameterUpdateTriggerType``); 1.1 line 1637, 1.2 line 2619.

   1.1 fires an OnParameterUpdateTrigger when the parameter changes; 1.2 fires
   it when an update of the parameter is received.

   Open: 'changes' in 1.1 may mean the parameter's value differs from its last
   one, or simply that a new value arrives; the two differ when a sample
   repeats the same value.

   - on-every-update: run the algorithm on every new value received, as 1.2 and
     1.3 say

   - on-value-change: run it only when the new value differs from the previous
     one

   Recommended: on-every-update, as the element's name and 1.2/1.3 say and 1.1
   shows no intent to compare values; tcs-xtce does not run triggers, so it
   bears only on a processor.

7. .. _v1112-069:

   **1112-069** ``.../MathOperation/Operator``; 1.1 line 2734, 1.2 line 2726.

   1.2 adds many operators; more importantly 1.1's annotation says
   trigonometric operators use degrees, while 1.2 annotates them in radians,
   and 1.1 never states the operand order of '^' and 'y^x' or whether '%' is
   modulo or remainder.

   In 1.3: For trig: multiply the operand by pi/180 before tan, cos, sin
   (ValueOperand 0.017453292519943295 then '\*'), and multiply the result of
   atan, acos, asin by 180/pi; hyperbolic functions take no angle and are
   unchanged.

   Open: The degree-to-radian change is definite and expressible (see equiv).
   Open: 1.1 calls '^' binary without saying which operand is the base, and
   gives 'y^x' no annotation, so its order is unstated; '%' has no annotation
   in 1.1 (contradictory 30 covers the sign question in 1.2/1.3).

   - degrees-for-1.1: read 1.1 trigonometric operators in degrees as 1.1 says

   - radians-everywhere: read them in radians as 1.2/1.3 do

   - power-order-as-1.2: read 1.1 '^' and 'y^x' with 1.2's operand orders
     (x1\*\*x2 and x2\*\*x1)

   - refuse-power-ops: refuse 1.1 '^' and 'y^x' until the user names an order

   Recommended: degrees-for-1.1 (the 1.1 text is explicit), and
   refuse-power-ops by default with power-order-as-1.2 as the option, since 1.1
   never stated the order.

   Related issue: `contradictory 30 <xtce-issues.html#contradictory-30>`__.

8. .. _v1112-071:

   **1112-071** ``.../MathOperation/ThisParameterOperand``, and 2 other places;
   1.1 line 2724, 1.2 line 2721.

   1.1 says ThisParameterOperand is the value of this parameter; 1.2 says it is
   the calibrator's value only and that the raw value needs a
   ParameterInstanceRefOperand.

   Open: Neither version says plainly whether the operand is the raw or the
   calibrated value; 1.1 leaves it open, and 1.2's 'the calibrator's value' is
   circular inside a calibrator.

   - raw: the operand is the value being calibrated (the calibrator's input)

   - calibrated: the operand is the engineering value, as 1.3's Derivation
     wording says

   Recommended: Use tcs-xtce's existing reading of ambiguous 5 for 1.1 too,
   since 1.1 adds no information that would separate the versions.

   Related issue: `ambiguous 5 <xtce-issues.html#ambiguous-5>`__.

9. .. _v1112-072:

   **1112-072** ``.../MathOperation/ThisParameterOperand``; 1.1 line 2724, 1.2
   line 2721.

   ThisParameterOperand has no declared type in 1.1 (any content allowed) and
   is a fixed empty string in 1.2; 1.2 also says it is the calibrator's value
   only, where 1.1 says only 'the value of this parameter'.

   Open: 1.1 gives no meaning to content inside the element, and does not say
   whether the value meant is raw or calibrated (in a calibrator the raw is the
   only sensible input; in an algorithm either could be meant).

   - refuse-content: refuse a 1.1 ThisParameterOperand with content

   - ignore-content: accept it and ignore the content with a warning

   - value-as-ambiguous-5: give the operand the value tcs-xtce's reading of
     ambiguous 5 gives

   Recommended: refuse-content by default (ignore-content as an option), and
   read the value by the existing ambiguous 5 reading, since 1.1 is no more
   specific than 1.2/1.3.

   Related issue: `ambiguous 5 <xtce-issues.html#ambiguous-5>`__.

10. .. _v1112-094:

    **1112-094** ``.../ErrorDetectCorrect/CRC`` (in ``CRCType``); 1.1 line
    2525, 1.2 line 4547.

    1.1 gives a CRC polynomial as terms with 0/1 coefficients and integer
    exponents; 1.2 gives it as a truncated hex value with width, and adds an
    initial remainder, final XOR and reflection options.

    Open: The polynomial maps cleanly (hex of the terms below the highest
    exponent, width the highest exponent), but 1.1 says nothing about initial
    remainder, final XOR or reflection, which real CRCs vary in.

    - plain-crc: zero initial remainder, no final XOR, no reflection, as 1.2
      means by their absence

    - refuse: reject a 1.1 CRC since its full algorithm is unstated

    Recommended: Offer plain-crc (the editor's 11-crc-polynomial conversion
    already assumes it), with refuse as the restrictive default under the
    project's rule, and let the user choose.

    Related issue: `contradictory 59 <xtce-issues.html#contradictory-59>`__.

11. .. _v1112-097:

    **1112-097** ``.../CRC/@reflectData`` (in ``CRCType``); 1.2 line 3747.

    1.2 adds reflectData with default false; a 1.1 CRC had no way to say, so
    the new default now decides it.

    Open: 1.1 gives a CRC only a polynomial; it never says the initial
    remainder, final XOR, reflection of data or remainder, or width, all needed
    to compute a CRC. 1.2 adds them with defaults (no reflection; init and
    final XOR absent).

    - refuse-1.1-crc: refuse a 1.1 CRC until the user states its parameters

    - as-1.2-defaults: read it with 1.2's defaults (no reflection, zero init
      remainder, no final XOR, width from the highest exponent)

    - answers: take each missing parameter from a user-supplied answers file,
      defaulting to refusal

    Recommended: answers with refusal as the default: common CRCs (e.g.
    CRC-16-CCITT, CRC-32) differ exactly in these parameters, so guessing
    silently can give wrong checks.

    Related issue: `undefined 63 <xtce-issues.html#undefined-63>`__.

12. .. _v1112-098:

    **1112-098** ``.../CRC/@reflectRemainder`` (in ``CRCType``); 1.2 line 3748.

    1.2 adds reflectRemainder with default false; a 1.1 CRC never said.

    Open: 1.1 gives a CRC only a polynomial; it never says the initial
    remainder, final XOR, reflection of data or remainder, or width, all needed
    to compute a CRC. 1.2 adds them with defaults (no reflection; init and
    final XOR absent).

    - refuse-1.1-crc: refuse a 1.1 CRC until the user states its parameters

    - as-1.2-defaults: read it with 1.2's defaults (no reflection, zero init
      remainder, no final XOR, width from the highest exponent)

    - answers: take each missing parameter from a user-supplied answers file,
      defaulting to refusal

    Recommended: answers with refusal as the default: common CRCs (e.g.
    CRC-16-CCITT, CRC-32) differ exactly in these parameters, so guessing
    silently can give wrong checks.

    Related issue: `undefined 63 <xtce-issues.html#undefined-63>`__.

13. .. _v1112-100:

    **1112-100** ``.../ErrorDetectCorrect/CRC`` (in ``CRCType``); 1.1 line
    2525, 1.2 line 4547.

    CRC content gains optional InitRemainder and FinalXOR after the polynomial
    (and the polynomial's form changes, see 1112-103).

    Open: 1.1 gives a CRC only a polynomial; it never says the initial
    remainder, final XOR, reflection of data or remainder, or width, all needed
    to compute a CRC. 1.2 adds them with defaults (no reflection; init and
    final XOR absent).

    - refuse-1.1-crc: refuse a 1.1 CRC until the user states its parameters

    - as-1.2-defaults: read it with 1.2's defaults (no reflection, zero init
      remainder, no final XOR, width from the highest exponent)

    - answers: take each missing parameter from a user-supplied answers file,
      defaulting to refusal

    Recommended: answers with refusal as the default: common CRCs (e.g.
    CRC-16-CCITT, CRC-32) differ exactly in these parameters, so guessing
    silently can give wrong checks.

    Related issue: `undefined 63 <xtce-issues.html#undefined-63>`__.

14. .. _v1112-101:

    **1112-101** ``.../CRC/FinalXOR`` (in ``CRCType``); 1.2 line 3744.

    FinalXOR added; 1.1 never states a final XOR, and its absence in 1.2 means
    none.

    Open: 1.1 gives a CRC only a polynomial; it never says the initial
    remainder, final XOR, reflection of data or remainder, or width, all needed
    to compute a CRC. 1.2 adds them with defaults (no reflection; init and
    final XOR absent).

    - refuse-1.1-crc: refuse a 1.1 CRC until the user states its parameters

    - as-1.2-defaults: read it with 1.2's defaults (no reflection, zero init
      remainder, no final XOR, width from the highest exponent)

    - answers: take each missing parameter from a user-supplied answers file,
      defaulting to refusal

    Recommended: answers with refusal as the default: common CRCs (e.g.
    CRC-16-CCITT, CRC-32) differ exactly in these parameters, so guessing
    silently can give wrong checks.

    Related issue: `undefined 63 <xtce-issues.html#undefined-63>`__.

15. .. _v1112-102:

    **1112-102** ``.../CRC/InitRemainder`` (in ``CRCType``); 1.2 line 3743.

    InitRemainder added; 1.1 never states an initial remainder, and its absence
    in 1.2 means none.

    Open: 1.1 gives a CRC only a polynomial; it never says the initial
    remainder, final XOR, reflection of data or remainder, or width, all needed
    to compute a CRC. 1.2 adds them with defaults (no reflection; init and
    final XOR absent).

    - refuse-1.1-crc: refuse a 1.1 CRC until the user states its parameters

    - as-1.2-defaults: read it with 1.2's defaults (no reflection, zero init
      remainder, no final XOR, width from the highest exponent)

    - answers: take each missing parameter from a user-supplied answers file,
      defaulting to refusal

    Recommended: answers with refusal as the default: common CRCs (e.g.
    CRC-16-CCITT, CRC-32) differ exactly in these parameters, so guessing
    silently can give wrong checks.

    Related issue: `ambiguous 21 <xtce-issues.html#ambiguous-21>`__.

16. .. _v1112-121:

    **1112-121** ``.../Condition/Value``; 1.1 line 2389, 1.2 line 4375.

    1.2 adds that a Condition's Value is written in the XML lexical form of its
    type, must not exceed the type's characteristics, and is calibrated unless
    overridden; 1.1 only said it has the comparison parameter's type.

    Open: A 1.1 document may hold a value outside its type's characteristics,
    which 1.1 accepts silently (such a comparison can never be true) and
    1.2/1.3 call a validation error.

    - refuse: reject the value as 1.3 does

    - compare-as-given: accept it and compare, so the condition never matches

    Recommended: refuse by default (the restrictive choice), with
    compare-as-given as the relaxing option, since 1.1 nowhere says such a
    value is meaningful.

17. .. _v1112-127:

    **1112-127** ``.../Comparison/@value`` (in ``ComparisonType``); 1.1 line
    2404, 1.2 line 4421.

    1.2 adds that a Comparison's value is written in its type's XML lexical
    form and must lie within the type's ValidRange; 1.1 states neither.

    Open: A 1.1 comparison value outside the ValidRange was allowed and 1.3
    forbids it; also whether that range is raw or calibrated is itself open.

    - refuse: reject the value as 1.3 does

    - compare-as-given: accept it and compare against the decoded value

    Recommended: refuse by default, with compare-as-given as an option,
    following the reading tcs-xtce already uses for contradictory 35 to decide
    raw or calibrated.

    Related issue: `contradictory 35 <xtce-issues.html#contradictory-35>`__.

18. .. _v1112-137:

    **1112-137** ``.../LinearAdjustment/@slope`` (in ``LinearAdjustmentType``),
    and 1 other places; 1.1 line 2623, 1.2 line 5733.

    LinearAdjustment slope defaults to 0 in 1.1, has no default in 1.2, and
    defaults to 1 in 1.3; an absent 1.1 slope therefore means the size ignores
    the parameter entirely.

    In 1.3: Literal 1.1 meaning in 1.3: write slope="0" explicitly.

    Open: Taken literally, 1.1's default makes a DynamicValue with a
    LinearAdjustment and no slope a constant (the intercept), which defeats the
    point of a dynamic value; the author more likely expected the identity, as
    1.3 later made the default.

    - literal-zero: absent slope is 0, as the 1.1 schema says

    - identity: absent slope is 1, as 1.3's default

    - refuse-absent: refuse a 1.1 LinearAdjustment without an explicit slope

    Recommended: refuse-absent by default, naming the options literal-zero and
    identity, since the two plausible readings give very different sizes.

19. .. _v1112-148:

    **1112-148** ``.../FloatDataEncoding/@sizeInBits=128`` (in
    ``FloatDataEncodingType``); 1.1 line 2230, 1.2 line 3833.

    1.2 says 128-bit floats are valid only for IEEE754\_1985 and IEEE754; 1.1
    allows MILSTD\_1750A at 128 bits with no layout for it.

    Open: A 1.1 MILSTD\_1750A value of 128 bits has no layout in any document.

    - refuse: reject the pair, as 1.2 and 1.3 do

    Recommended: refuse, the only reading, as tcs-xtce does for other
    format/size pairs without a layout under contradictory 6.

    Related issue: `contradictory 6 <xtce-issues.html#contradictory-6>`__.

20. .. _v1112-150:

    **1112-150** ``.../FloatDataEncoding/@sizeInBits=64`` (in
    ``FloatDataEncodingType``); 1.1 line 2230, 1.2 line 3833.

    1.2 says 64-bit floats are valid only for IEEE754\_1985, IEEE754, DEC and
    IBM; 1.1 allows MILSTD\_1750A at 64 bits, though that standard's extended
    format is 48 bits.

    Open: A 1.1 MILSTD\_1750A value of 64 bits may be the 48-bit extended
    format held in 64 bits (placement unsaid) or simply invalid.

    - refuse: reject the pair, as 1.2 and 1.3 do

    - extended-in-64: decode the 48-bit 1750A extended format from a stated
      part of the 64 bits

    Recommended: refuse, since nothing says where the 48 bits lie; offer
    extended-in-64 only if a real document needs it.

    Related issue: `contradictory 6 <xtce-issues.html#contradictory-6>`__.

21. .. _v1112-179:

    **1112-179** ``.../SplineCalibrator/@extrapolate`` (in
    ``SplineCalibratorType``); 1.1 line 1590, 1.2 line 2775.

    1.2 documents that extrapolate extends the closest end segment beyond the
    points; 1.1 has the same attribute and default (false) without any
    description.

    Open: How extrapolation extends at each end, and what a value outside the
    points is without it, is unsaid in 1.1 and only partly said in 1.2/1.3.

    - extend-end-segment: continue the nearest segment's line at both ends

    - refuse-outside: without extrapolate, a raw value outside the points has
      no calibrated value

    Recommended: Use tcs-xtce's existing reading of incomplete 8 for 1.1 too,
    since 1.1 says nothing different.

    Related issue: `incomplete 8 <xtce-issues.html#incomplete-8>`__.

22. .. _v1112-181:

    **1112-181** ``.../SplineCalibrator/@order`` (in ``SplineCalibratorType``);
    1.1 line 1589, 1.2 line 2770.

    1.2 documents a spline's order (0 flat, 1 linear, 2 quadratic needing 3
    points); 1.1 leaves it unannotated and its positiveInteger type excludes
    order 0.

    Open: What an order above 1 computes between the points is unsaid in 1.1
    and only loosely said in 1.2/1.3; order 1 is clear.

    - interpolating-polynomial: order n fits a polynomial through n+1
      neighboring points

    - least-squares-fit: order n is a least-squares fit over the points

    - piecewise-spline: order n is a true spline of that degree

    Recommended: Use tcs-xtce's existing reading of ambiguous 6 for 1.1, since
    1.1 gives no description that differs from 1.2's.

    Related issue: `ambiguous 6 <xtce-issues.html#ambiguous-6>`__.

23. .. _v1112-187:

    **1112-187** ``.../SplinePoint/@order`` (in ``SplinePointType``); 1.1 line
    2941, 1.2 line 5240.

    1.2 documents a spline point's own order and that order 0 holds the point's
    value up to the next point; 1.1 leaves it unannotated and cannot hold order
    0.

    Open: Which segments a point's own order governs, and what orders above 1
    compute, are unsaid in 1.1 and in 1.2/1.3.

    - interpolating-polynomial: order n fits a polynomial through n+1
      neighboring points

    - least-squares-fit: order n is a least-squares fit over the points

    - piecewise-spline: order n is a true spline of that degree

    Recommended: Use tcs-xtce's existing reading of ambiguous 6 for 1.1, since
    1.1 gives no description that differs from 1.2's.

    Related issue: `ambiguous 6 <xtce-issues.html#ambiguous-6>`__.

24. .. _v1112-200:

    **1112-200** ``.../StringDataEncoding/@encoding`` (in
    ``StringDataEncodingType``), and 1 other places; 1.1 line 2271, 1.2 line
    4109.

    String encoding adds US-ASCII, ISO-8859-1, Windows-1252 and the endian UTF
    variants; 1.2 also says UTF-16 must carry a byte order mark, which 1.1
    never says.

    Open: In 1.1, whether a UTF-16 string carries a byte order mark, and which
    byte order applies without one (1.1's ByteOrderList could also be present),
    is unstated.

    - bom-required: read 1.1 UTF-16 as 1.2 does, a mark required

    - unicode-scheme: a mark is optional; without one, big-endian (the Unicode
      default for the UTF-16 scheme)

    - byte-order-list: no mark; the encoding's ByteOrderList (or its default,
      most significant byte first) decides

    Recommended: unicode-scheme, since 1.1 named the Unicode scheme without
    narrowing it; offer the others as options.

    Related issue: `contradictory 1 <xtce-issues.html#contradictory-1>`__.

25. .. _v1112-202:

    **1112-202** ``.../StringDataEncoding/@encoding=UTF-16`` (in
    ``StringDataEncodingType``), and 1 other places; 1.1 line 2271, 1.2 line
    4109.

    1.2 says UTF-16 data must start with a byte order mark giving its
    endianness; 1.1 said nothing on a mark or on UTF-16 byte order.

    Open: 1.1 allows encoding UTF-16 with no byteOrder attribute and no word on
    a byte order mark, so whether 1.1 UTF-16 data carries a mark, and which
    byte order it has without one, is undefined.

    - refuse: refuse a 1.1 UTF-16 string encoding, naming the option that
      allows one

    - mark-required: read and write a byte order mark as 1.2 and 1.3 require,
      refusing data without one

    - mark-or-big-endian: honor a mark when present, otherwise take big-endian
      (the RFC 2781 rule), and write big-endian without a mark

    Recommended: mark-required as the offered reading, with refuse as the
    default per the restrictive-default rule: 1.2 kept the same enumeration
    value and only spelled out what it requires, so it most likely states 1.1's
    intent.

26. .. _v1112-226:

    **1112-226** ``.../MemberList/Member`` (in ``MemberType``); 1.1 line 1891,
    1.2 line 3539.

    1.1 says a member may reference any data type; 1.2 says a reference to an
    array type is not supported.

    Open: 1.1 lets a member reference any type, arrays included; 1.2 and 1.3
    annotations say array member types are not supported while their schemas
    still allow them and the Element Description says they are allowed.

    - refuse: refuse an aggregate member whose type is an array

    - allow-array-members: accept array member types and decode them as an
      array in place

    Recommended: Use whatever tcs-xtce already does for contradictory 77, since
    a 1.1 document is at least as entitled to array members as a 1.3 one (1.1
    plainly allowed them).

    Related issue: `contradictory 77 <xtce-issues.html#contradictory-77>`__.

27. .. _v1112-268:

    **1112-268** ``.../Condition/Value``; 1.1 line 2389, 1.2 line 1395.

    1.1 said only that a condition's value has the comparison parameter's type;
    1.2 lists the lexical form per type (xs:integer for integers), says
    out-of-range values are invalid and that values are calibrated.

    Open: 1.1 gives no lexical form for a condition's Value beyond 'the same
    type as the parameter', so whether 0x/0o/0b integers (allowed in 1.1
    comparisons) or values beyond the type's range are allowed is unsaid; 1.2
    says xs:integer and invalid if out of range.

    - decimal-only: accept only the 1.3 lexical forms and refuse out-of-range
      values

    - accept-radix-prefix: also accept 0x/0o/0b integers as 1.1's comparison
      text describes

    - truncate: cut an out-of-range integer to the parameter's bit size as
      1.1's comparison text says

    Recommended: Reuse the readings tcs-xtce has for contradictory 46 (radix
    prefixes) and contradictory 11 (truncation vs refusal), applied to 1.1
    documents with the same defaults.

    Related issue: `contradictory 46 <xtce-issues.html#contradictory-46>`__.

28. .. _v1112-278:

    **1112-278** ``.../Comparison/@value`` (in ``ArgumentComparisonType``); 1.1
    line 2404, 1.2 line 1352.

    1.2 says a comparison's value uses xs:integer etc. and that out-of-range
    values are invalid, where 1.1 (and 1.2's ComparisonType) allowed 0x/0o/0b
    prefixes and truncation to the parameter's bit size.

    Open: 1.1 says a comparison's numeric value may carry a 0x/0o/0b prefix and
    is truncated to the parameter's bit size; the 1.2 argument comparison says
    xs:integer and out-of-range is invalid, while calling itself identical to
    ComparisonType, which keeps the 1.1 text.

    - decimal-only: accept only base-10 integers and refuse values beyond the
      type's range

    - accept-radix-prefix: accept 0x/0o/0b integers as 1.1 states

    - truncate: keep only the low bits that fit the parameter's size, as 1.1
      states

    Recommended: For a 1.1 document, offer accept-radix-prefix and truncate as
    the readings that match 1.1's plain text, keeping tcs-xtce's existing
    defaults for contradictory 46 and contradictory 11.

    Related issue: `contradictory 46 <xtce-issues.html#contradictory-46>`__.

29. .. _v1112-307:

    **1112-307** ``.../EnumeratedArgumentType/EnumerationList`` (in
    ``EnumerationListType``), and 1 other places; 1.1 line 2019, 1.2 line 3327.

    1.2 says an enumeration list may not repeat a value; 1.1 placed no such
    limit, so a 1.1 list could map one raw value to two labels.

    Open: 1.1 does not forbid two enumeration entries with the same value, and
    does not say which label decoding yields if one occurs; 1.2 and 1.3 forbid
    duplicated values.

    - refuse: refuse a 1.1 enumeration list that repeats a value, naming the
      option that relaxes it

    - first-label: accept it, decode to the first entry's label, and encode
      either label to that value

    Recommended: refuse as the default, since 1.2 most likely spelled out an
    intent 1.1 already had, with first-label as the offered reading.

30. .. _v1112-319:

    **1112-319** ``.../ArgumentTypeSet/FloatArgumentType`` (in
    ``FloatArgumentType``), and 1 other places; 1.1 line 918, 1.2 line 1664.

    FloatArgumentType loses ValidRange (keeping ValidRangeSet) and its UnitSet
    becomes optional.

    Open: 1.1 argument types have a ValidRange (from the data type) and a
    ValidRangeSet said to bound values further inside it, i.e. a value must lie
    in both; 1.2/1.3 have only the ValidRangeSet, whose ranges are
    alternatives, so moving the ValidRange into the set (as the editor's
    converter does) turns an intersection into a union. The two may also apply
    to different forms (raw vs calibrated).

    - intersect: valid only where both hold; when both apply to the same form,
      replace the set with each set range clipped to the ValidRange, otherwise
      keep both checks in the model

    - union: add the ValidRange to the set as another alternative (the
      converter's current choice)

    - refuse-both: refuse a 1.1 argument type that has both

    Recommended: intersect, which follows 1.1's own annotation; union
    contradicts it.

    Related issue: `contradictory 81 <xtce-issues.html#contradictory-81>`__.

31. .. _v1112-323:

    **1112-323** ``.../FloatArgumentType/ToString`` (in ``ToStringType``); 1.1
    line 2095, 1.2 line 3378.

    ToString's content shrinks from 1.1's optional descriptions plus either
    enumerations or a NumberFormat to a required NumberFormat only.

    Open: 1.1's ToString can map numbers or ranges to display strings
    (ValueEnumeration, RangeEnumeration); 1.2 and 1.3 keep only NumberFormat.
    This affects only how a value is shown, not decoding, encoding or checks.
    1.1's RangeEnumeration is a FloatRangeType, which has no place for the
    string it is said to map to, so it is also incomplete.

    - warn-and-drop: accept and drop the mappings with a warning

    - refuse: refuse a 1.1 ToString holding enumerations

    - keep-in-model: keep ValueEnumeration mappings in the model for display;
      refuse RangeEnumeration, which has no label

    Recommended: warn-and-drop as the default would hide data; refuse by
    default with warn-and-drop as an option, since nothing in 1.3 can carry the
    mappings and they never change values.

32. .. _v1112-351:

    **1112-351** ``.../ToString/RangeEnumeration`` (in ``ToStringType``); 1.1
    line 2778.

    ToString's RangeEnumeration has no 1.2 place, and in 1.1 it has no field
    for the string it maps to.

    Open: 1.1's ToString can map numbers or ranges to display strings
    (ValueEnumeration, RangeEnumeration); 1.2 and 1.3 keep only NumberFormat.
    This affects only how a value is shown, not decoding, encoding or checks.
    1.1's RangeEnumeration is a FloatRangeType, which has no place for the
    string it is said to map to, so it is also incomplete.

    - warn-and-drop: accept and drop the mappings with a warning

    - refuse: refuse a 1.1 ToString holding enumerations

    - keep-in-model: keep ValueEnumeration mappings in the model for display;
      refuse RangeEnumeration, which has no label

    Recommended: warn-and-drop as the default would hide data; refuse by
    default with warn-and-drop as an option, since nothing in 1.3 can carry the
    mappings and they never change values.

33. .. _v1112-352:

    **1112-352** ``.../ToString/ValueEnumeration`` (in ``ToStringType``); 1.1
    line 2773.

    ToString's ValueEnumeration (number to display string) has no 1.2 or 1.3
    place.

    Open: 1.1's ToString can map numbers or ranges to display strings
    (ValueEnumeration, RangeEnumeration); 1.2 and 1.3 keep only NumberFormat.
    This affects only how a value is shown, not decoding, encoding or checks.
    1.1's RangeEnumeration is a FloatRangeType, which has no place for the
    string it is said to map to, so it is also incomplete.

    - warn-and-drop: accept and drop the mappings with a warning

    - refuse: refuse a 1.1 ToString holding enumerations

    - keep-in-model: keep ValueEnumeration mappings in the model for display;
      refuse RangeEnumeration, which has no label

    Recommended: warn-and-drop as the default would hide data; refuse by
    default with warn-and-drop as an option, since nothing in 1.3 can carry the
    mappings and they never change values.

34. .. _v1112-353:

    **1112-353** ``.../FloatArgumentType/ValidRange`` (in
    ``FloatArgumentType``); 1.1 line 2042.

    FloatArgumentType's own ValidRange is removed in 1.2; only the
    ValidRangeSet remains.

    Open: 1.1 argument types have a ValidRange (from the data type) and a
    ValidRangeSet said to bound values further inside it, i.e. a value must lie
    in both; 1.2/1.3 have only the ValidRangeSet, whose ranges are
    alternatives, so moving the ValidRange into the set (as the editor's
    converter does) turns an intersection into a union. The two may also apply
    to different forms (raw vs calibrated).

    - intersect: valid only where both hold; when both apply to the same form,
      replace the set with each set range clipped to the ValidRange, otherwise
      keep both checks in the model

    - union: add the ValidRange to the set as another alternative (the
      converter's current choice)

    - refuse-both: refuse a 1.1 argument type that has both

    Recommended: intersect, which follows 1.1's own annotation; union
    contradicts it.

    Related issue: `contradictory 81 <xtce-issues.html#contradictory-81>`__.

35. .. _v1112-367:

    **1112-367** ``.../IntegerArgumentType/ValidRange`` (in
    ``IntegerArgumentType``); 1.1 line 2072.

    IntegerArgumentType's own ValidRange is removed in 1.2; only the
    ValidRangeSet remains.

    Open: 1.1 argument types have a ValidRange (from the data type) and a
    ValidRangeSet said to bound values further inside it, i.e. a value must lie
    in both; 1.2/1.3 have only the ValidRangeSet, whose ranges are
    alternatives, so moving the ValidRange into the set (as the editor's
    converter does) turns an intersection into a union. The two may also apply
    to different forms (raw vs calibrated).

    - intersect: valid only where both hold; when both apply to the same form,
      replace the set with each set range clipped to the ValidRange, otherwise
      keep both checks in the model

    - union: add the ValidRange to the set as another alternative (the
      converter's current choice)

    - refuse-both: refuse a 1.1 argument type that has both

    Recommended: intersect, which follows 1.1's own annotation; union
    contradicts it.

    Related issue: `contradictory 81 <xtce-issues.html#contradictory-81>`__.

36. .. _v1112-387:

    **1112-387** ``.../BaseContainer/RestrictionCriteria`` (in
    ``RestrictionCriteriaType``), and 1 other places; 1.1 line 332, 1.2 line
    410.

    1.2 restates RestrictionCriteria as conditions for the extension and
    defines a NextContainer graph as true when all its containers can be
    instantiated; 1.1 only lists a graph of containers as a possible condition.

    Open: Whether a 1.1 RestrictionCriteria NextContainer means the same as
    1.2's 'graph true when all containers instantiable', since 1.1 gives no
    rule.

    - same-as-newer: apply tcs-xtce's contradictory 18 reading to 1.1 documents
      unchanged

    - reject: refuse NextContainer in a 1.1 document

    Recommended: same-as-newer, because 1.1 says nothing that differs and
    contradictory 18 already offers the choices.

    Related issue: `contradictory 18 <xtce-issues.html#contradictory-18>`__.

37. .. _v1112-397:

    **1112-397** ``.../ArrayParameterRefEntry/@lastEntryForThisArrayInstance``
    (in ``ArrayParameterRefEntryType``); 1.1 line 572.

    lastEntryForThisArrayInstance on an array entry is dropped in 1.2; 1.1
    gives it a default of false and no meaning.

    Open: Nothing in 1.1 says what the flag does when true, so it is unknown
    whether dropping it changes how the entry encodes.

    - refuse: refuse a 1.1 document with the attribute set to true, naming the
      option that relaxes it

    - ignore: read true like false, the entry being an ordinary whole-array
      entry

    - split-array: treat true as closing an array spread over several entries
      and keep that in the model

    Recommended: refuse, since no reading has support in any version's text and
    false (the default) needs no handling.

    Related issue: `undefined 68 <xtce-issues.html#undefined-68>`__.

38. .. _v1112-406:

    **1112-406** ``.../ArrayParameterRefEntry/LocationInContainerInBits`` (in
    ``LocationInContainerInBitsType``), and 16 other places; 1.1 line 361, 1.2
    line 640.

    1.2 says a container's bit 0 counts the space of inherited (base) entries
    and an included container is placed relative to its referrer; 1.1 says only
    that an entry with no location follows the previous one and that absolute
    locations are from the enclosing container's start or end.

    Open: Whether in 1.1 a derived container's containerStart counts from the
    start of the base's entries (1.2) or from where the derived container's own
    entries begin.

    - from-base-start: count containerStart from bit 0 of the whole container
      including inherited entries, as 1.2

    - from-own-entries: count from the end of the inherited entries

    - reject: refuse containerStart in a 1.1 derived container

    Recommended: from-base-start, since 1.1 also inherits the parent's sequence
    into the child and measures absolute locations from the enclosing
    container's start.

    Related issue: `undefined 1 <xtce-issues.html#undefined-1>`__.

39. .. _v1112-412:

    **1112-412** ``.../Offset/@offsetSizeInBits`` (in ``IntegerValueType``),
    and 1 other places; 1.1 line 2930.

    RepeatEntry's Offset loses 1.1's offsetSizeInBits (default 1), which 1.1
    never explains; in 1.2 the offset is in bits.

    Open: 1.1 does not say what offsetSizeInBits measures; the name suggests
    the offset counts units of that many bits, but it could also be the size of
    a field.

    - refuse-non-default: accept the default 1 (offset in bits, as 1.2) and
      refuse any other value

    - unit-multiplier: multiply the offset by offsetSizeInBits (a FixedValue
      scaled; a DynamicValue given a LinearAdjustment slope)

    - ignore: drop the attribute and read the offset in bits

    Recommended: refuse-non-default, because 1 matches 1.2 exactly and any
    other value rests on a guess at undocumented meaning.

    Related issue: `contradictory 16 <xtce-issues.html#contradictory-16>`__.

40. .. _v1112-453:

    **1112-453** ``.../MetaCommandSet/MetaCommand`` (in ``MetaCommandType``);
    1.1 line 142, 1.2 line 1931.

    1.2 makes a MetaCommand's CommandContainer private (not usable in an entry
    list or as a base except through BaseMetaCommand); 1.1 says nothing, so a
    1.1 document may refer to one.

    Open: Whether a 1.1 document may use a MetaCommand's CommandContainer in
    another container's entry list or as a base without BaseMetaCommand, since
    1.1 does not forbid it.

    - reject: refuse such a reference, as 1.2 and 1.3's schema text

    - allow: accept it as the Element Description's 'bad form' reading does

    Recommended: reject by default with tcs-xtce's existing contradictory 23
    option to allow, applied to 1.1 the same way.

    Related issue: `contradictory 23 <xtce-issues.html#contradictory-23>`__.

41. .. _v1112-465:

    **1112-465** ``.../ArgumentAssignmentList/ArgumentAssignment`` (in
    ``ArgumentAssignmentType``); 1.1 line 962, 1.2 line 1309.

    1.2 says an assignment gives a calibrated (engineering) value; 1.1 does not
    say whether argumentValue is raw or engineering.

    Open: Whether a 1.1 argumentValue is a raw or a calibrated (engineering)
    value.

    - engineering: treat it as the calibrated value, as 1.2

    - raw: treat it as the raw value

    - reject: refuse an assignment to an argument whose type calibrates

    Recommended: engineering, since arguments are supplied as engineering
    values and 1.2 only states what was meant.

42. .. _v1112-469:

    **1112-469** ``.../ArgumentAssignment/@argumentValue`` (in
    ``ArgumentAssignmentType``); 1.1 line 965, 1.2 line 1325.

    1.2 fixes the text form of argumentValue per type (xs:integer, xs:double,
    xs:boolean, enumeration label, xs:duration, xs:dateTime, hex) and requires
    it within ValidRange; 1.1 gives no form.

    Open: What text form a 1.1 argumentValue takes for each type, since 1.1
    gives none.

    - xs-forms: read it with 1.2's per-type XML Schema forms and the existing
      readings of contradictory 10 and ambiguous 8

    - reject: refuse values whose form 1.2 would not accept

    Recommended: xs-forms, as 1.1 states no other form, with the existing
    issues' options deciding enumeration numbers and boolean names.

    Related issue: `contradictory 10 <xtce-issues.html#contradictory-10>`__,
    `ambiguous 8 <xtce-issues.html#ambiguous-8>`__, `undefined 17
    <xtce-issues.html#undefined-17>`__.

43. .. _v1112-495:

    **1112-495** ``.../FixedValueEntry/@binaryValue`` (in
    ``ArgumentFixedValueEntryType``); 1.1 line 1267, 1.2 line 307.

    1.2 says binaryValue is in network byte order and excess most-significant
    bits are dropped; 1.1 says nothing about how binaryValue fills sizeInBits.

    Open: How a 1.1 binaryValue longer or shorter than sizeInBits fills the
    field, and in which byte order, since 1.1 says nothing.

    - same-as-newer: network byte order, drop excess most-significant bits,
      then the existing undefined 10 and ambiguous 3 readings

    - reject: refuse a binaryValue whose bit length differs from sizeInBits

    Recommended: same-as-newer, since 1.1 gives no other rule and the existing
    issues already make the remaining choices.

    Related issue: `undefined 10 <xtce-issues.html#undefined-10>`__, `ambiguous
    3 <xtce-issues.html#ambiguous-3>`__.

44. .. _v1112-497:

    **1112-497** ``.../FixedValueEntry/@sizeInBits`` (in
    ``ArgumentFixedValueEntryType``); 1.1 line 1268, 1.2 line 312.

    FixedValueEntry's sizeInBits goes from optional to required; 1.1 does not
    say what size an entry without it has.

    Open: A 1.1 fixed value without sizeInBits has no stated size.

    - whole-octets: size is four bits per hexadecimal digit of binaryValue,
      written out explicitly

    - refuse: refuse the entry, naming the option that accepts whole-octets

    Recommended: refuse by default with whole-octets as the option, since it is
    the obvious reading but no version states it.

    Related issue: `ambiguous 3 <xtce-issues.html#ambiguous-3>`__.

45. .. _v1112-498:

    **1112-498** ``.../FixedValueEntry/@sizeInBits`` (in
    ``ArgumentFixedValueEntryType``); 1.1 line 1268, 1.2 line 312.

    sizeInBits changes from any XML integer to a long of at least 1; 1.1 allows
    0 and negative sizes without saying what they mean.

    Open: A 1.1 sizeInBits of 0 or less has no defined meaning.

    - refuse: refuse sizes below 1

    - zero-empty: read 0 as an entry that occupies no bits, refuse negatives

    Recommended: refuse, since a fixed value of no bits contributes nothing and
    negatives are meaningless.

46. .. _v1112-506:

    **1112-506** ``.../MetaCommand/ContextSignificanceList`` (in
    ``ContextSignificanceListType``); 1.1 line 1047, 1.2 line 2010.

    1.2 says ContextSignificanceList is ordered, the first true context wins
    and overrides DefaultSignificance; 1.1 does not say how several matching
    contexts or the default combine.

    Open: How 1.1 resolves several ContextSignificance entries that match, and
    their relation to DefaultSignificance, since 1.1 gives no order.

    - first-match: the first matching context wins and overrides the default,
      as 1.2

    - reject: refuse when more than one context can match at once

    Recommended: first-match, since list order is the only order 1.1 offers and
    1.2 states it.

47. .. _v1112-513:

    **1112-513** ``.../Significance/@consequenceLevel`` (in
    ``SignificanceType``); 1.1 line 1408, 1.2 line 2062.

    The consequence levels change wholesale from
    none/watch/warning/distress/critical/severe to
    normal/vital/critical/forbidden/user1/user2.

    Open: 1.1 gives its levels no meaning beyond mirroring alarm levels, and
    only critical shares a name, so it is unclear which 1.2 level each 1.1
    level is.

    - refuse: refuse every 1.1 level, naming the option

    - map-names: keep critical as critical and none as normal, refuse the rest

    - map-severity: none->normal, watch/warning->normal, distress->vital,
      critical->critical, severe->forbidden

    - keep-1.1: keep the 1.1 level in the model as an extra value 1.3 cannot
      express

    Recommended: map-names by default with map-severity as an option, because
    those two spellings carry over directly and the rest need the user's
    choice.

    Related issue: `contradictory 63 <xtce-issues.html#contradictory-63>`__.

48. .. _v1112-529:

    **1112-529** ``.../ParameterToSet/NewValue``; 1.1 line 1204, 1.2 line 2202.

    1.2 fixes the text form of NewValue per type and requires it within
    ValidRange; 1.1 gives no form.

    Open: What text form a 1.1 NewValue takes for each type, since 1.1 gives
    none.

    - xs-forms: read it with 1.2's per-type XML Schema forms and the existing
      readings of contradictory 10 and ambiguous 8

    - reject: refuse values whose form 1.2 would not accept

    Recommended: xs-forms, as for argumentValue (item 1112-469).

    Related issue: `contradictory 10 <xtce-issues.html#contradictory-10>`__,
    `ambiguous 8 <xtce-issues.html#ambiguous-8>`__, `undefined 17
    <xtce-issues.html#undefined-17>`__.

49. .. _v1112-539:

    **1112-539** ``.../MetaCommand/VerifierSet`` (in ``VerifierSetType``); 1.1
    line 1087, 1.2 line 2020.

    1.1 lets only Complete verifiers add to a base MetaCommand's and has every
    other verifier, Execution included, replace the base's; 1.2 appends
    Execution verifiers too.

    Open: 1.1 clearly has a derived MetaCommand's ExecutionVerifier replace its
    base's, where 1.2 and 1.3 append; 1.1 also says Complete verifiers are
    'added' without saying before or after the base's.

    - base-first-complete: Complete verifiers accrue after the base's, every
      other verifier (Execution included) replaces the base's

    - own-first-complete: as above with the derived ones first

    - reject: refuse a 1.1 derived MetaCommand whose base also has an Execution
      verifier

    Recommended: base-first-complete (an existing verifier-inheritance reading)
    as the 1.1 meaning, but only as a version-dependent default the user
    confirms, since it differs from the 1.3 schema.

    Related issue: `contradictory 66 <xtce-issues.html#contradictory-66>`__.

50. .. _v1112-567:

    **1112-567** ``.../PercentComplete/FixedValue``; 1.1 line 2436, 1.2 line
    4467.

    1.2 documents and restricts the fixed percent complete to 0..100, where
    1.1's fixed value was an unrestricted decimal.

    Open: 1.1 put no range on a fixed percent complete, so a 1.1 value above
    100 or below 0 (or a fraction meant as 0..1) has no stated meaning, and 1.3
    refuses it.

    - reject: refuse a 1.1 fixed percent complete outside 0..100

    - clamp: take values outside 0..100 as the nearest bound

    - accept: keep the value unrestricted

    Recommended: reject, since the element's name says percent and any other
    value has no stated meaning.

51. .. _v1112-568:

    **1112-568** ``.../PercentComplete/FixedValue``; 1.1 line 2436, 1.2 line
    4467.

    PercentComplete's FixedValue goes from any decimal to a double between 0
    and 100.

    Open: 1.1 allows percentages outside 0 to 100 without saying what they
    mean.

    - refuse: refuse values outside 0 to 100

    - clamp: read them as 0 or 100

    Recommended: refuse, since a percentage of completion outside that range
    has no meaning.

52. .. _v1112-585:

    **1112-585** ``.../Parameter/@initialValue`` (in ``ParameterType``); 1.1
    line 2854, 1.2 line 1067.

    Parameter initialValue: 1.1 allows 0b/0o/0x integer prefixes and C-style
    string escapes and forbids array and aggregate values; 1.2 asks for XML
    Schema lexical forms (xs:integer, xs:string, xs:hexBinary and so on), so
    prefixes and escapes lose their 1.1 meaning.

    In 1.3: An integer written in decimal (0x10 as 16) and a string with the
    escaped characters themselves (XML character references where needed).

    Open: 1.1 integer prefixes have a clear meaning (convertible to decimal),
    but 1.1's string escapes end in 'etc.' so which escapes exist is unclear,
    and 1.1 gives no lexical form for binary, boolean or enumeration initial
    values.

    - convert: read 1.1 prefixes as bases and decode the named C escapes,
      writing the value in 1.3 form

    - literal: read the text as 1.3 would, so prefixes are refused and
      backslashes are kept

    - reject: refuse prefixed or escaped 1.1 initial values

    Recommended: convert, decoding only the escapes 1.1 names and refusing
    others under tcs-xtce's undefined 23 reading, since prefixes and the named
    escapes have a stated 1.1 meaning.

    Related issue: `undefined 23 <xtce-issues.html#undefined-23>`__;
    `contradictory 46 <xtce-issues.html#contradictory-46>`__.

53. .. _v1112-592:

    **1112-592** ``.../ParameterProperties/@persistence`` (in
    ``ParameterPropertiesType``); 1.2 line 1043.

    persistence is added with default true, so in 1.3 every 1.1 parameter would
    be persistent across resets though 1.1 says nothing on the matter.

    Open: 1.1 is silent on whether a parameter keeps its value across a reset,
    so applying the new default may change behavior the author expected.

    - persist: apply the 1.3 default true

    - no-persist: read 1.1 parameters as persistence="false"

    - unstated: keep 'unstated' in the model and let the implementation decide

    Recommended: persist, the 1.3 default, reported in the conversion notes,
    since 1.1 left it to the implementation and it does not affect decoding.

54. .. _v1112-593:

    **1112-593** ``.../ParameterProperties/@readOnly`` (in
    ``ParameterPropertiesType``); 1.1 line 648, 1.2 line 1038.

    readOnly: 1.1 says a read-only parameter is constant and not settable; 1.2
    says it is not settable except by its own data source, and only recommends
    readOnly for constant parameters.

    Open: 1.1 equates readOnly with constant; 1.2 lets the data source still
    change a read-only parameter, so a 1.1 read-only telemetered parameter is
    either constant or merely not user-settable.

    - not-settable: read 1.1 readOnly as 1.2 does (only the data source sets
      it)

    - constant: treat a 1.1 read-only parameter as never changing after its
      initial value

    Recommended: not-settable, since a read-only parameter that arrives in
    telemetry cannot be constant.

55. .. _v1112-603:

    **1112-603** ``.../TimeAssociation/@offset`` (in ``TimeAssociationType``);
    1.1 line 666, 1.2 line 1247.

    TimeAssociation's offset changes from an xs:date in 1.1 to a number (of
    seconds by default) in 1.2.

    Open: A calendar date cannot be a relative time offset, so a 1.1 offset has
    no clear meaning.

    - refuse: refuse a 1.1 offset, naming the option

    - date-as-epoch-difference: read the date as a duration from some epoch

    - ignore: drop the offset

    Recommended: refuse, since no reading of a date as an offset is supported
    by the text.

56. .. _v1112-613:

    **1112-613** ``.../ArrayParameterType/DimensionList`` (in
    ``ArrayParameterType``); 1.2 line 853.

    Array parameter types gain a DimensionList with sizes; 1.1 types give only
    numberOfDimensions, with sizes at each container entry.

    Open: One 1.1 array parameter may be sized differently in different
    containers, which a single 1.3 type cannot state.

    - sizes-from-entries: take sizes from the entries when every entry agrees,
      refuse otherwise

    - answers-file: take sizes from a user-supplied answers file

    - keep-point-of-use: keep per-entry sizes in the model, which 1.3 cannot
      express

    Recommended: sizes-from-entries, with the answers file as the way to settle
    disagreeing entries, because it adds nothing the document does not say.

    Related issue: `contradictory 58 <xtce-issues.html#contradictory-58>`__.

57. .. _v1112-618:

    **1112-618** ``.../BinaryParameterType/BinaryContextAlarmList`` (in
    ``BinaryContextAlarmListType``), and 1 other places; 1.1 line 786, 1.2 line
    874.

    1.2 documents that a binary type's context alarms are processed in list
    order and the first matching context wins; 1.1 had no binary context alarm
    wording.

    Open: 1.1 does not say which of several matching context alarms applies.

    - first-match: the first context in document order whose match holds

    - reject-overlap: refuse documents where more than one context could apply

    Recommended: first-match, the 1.2 and 1.3 rule, under tcs-xtce's
    contradictory 82 reading.

    Related issue: `contradictory 82 <xtce-issues.html#contradictory-82>`__.

58. .. _v1112-633:

    **1112-633** ``.../ContextAlarm/CustomAlarm`` (in ``CustomAlarmType``); 1.1
    line 1484, 1.2 line 4446.

    CustomAlarm: 1.1 described it only as an algorithm with inputs (an escape
    for complex conditions); 1.2 says the algorithm returns true or false.

    Open: 1.1 does not say what a custom alarm algorithm returns or which level
    it raises; 1.2 says it returns a boolean.

    - boolean: the algorithm's result is true/false, raised at the level of the
      condition holding it

    - level: the algorithm returns a level

    Recommended: boolean, the later versions' rule, under tcs-xtce's undefined
    42 reading.

    Related issue: `undefined 42 <xtce-issues.html#undefined-42>`__.

59. .. _v1112-655:

    **1112-655** ``.../EnumeratedParameterType/ContextAlarmList`` (in
    ``EnumerationContextAlarmListType``); 1.1 line 740, 1.2 line 916.

    1.2 documents that an enumeration's context alarms are processed in list
    order; 1.1 was silent on which context wins.

    Open: 1.1 does not say which of several matching context alarms applies.

    - first-match: the first context in document order whose match holds

    - reject-overlap: refuse documents where more than one context could apply

    Recommended: first-match, the 1.2 and 1.3 rule, under tcs-xtce's
    contradictory 82 reading.

    Related issue: `contradictory 82 <xtce-issues.html#contradictory-82>`__.

60. .. _v1112-667:

    **1112-667** ``.../EnumerationAlarm/@enumerationLabel`` (in
    ``EnumerationAlarmLevelType``); 1.2 line 5628.

    EnumerationAlarm gains a required enumerationLabel, documented as the
    calibrated label, replacing 1.1's undocumented enumerationValue.

    Open: 1.1's enumerationValue is an undocumented string; it may be the label
    or the raw integer value of the enumeration.

    - label: read it as the label (rename to enumerationLabel)

    - raw-value: read it as the integer value and look up its label

    - label-then-value: match a label, else a value written as an integer

    Recommended: label, since the Green Book's examples give labels and the
    attribute is a string, with raw-value as an option.

61. .. _v1112-668:

    **1112-668** ``.../EnumerationAlarm/@enumerationValue`` (in
    ``EnumerationAlarmLevelType``); 1.1 line 3071.

    1.1's enumerationValue on EnumerationAlarm is removed in favor of
    enumerationLabel.

    Open: Same as 1112-667: whether the 1.1 string is a label or a raw value.

    - label: rename to enumerationLabel

    - raw-value: look up the label of that integer value

    - label-then-value: match a label, else a value

    Recommended: label, for the reason given at 1112-667.

62. .. _v1112-675:

    **1112-675** ``.../FloatParameterType/ContextAlarmList`` (in
    ``NumericContextAlarmListType``), and 3 other places; 1.1 line 814, 1.2
    line 949.

    1.2 documents numeric context alarms: a matching context overrides the
    default, and the first of several matching contexts wins; 1.1 said only
    that contexts override the default.

    Open: 1.1 does not say which of several matching context alarms applies.

    - first-match: the first context in document order whose match holds

    - reject-overlap: refuse documents where more than one context could apply

    Recommended: first-match, the 1.2 and 1.3 rule, under tcs-xtce's
    contradictory 82 reading.

    Related issue: `contradictory 82 <xtce-issues.html#contradictory-82>`__.

63. .. _v1112-681:

    **1112-681** ``.../ContextAlarm/ChangeAlarmRanges`` (in
    ``ChangeAlarmRangesType``), and 1 other places; 1.1 line 3113, 1.2 line
    5767.

    Change alarms: 1.2 corrects 1.1's slip naming spanOfInterestInSeconds for
    sample spans, and adds that ranges and sampled changes are compared as
    absolute values, which 1.1 did not say.

    Open: 1.1 does not say whether change ranges and changes are compared
    signed or as absolute values; 1.2 says absolute, and the Green Book's
    examples are signed.

    - absolute: compare absolute change with absolute range bounds

    - signed: compare the signed change with the ranges as written

    Recommended: follow tcs-xtce's existing contradictory 27 reading for 1.1
    documents too, since 1.1 adds no information.

    Related issue: `contradictory 27 <xtce-issues.html#contradictory-27>`__.

64. .. _v1112-695:

    **1112-695** ``.../ContextAlarm/StaticAlarmRanges`` (in
    ``AlarmRangesType``); 1.1 line 2998, 1.2 line 5378.

    Static alarm ranges: 1.1 says ranges should not overlap and the most severe
    applies if they do (alarm outside the range); 1.2 requires ranges to nest
    (outside or inside form) and says nothing of ranges that don't.

    Open: 1.1 defines overlapping ranges (most severe wins) where 1.2 and 1.3
    require nesting and leave non-nesting ranges undefined; whether 1.1's rule
    should carry over is unclear.

    - most-severe: for 1.1 documents apply the most severe range a value falls
      in

    - as-1.3: use tcs-xtce's undefined 45 reading

    - reject: refuse 1.1 ranges that don't nest

    Recommended: most-severe for 1.1 documents, since 1.1 states it and it
    coincides with nesting ranges where they nest.

    Related issue: `undefined 45 <xtce-issues.html#undefined-45>`__;
    `contradictory 33 <xtce-issues.html#contradictory-33>`__.

65. .. _v1112-701:

    **1112-701** ``.../FloatParameterType/ValidRange``, and 1 other places; 1.1
    line 2042, 1.2 line 3409.

    Float ValidRange: 1.1 says it bounds the possible values without saying raw
    or calibrated; 1.2 calls violations unreasonable values and adds
    validRangeAppliesToCalibrated defaulting to calibrated.

    Open: 1.1 does not say whether a valid range bounds raw or calibrated
    values, nor what a value outside it means; 1.2's new attribute defaults to
    calibrated.

    - calibrated: apply the 1.2 default to 1.1 documents

    - raw: apply the range to the raw value

    Recommended: calibrated, the default every later version gives and
    tcs-xtce's contradictory 35 reading.

    Related issue: `contradictory 35 <xtce-issues.html#contradictory-35>`__;
    `contradictory 34 <xtce-issues.html#contradictory-34>`__.

66. .. _v1112-717:

    **1112-717** ``.../StringParameterType/ContextAlarmList`` (in
    ``StringContextAlarmListType``); 1.1 line 713, 1.2 line 5837.

    1.2 documents that a string type's context alarms are processed in list
    order; 1.1 was silent on which context wins.

    Open: 1.1 does not say which of several matching context alarms applies.

    - first-match: the first context in document order whose match holds

    - reject-overlap: refuse documents where more than one context could apply

    Recommended: first-match, the 1.2 and 1.3 rule, under tcs-xtce's
    contradictory 82 reading.

    Related issue: `contradictory 82 <xtce-issues.html#contradictory-82>`__.

67. .. _v1112-720:

    **1112-720** ``.../ContextAlarm/StringAlarmList`` (in
    ``StringAlarmListType``); 1.1 line 3154, 1.2 line 5804.

    1.2 documents that string alarms in a list are evaluated in order and the
    first match wins; 1.1 did not say which of several matching string alarms
    applies.

    Open: 1.1 does not say which of several matching string alarms applies.

    - first-match: the first in list order

    - most-severe: the most severe level among matches

    Recommended: first-match, the 1.2 and 1.3 rule, as 1.1 says nothing
    different.

    Related issue: `undefined 41 <xtce-issues.html#undefined-41>`__.

Different meaning, with a 1.3 equivalent (category ii), 1.1-1.2
---------------------------------------------------------------

1. .. _v1112-068:

   **1112-068** ``.../MathOperation/Operator``, and 2 other places; 1.1 line
   2734, 1.2 line 2726.

   1.1 says the trigonometric operators (sin, cos, tan and their inverses) work
   in degrees; 1.2 drops that and its operator list says radians.

   In 1.3: For sin, cos and tan, multiply the operand by pi/180 (ValueOperand
   and '\*') before the operator; for asin, acos, atan and atan2, multiply the
   result by 180/pi after it; hyperbolic operators take no angle and are
   unchanged.

2. .. _v1112-089:

   **1112-089** ``.../BinaryDataEncoding/@byteOrder`` (in
   ``BinaryDataEncodingType``), and 5 other places; 1.2 line 3760.

   1.2 adds byteOrder (default most significant byte first) in place of 1.1's
   ByteOrderList; a 1.1 encoding without a list meant the same default, and one
   with a list needs its order written as byteOrder.

   In 1.3: No list: omit byteOrder. A list whose significances run highest to
   lowest: omit; lowest to highest: byteOrder="leastSignificantByteFirst"; any
   other: byteOrder as the comma list of byteSignificance values in stream
   order (1.2/1.3 allow only 0-15).

   Related issue: `contradictory 3 <xtce-issues.html#contradictory-3>`__.

3. .. _v1112-090:

   **1112-090** ``.../Encoding/BinaryDataEncoding`` (in
   ``BinaryDataEncodingType``), and 1 other places; 1.1 line 1963, 1.2 line
   3767.

   BinaryDataEncoding loses ByteOrderList (same change as 1112-091).

   In 1.3: See 1112-089: the list becomes the byteOrder attribute.

   Related issue: `contradictory 3 <xtce-issues.html#contradictory-3>`__.

4. .. _v1112-091:

   **1112-091** ``.../BinaryDataEncoding/ByteOrderList`` (in
   ``BinaryDataEncodingType``), and 1 other places; 1.1 line 2153.

   1.1's ByteOrderList element is removed; 1.2 states byte order with the
   byteOrder attribute instead.

   In 1.3: byteOrder: omit for most-significant-first,
   leastSignificantByteFirst for the reverse, else the comma list of
   significances in stream order; a list naming a byte above 15 has no 1.3 form
   (only possible for encodings over 16 bytes, where undefined 3/4 already
   leave byte order unclear).

   Related issue: `contradictory 3 <xtce-issues.html#contradictory-3>`__.

5. .. _v1112-099:

   **1112-099** ``.../CRC/@width`` (in ``CRCType``); 1.2 line 3746.

   1.2 adds a width for the CRC; in 1.1 the width is implied by the
   polynomial's highest exponent.

   In 1.3: width = the highest exponent with coefficient 1 in the 1.1 Term
   list.

   Related issue: `contradictory 59 <xtce-issues.html#contradictory-59>`__.

6. .. _v1112-103:

   **1112-103** ``.../CRC/Polynomial`` (in ``PolynomialType``); 1.1 line 2531,
   1.2 line 3742.

   The CRC Polynomial changes from 1.1's list of Term coefficient/exponent
   pairs to 1.2's truncated hexBinary value.

   In 1.3: Set bit n for each Term of coefficient 1 and exponent n below the
   highest; drop the highest term; write the result as hex with width = highest
   exponent. Terms with other coefficients or non-integer exponents are invalid
   in 1.1 too and are refused.

   Related issue: `contradictory 59 <xtce-issues.html#contradictory-59>`__.

7. .. _v1112-141:

   **1112-141** ``.../SizeInBits/FixedValue``; 1.1 line 2610, 1.2 line 4632.

   A size's FixedValue in 1.1 may be written in hex (0x), octal (0o) or binary
   (0b) as well as decimal; 1.2 accepts only a decimal long.

   In 1.3: Write the same number in decimal.

8. .. _v1112-151:

   **1112-151** ``.../Encoding/FloatDataEncoding`` (in
   ``FloatDataEncodingType``), and 1 other places; 1.1 line 1964, 1.2 line
   3772.

   FloatDataEncoding loses ByteOrderList (same change as 1112-091).

   In 1.3: See 1112-091: byteOrder attribute.

   Related issue: `contradictory 3 <xtce-issues.html#contradictory-3>`__.

9. .. _v1112-152:

   **1112-152** ``.../FloatDataEncoding/ByteOrderList`` (in
   ``FloatDataEncodingType``); 1.1 line 2153.

   ByteOrderList removed from FloatDataEncoding; byte order moves to byteOrder.

   In 1.3: See 1112-091.

   Related issue: `contradictory 3 <xtce-issues.html#contradictory-3>`__.

10. .. _v1112-175:

    **1112-175** ``.../Term/@exponent`` (in ``TermType``); 1.1 line 2882, 1.2
    line 5265.

    A polynomial calibrator Term's exponent is a double in 1.1 (so fractional
    or negative exponents are valid) and a non-negative long in 1.2.

    In 1.3: Whole non-negative exponents (e.g. 2.0): write as integers. A
    fractional or negative exponent: express the calibrator as a 1.3
    MathOperationCalibrator (ThisParameterOperand, ValueOperand exponent, '^',
    times coefficient, summed).

11. .. _v1112-176:

    **1112-176** ``.../Term/@exponent`` (in ``TermType``); 1.1 line 2882, 1.2
    line 5265.

    1.1 types a polynomial term's exponent as a double, so negative or
    fractional exponents were allowed; 1.2 restricts it and says to use a math
    calibrator for negative exponents.

    In 1.3: Write the calibrator as a MathOperationCalibrator in RPN, each term
    as coefficient times raw raised to the exponent with 'y^x' (or '1/x' for
    -1), summed; whole non-negative exponents stay a PolynomialCalibrator (the
    editor's 11-polynomial-exponent rule refuses the rest today).

12. .. _v1112-193:

    **1112-193** ``.../IntegerDataEncoding/@encoding`` (in
    ``IntegerDataEncodingType``); 1.1 line 2187, 1.2 line 3921.

    Integer encodings 'twosCompliment' and 'onesCompliment' in 1.1 are spelt
    'twosComplement' and 'onesComplement' in 1.2.

    In 1.3: twosComplement / onesComplement.

    Related issue: `contradictory 47 <xtce-issues.html#contradictory-47>`__.

13. .. _v1112-197:

    **1112-197** ``.../IntegerDataEncoding/ByteOrderList`` (in
    ``IntegerDataEncodingType``); 1.1 line 2153.

    IntegerDataEncoding loses ByteOrderList (same change as 1112-091).

    In 1.3: See 1112-091.

    Related issue: `contradictory 3 <xtce-issues.html#contradictory-3>`__.

14. .. _v1112-203:

    **1112-203** ``.../Encoding/StringDataEncoding`` (in
    ``StringDataEncodingType``), and 1 other places; 1.1 line 1966, 1.2 line
    3782.

    StringDataEncoding loses ByteOrderList and gains Variable as an alternative
    to SizeInBits; the ByteOrderList moves to byteOrder.

    In 1.3: See 1112-091 for the byte order; SizeInBits handling in 1112-206.

    Related issue: `contradictory 3 <xtce-issues.html#contradictory-3>`__.

15. .. _v1112-204:

    **1112-204** ``.../StringDataEncoding/ByteOrderList`` (in
    ``StringDataEncodingType``), and 1 other places; 1.1 line 2153.

    ByteOrderList removed from StringDataEncoding.

    In 1.3: See 1112-091.

    Related issue: `contradictory 3 <xtce-issues.html#contradictory-3>`__.

16. .. _v1112-206:

    **1112-206** ``.../StringDataEncoding/SizeInBits`` (in ``SizeInBitsType``);
    1.1 line 2249, 1.2 line 4098.

    A 1.1 string's SizeInBits is a choice of Fixed, TerminationChar or
    LeadingSize; in 1.2 Fixed is required and the other two only add to it, so
    a terminated or size-tagged 1.1 string with no fixed size has no SizeInBits
    form.

    In 1.3: 1.1 Fixed only: 1.3 SizeInBits/Fixed with no terminator or size tag
    (the whole field; 1.1's choice excludes the terminator reading of
    contradictory 73). 1.1 TerminationChar only: 1.3 Variable with
    TerminationChar. 1.1 LeadingSize only: 1.3 Variable with LeadingSize. 1.3
    requires Variable's maxSizeInBits, a memory bound only, which 1.1 never
    gives; the model can leave it unset.

    Related issue: `contradictory 73 <xtce-issues.html#contradictory-73>`__.

17. .. _v1112-209:

    **1112-209** ``.../SizeInBits/Fixed``; 1.1 line 2252, 1.2 line 3971.

    A 1.1 string's Fixed size may be a FixedValue, DynamicValue or
    DiscreteLookupList; 1.2's Fixed holds only a FixedValue.

    In 1.3: A 1.1 Fixed with DynamicValue or DiscreteLookupList becomes a 1.3
    Variable string with the same DynamicValue or DiscreteLookupList (its value
    is the field's size in bits), with maxSizeInBits unknown (memory bound
    only).

18. .. _v1112-210:

    **1112-210** ``.../Fixed/DiscreteLookupList``; 1.1 line 2630.

    DiscreteLookupList removed from a string's Fixed size.

    In 1.3: 1.3 Variable/DiscreteLookupList (see 1112-209).

19. .. _v1112-211:

    **1112-211** ``.../Fixed/DynamicValue``; 1.1 line 2611.

    DynamicValue removed from a string's Fixed size.

    In 1.3: 1.3 Variable/DynamicValue (see 1112-209).

20. .. _v1112-213:

    **1112-213** ``.../Fixed/FixedValue``; 1.1 line 2610, 1.2 line 3977.

    A fixed string size in 1.1 may be written in hex, octal or binary and may
    be zero or negative by type; 1.2 requires a decimal long of at least 1.

    In 1.3: Write the number in decimal. A size of 0 (always an empty string)
    has no 1.3 form and is refused; a negative size was meaningless in 1.1 too.

21. .. _v1112-239:

    **1112-239** ``.../ArrayArgumentType/@numberOfDimensions`` (in
    ``ArrayArgumentType``), and 1 other places; 1.1 line 1915.

    1.1 array types give only numberOfDimensions, sizes being set at each use
    (the ArrayParameterRefEntry/ArrayArgumentRefEntry DimensionList); 1.2
    removes it and puts the sizes on the type.

    In 1.3: Give the 1.3 type a DimensionList with numberOfDimensions
    dimensions sized to the largest size used at any entry (or from an answers
    file where a use is dynamic), and keep each entry's DimensionList as a
    subset.

    Related issue: `contradictory 58 <xtce-issues.html#contradictory-58>`__.

22. .. _v1112-240:

    **1112-240** ``.../ArgumentTypeSet/ArrayArgumentType`` (in
    ``ArrayArgumentType``), and 1 other places; 1.1 line 942, 1.2 line 1684.

    ArrayArgumentType's content gains a required DimensionList (see 1112-239).

    In 1.3: See 1112-239.

    Related issue: `contradictory 58 <xtce-issues.html#contradictory-58>`__.

23. .. _v1112-241:

    **1112-241** ``.../ArrayArgumentType/DimensionList`` (in
    ``ArrayArgumentType``); 1.2 line 1287.

    DimensionList on the array argument type, required in 1.2, absent in 1.1.

    In 1.3: See 1112-239.

    Related issue: `contradictory 58 <xtce-issues.html#contradictory-58>`__.

24. .. _v1112-252:

    **1112-252** ``.../FromBinaryTransformAlgorithm/InputSet`` (in
    ``ArgumentInputSetType``); 1.1 line 1491, 1.2 line 1474.

    A binary argument's transform InputSet in 1.1 takes ParameterInstanceRef
    and Constant; 1.2's ArgumentInputSetType takes InputParameterInstanceRef
    and InputArgumentInstanceRef and no Constant.

    In 1.3: ParameterInstanceRef -> InputParameterInstanceRef; Constant ->
    1.3's ArgumentInputSetType Constant (constantName, value), which 1.3
    restores.

25. .. _v1112-253:

    **1112-253** ``.../InputSet/Constant`` (in ``ArgumentInputSetType``); 1.1
    line 1506.

    Constant inputs to a binary argument's transform algorithm cannot be
    written in 1.2.

    In 1.3: 1.3 ArgumentInputSetType/Constant with the same constantName and
    value.

26. .. _v1112-318:

    **1112-318** ``.../FloatArgumentType/@validRangeAppliesToCalibrated`` (in
    ``FloatArgumentType``), and 3 other places; 1.1 line 2103.

    validRangeAppliesToCalibrated moves from the 1.1 numeric argument type onto
    1.2's ValidRangeSet, default true in both.

    In 1.3: Put the value on the ValidRangeSet that receives the 1.1
    ValidRange; if the type also had its own 1.1 ValidRangeSet, see 1112-353.

    Related issue: `contradictory 35 <xtce-issues.html#contradictory-35>`__.

27. .. _v1112-349:

    **1112-349** ``.../NumberFormat/@showThousandsGrouping`` (in
    ``NumberFormatType``); 1.1 line 2795, 1.2 line 5083.

    showThousandsGrouping defaults to true in 1.1 and false in 1.2 (display
    only).

    In 1.3: Write showThousandsGrouping="true" where a 1.1 NumberFormat leaves
    it out.

28. .. _v1112-350:

    **1112-350** ``.../NumberFormat/@showThousandsGrouping`` (in
    ``NumberFormatType``); 1.1 line 2795, 1.2 line 5083.

    1.2 says thousands grouping is off by default; 1.1's schema default for
    showThousandsGrouping was true.

    In 1.3: Write showThousandsGrouping="true" on the 1.3 NumberFormat when the
    1.1 document leaves the attribute out.

29. .. _v1112-369:

    **1112-369** ``.../ValidRange/@maxInclusive`` (in ``IntegerRangeType``),
    and 1 other places; 1.1 line 3087, 1.2 line 5723.

    An integer valid range's maxInclusive (and minInclusive, shared) may be
    hex, octal or binary in 1.1; 1.2 takes a decimal long.

    In 1.3: Write the same number in decimal.

30. .. _v1112-371:

    **1112-371** ``.../ValidRange/@minInclusive`` (in ``IntegerRangeType``),
    and 1 other places; 1.1 line 3086, 1.2 line 5718.

    The 1.1 integer type accepts decimal plus 0x/0o/0b prefixed hexadecimal,
    octal and binary forms and any size; 1.2 takes only decimal xs:long. (valid
    range bounds)

    In 1.3: Write the same number in decimal; a bound beyond the 64-bit signed
    range has no 1.3 form and is refused.

31. .. _v1112-447:

    **1112-447** ``.../MetaCommandStepList/MetaCommandStep`` (in
    ``MetaCommandStepType``); 1.1 line 167, 1.2 line 1957.

    A block step's ArgumentList of Argument elements becomes an
    ArgumentAssigmentList (spelt so in 1.2) of ArgumentAssignment elements.

    In 1.3: In 1.3, an ArgumentAssignmentList with one ArgumentAssignment per
    1.1 Argument.

    Related issue: `contradictory 76 <xtce-issues.html#contradictory-76>`__.

32. .. _v1112-448:

    **1112-448** ``.../MetaCommandStep/ArgumentList`` (in
    ``MetaCommandStepType``); 1.1 line 167, 1.2 line 1957.

    The block step's ArgumentList element is renamed ArgumentAssigmentList in
    1.2 (1.3 corrects the spelling).

    In 1.3: Rename to ArgumentAssignmentList (1.3 spelling).

    Related issue: `contradictory 76 <xtce-issues.html#contradictory-76>`__.

33. .. _v1112-450:

    **1112-450** ``.../MetaCommandStep/ArgumentAssigmentList`` (in
    ``ArgumentAssignmentListType``); 1.1 line 170, 1.2 line 1969.

    The list's children change from Argument to ArgumentAssignment.

    In 1.3: Write each Argument as an ArgumentAssignment.

    Related issue: `contradictory 76 <xtce-issues.html#contradictory-76>`__.

34. .. _v1112-451:

    **1112-451** ``.../ArgumentAssigmentList/Argument`` (in
    ``ArgumentAssignmentListType``); 1.1 line 173.

    The step's Argument element (attributes name and value) is removed.

    In 1.3: ArgumentAssignment with argumentName = 1.1 name and argumentValue =
    1.1 value.

    Related issue: `contradictory 76 <xtce-issues.html#contradictory-76>`__.

35. .. _v1112-452:

    **1112-452** ``.../ArgumentAssigmentList/ArgumentAssignment`` (in
    ``ArgumentAssignmentListType``); 1.2 line 1309.

    ArgumentAssignment (argumentName, argumentValue) replaces the 1.1 Argument
    (name, value) in a block step.

    In 1.3: ArgumentAssignment argumentName=<name> argumentValue=<value>.

    Related issue: `contradictory 76 <xtce-issues.html#contradictory-76>`__.

36. .. _v1112-486:

    **1112-486** ``.../ArrayArgumentRefEntry/@argumentRef`` (in
    ``ArgumentArrayArgumentRefEntryType``); 1.2 line 248.

    In 1.1 ArrayArgumentRefEntry reuses the parameter entry type and names its
    array with parameterRef; 1.2 gives it a required argumentRef.

    In 1.3: Write the 1.1 parameterRef value as argumentRef, the element's name
    saying it names an argument.

37. .. _v1112-616:

    **1112-616** ``.../ParameterTypeSet/BinaryParameterType`` (in
    ``BinaryParameterType``); 1.1 line 780, 1.2 line 1096.

    UnitSet becomes optional (same meaning), and the binary type's
    ContextAlarmList is renamed BinaryContextAlarmList.

    In 1.3: Write the 1.1 ContextAlarmList of a BinaryParameterType as
    BinaryContextAlarmList, same content.

38. .. _v1112-617:

    **1112-617** ``.../BinaryParameterType/ContextAlarmList`` (in
    ``BinaryParameterType``); 1.1 line 780, 1.2 line 1096.

    The binary parameter type's ContextAlarmList is renamed
    BinaryContextAlarmList with the same role.

    In 1.3: Rename the element to BinaryContextAlarmList.

39. .. _v1112-634:

    **1112-634** ``.../CustomAlarm/@name`` (in ``CustomAlarmType``); 1.1 line
    2755, 1.2 line 394.

    CustomAlarm's name, required in 1.1 because CustomAlarm was the algorithm
    itself, becomes optional on the new wrapper.

    In 1.3: Move the 1.1 name to the wrapped InputAlgorithm, where it stays
    required.

40. .. _v1112-637:

    **1112-637** ``.../ContextAlarm/CustomAlarm`` (in ``CustomAlarmType``); 1.1
    line 3020, 1.2 line 5432.

    CustomAlarm was itself an input algorithm in 1.1; in 1.2 it wraps an
    InputAlgorithm child.

    In 1.3: Put the 1.1 CustomAlarm's attributes and children into a
    CustomAlarm/InputAlgorithm element.

41. .. _v1112-638:

    **1112-638** ``.../CustomAlarm/AlgorithmText`` (in ``CustomAlarmType``);
    1.1 line 1453.

    AlgorithmText leaves CustomAlarm itself and lives in its new InputAlgorithm
    child.

    In 1.3: Move AlgorithmText into CustomAlarm/InputAlgorithm.

42. .. _v1112-639:

    **1112-639** ``.../CustomAlarm/AliasSet`` (in ``CustomAlarmType``); 1.1
    line 2468.

    AliasSet leaves CustomAlarm itself and lives in its new InputAlgorithm
    child.

    In 1.3: Move AliasSet into CustomAlarm/InputAlgorithm.

43. .. _v1112-640:

    **1112-640** ``.../CustomAlarm/ExternalAlgorithmSet`` (in
    ``CustomAlarmType``); 1.1 line 1465.

    ExternalAlgorithmSet leaves CustomAlarm itself and lives in its new
    InputAlgorithm child.

    In 1.3: Move ExternalAlgorithmSet into CustomAlarm/InputAlgorithm.

44. .. _v1112-641:

    **1112-641** ``.../CustomAlarm/InputAlgorithm`` (in ``CustomAlarmType``);
    1.2 line 4453.

    InputAlgorithm is added as CustomAlarm's child, holding what 1.1 put on
    CustomAlarm directly.

    In 1.3: Wrap the 1.1 content in InputAlgorithm.

45. .. _v1112-642:

    **1112-642** ``.../CustomAlarm/InputSet`` (in ``CustomAlarmType``); 1.1
    line 1491.

    InputSet leaves CustomAlarm itself and lives in its new InputAlgorithm
    child.

    In 1.3: Move InputSet into CustomAlarm/InputAlgorithm.

46. .. _v1112-643:

    **1112-643** ``.../CustomAlarm/LongDescription`` (in ``CustomAlarmType``);
    1.1 line 2463.

    LongDescription leaves CustomAlarm itself and lives in its new
    InputAlgorithm child.

    In 1.3: Move LongDescription into CustomAlarm/InputAlgorithm.

47. .. _v1112-706:

    **1112-706** ``.../IntegerParameterType/@initialValue`` (in
    ``IntegerParameterType``); 1.1 line 2078, 1.2 line 3499.

    The 1.1 integer type accepts decimal plus 0x/0o/0b prefixed hexadecimal,
    octal and binary forms and any size; 1.2 takes only decimal xs:long. (an
    integer parameter's initialValue)

    In 1.3: Write the same number in decimal; a value beyond the 64-bit signed
    range has no 1.3 form and is refused.

48. .. _v1112-770:

    **1112-770** ``.../MessageSet/Message`` (in ``MessageType``); 1.1 line 236,
    1.2 line 747.

    A Message's ContainRef element is renamed ContainerRef.

    In 1.3: Rename ContainRef to ContainerRef.

49. .. _v1112-771:

    **1112-771** ``.../Message/ContainRef`` (in ``MessageType``); 1.1 line 236,
    1.2 line 747.

    Message's ContainRef is renamed ContainerRef, same type and role.

    In 1.3: Rename ContainRef to ContainerRef.

Same meaning (category i), 1.1-1.2
----------------------------------

1. .. _v1112-000:

   **1112-000** ``SpaceSystem`` (in ``SpaceSystemType``); 1.1 line 36, 1.2 line
   35.

   Documentation only: 1.2 explains or rewords what the 1.1 schema already did
   here; no change in meaning.

2. .. _v1112-001:

   **1112-001** ``SpaceSystem/@base`` (in ``SpaceSystemType``); 1.2 line 141.

   1.2 lets a SpaceSystem carry xml:base, for XInclude; a 1.1 document has
   none, which means the same as before.

3. .. _v1112-003:

   **1112-003** ``SpaceSystem/@name`` (in ``SpaceSystemType``), and 36 other
   places; 1.1 line 2755, 1.2 line 5003.

   Documentation only: 1.2 explains or rewords what the 1.1 schema already did
   here; no change in meaning.

4. .. _v1112-004:

   **1112-004** ``SpaceSystem/@operationalStatus`` (in ``SpaceSystemType``);
   1.1 line 116, 1.2 line 136.

   Documentation only: 1.2 explains or rewords what the 1.1 schema already did
   here; no change in meaning.

5. .. _v1112-005:

   **1112-005** ``SpaceSystem/@shortDescription`` (in ``SpaceSystemType``), and
   45 other places; 1.1 line 2490, 1.2 line 4506.

   shortDescription's type is written differently but is the same string type.

6. .. _v1112-006:

   **1112-006** ``SpaceSystem/@shortDescription`` (in ``SpaceSystemType``), and
   43 other places; 1.1 line 2490, 1.2 line 4506.

   Documentation only: 1.2 explains or rewords what the 1.1 schema already did
   here; no change in meaning.

7. .. _v1112-007:

   **1112-007** ``SpaceSystem/AliasSet`` (in ``AliasSetType``), and 43 other
   places; 1.1 line 2468, 1.2 line 4495.

   Documentation only: 1.2 explains or rewords what the 1.1 schema already did
   here; no change in meaning.

8. .. _v1112-009:

   **1112-009** ``.../AliasSet/Alias`` (in ``AliasType``); 1.1 line 2325, 1.2
   line 4197.

   Documentation only: 1.2 explains or rewords what the 1.1 schema already did
   here; no change in meaning.

9. .. _v1112-011:

   **1112-011** ``.../Alias/@alias`` (in ``AliasType``); 1.1 line 2331, 1.2
   line 4213.

   Documentation only: 1.2 explains or rewords what the 1.1 schema already did
   here; no change in meaning.

10. .. _v1112-012:

    **1112-012** ``.../Alias/@nameSpace`` (in ``AliasType``); 1.1 line 2330,
    1.2 line 4208.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

11. .. _v1112-013:

    **1112-013** ``SpaceSystem/AncillaryDataSet`` (in
    ``AncillaryDataSetType``), and 43 other places; 1.1 line 2469, 1.2 line
    4500.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

12. .. _v1112-015:

    **1112-015** ``.../AncillaryDataSet/AncillaryData`` (in
    ``AncillaryDataType``); 1.1 line 2472, 1.2 line 4248.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

13. .. _v1112-017:

    **1112-017** ``.../AncillaryData/@href`` (in ``AncillaryDataType``); 1.1
    line 2481, 1.2 line 4235.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

14. .. _v1112-018:

    **1112-018** ``.../AncillaryData/@mimeType`` (in ``AncillaryDataType``);
    1.1 line 2480, 1.2 line 4230.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

15. .. _v1112-019:

    **1112-019** ``.../AncillaryData/@name`` (in ``AncillaryDataType``); 1.1
    line 2479, 1.2 line 4225.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

16. .. _v1112-020:

    **1112-020** ``SpaceSystem/CommandMetaData`` (in ``CommandMetaDataType``);
    1.1 line 103, 1.2 line 124.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

17. .. _v1112-022:

    **1112-022** ``SpaceSystem/CommandMetaData`` (in ``CommandMetaDataType``);
    1.1 line 103, 1.2 line 124.

    CommandMetaData's MetaCommandSet becomes optional in 1.2; every 1.1
    document has one, so nothing changes for it.

18. .. _v1112-023:

    **1112-023** ``.../CommandMetaData/AlgorithmSet`` (in
    ``AlgorithmSetType``); 1.1 line 203, 1.2 line 180.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

19. .. _v1112-024:

    **1112-024** ``.../AlgorithmSet/CustomAlgorithm`` (in
    ``InputOutputTriggerAlgorithmType``); 1.1 line 1552, 1.2 line 2480.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

20. .. _v1112-027:

    **1112-027** ``.../CustomAlgorithm/@thread`` (in
    ``InputOutputTriggerAlgorithmType``), and 1 other places; 1.1 line 1548,
    1.2 line 2476.

    1.2 gives the algorithm's thread attribute a default of false where 1.1
    left an absent value unstated; it is an execution hint that does not change
    computed values.

21. .. _v1112-028:

    **1112-028** ``.../CustomAlgorithm/@triggerContainer`` (in
    ``InputOutputTriggerAlgorithmType``); 1.1 line 1561, 1.2 line 2489.

    triggerContainer goes from a 1.1 name pattern to a 1.2 reference path; a
    non-empty 1.1 name is a valid relative path naming the same container (an
    empty value, never meaningful as a reference, is refused).

22. .. _v1112-033:

    **1112-033** ``.../CustomAlgorithm/InputSet`` (in ``InputSetType``), and 2
    other places; 1.1 line 1491, 1.2 line 2458.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

23. .. _v1112-034:

    **1112-034** ``.../CustomAlgorithm/InputSet`` (in ``InputSetType``); 1.1
    line 1491, 1.2 line 2458.

    The CustomAlgorithm InputSet's ParameterInstanceRef is renamed
    InputParameterInstanceRef with the same role; the content model is
    otherwise the same.

24. .. _v1112-037:

    **1112-037** ``.../InputSet/ParameterInstanceRef`` (in ``InputSetType``),
    and 1 other places; 1.1 line 1491, 1.2 line 2458.

    Rename of the algorithm input element ParameterInstanceRef to
    InputParameterInstanceRef; same attributes and meaning.

25. .. _v1112-040:

    **1112-040** ``.../InputParameterInstanceRef/@instance`` (in
    ``InputParameterInstanceRefType``), and 3 other places; 1.1 line 680, 1.2
    line 1002.

    instance goes from unbounded integer to 64-bit long; instance numbers
    beyond 64 bits have no practical meaning.

26. .. _v1112-041:

    **1112-041** ``.../InputParameterInstanceRef/@parameterRef`` (in
    ``InputParameterInstanceRefType``), and 14 other places; 1.1 line 689, 1.2
    line 1137.

    parameterRef goes from any string to the 1.2 path pattern; every reference
    that can resolve to a 1.1 name (letters, digits, '\_' and '-', with '/',
    '.' and '..' steps) still matches.

27. .. _v1112-042:

    **1112-042** ``.../CustomAlgorithm/LongDescription``, and 43 other places;
    1.1 line 2463, 1.2 line 4490.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

28. .. _v1112-043:

    **1112-043** ``.../CustomAlgorithm/LongDescription``, and 3 other places;
    1.1 line 2463, 1.2 line 4490.

    LongDescription's text type is written differently but is the same string
    type.

29. .. _v1112-047:

    **1112-047** ``.../TriggerSet/@name`` (in ``TriggerSetType``); 1.1 line
    1656, 1.2 line 2635.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

30. .. _v1112-048:

    **1112-048** ``.../TriggerSet/@triggerRate`` (in ``TriggerSetType``); 1.1
    line 1657, 1.2 line 2640.

    triggerRate goes from nonNegativeInteger to non-negative long; values
    beyond 64 bits are not meaningful rates.

31. .. _v1112-050:

    **1112-050** ``.../TriggerSet/OnContainerUpdateTrigger`` (in
    ``OnContainerUpdateTriggerType``); 1.1 line 1645, 1.2 line 2624.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

32. .. _v1112-052:

    **1112-052** ``.../OnContainerUpdateTrigger/@containerRef`` (in
    ``OnContainerUpdateTriggerType``), and 7 other places; 1.1 line 1647, 1.2
    line 2540.

    containerRef gains the 1.2 path pattern; every 1.1 reference that can
    resolve still matches.

33. .. _v1112-053:

    **1112-053** ``.../OnContainerUpdateTrigger/@containerRef`` (in
    ``OnContainerUpdateTriggerType``); 1.1 line 1647, 1.2 line 2540.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

34. .. _v1112-056:

    **1112-056** ``.../OnParameterUpdateTrigger/@parameterRef`` (in
    ``OnParameterUpdateTriggerType``); 1.1 line 1642, 1.2 line 2568.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

35. .. _v1112-057:

    **1112-057** ``.../TriggerSet/OnPeriodicRateTrigger`` (in
    ``OnPeriodicRateTriggerType``); 1.1 line 1650, 1.2 line 2629.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

36. .. _v1112-059:

    **1112-059** ``.../OnPeriodicRateTrigger/@fireRateInSeconds`` (in
    ``OnPeriodicRateTriggerType``); 1.1 line 1652, 1.2 line 2554.

    fireRateInSeconds goes from xsd decimal to double; a 1.1 value is read as
    the nearest double, a difference far below any timing precision.

37. .. _v1112-060:

    **1112-060** ``.../OnPeriodicRateTrigger/@fireRateInSeconds`` (in
    ``OnPeriodicRateTriggerType``); 1.1 line 1652, 1.2 line 2554.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

38. .. _v1112-061:

    **1112-061** ``.../AlgorithmSet/MathAlgorithm`` (in ``MathAlgorithmType``);
    1.1 line 1609, 1.2 line 2518.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

39. .. _v1112-062:

    **1112-062** ``.../MathAlgorithm/MathOperation`` (in
    ``TriggeredMathOperationType``); 1.1 line 1616, 1.2 line 2525.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

40. .. _v1112-063:

    **1112-063** ``.../MathOperation/@name`` (in
    ``TriggeredMathOperationType``), and 4 other places; 1.2 line 2659.

    1.2 adds an optional, non-referenceable name to a MathOperation; 1.1
    documents have none.

41. .. _v1112-064:

    **1112-064** ``.../MathOperation/@outputParameterRef`` (in
    ``TriggeredMathOperationType``); 1.1 line 1623, 1.2 line 2610.

    outputParameterRef gains the 1.2 path pattern; every resolvable 1.1
    reference still matches.

42. .. _v1112-065:

    **1112-065** ``.../MathOperation/@shortDescription`` (in
    ``TriggeredMathOperationType``), and 4 other places; 1.2 line 2664.

    1.2 adds an optional shortDescription to a MathOperation; purely
    descriptive.

43. .. _v1112-066:

    **1112-066** ``.../MathAlgorithm/MathOperation`` (in
    ``TriggeredMathOperationType``); 1.1 line 1616, 1.2 line 2525.

    MathOperation gains an optional AncillaryDataSet, and the operand/operator
    choice lists its members in another order, which does not matter in a
    choice.

44. .. _v1112-067:

    **1112-067** ``.../MathOperation/AncillaryDataSet`` (in
    ``TriggeredMathOperationType``); 1.2 line 2653.

    AncillaryDataSet added to MathOperation; absent in 1.1 documents.

45. .. _v1112-070:

    **1112-070** ``.../MathOperation/ParameterInstanceRefOperand`` (in
    ``ParameterInstanceRefType``), and 2 other places; 1.1 line 2729, 1.2 line
    2731.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

46. .. _v1112-074:

    **1112-074** ``.../MathOperation/ValueOperand``; 1.1 line 2719, 1.2 line
    2716.

    ValueOperand goes from double to string in 1.2; every 1.1 double literal is
    still valid text naming the same number.

47. .. _v1112-075:

    **1112-075** ``.../CommandMetaData/ArgumentTypeSet`` (in
    ``ArgumentTypeSetType``); 1.1 line 135, 1.2 line 160.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

48. .. _v1112-077:

    **1112-077** ``.../ArgumentTypeSet/AbsoluteTimeArgumentType`` (in
    ``AbsoluteTimeArgumentType``); 1.1 line 941, 1.2 line 1679.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

49. .. _v1112-079:

    **1112-079** ``.../AbsoluteTimeArgumentType/@baseType`` (in
    ``AbsoluteTimeArgumentType``), and 3 other places; 1.2 line 3156.

    1.2 adds an optional baseType to AbsoluteTimeArgumentType; absent in 1.1
    means no base type, as before.

50. .. _v1112-080:

    **1112-080** ``.../AbsoluteTimeArgumentType/@initialValue`` (in
    ``AbsoluteTimeArgumentType``), and 1 other places; 1.1 line 1874, 1.2 line
    2998.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

51. .. _v1112-081:

    **1112-081** ``.../ArgumentTypeSet/AbsoluteTimeArgumentType`` (in
    ``AbsoluteTimeArgumentType``), and 2 other places; 1.1 line 941, 1.2 line
    1679.

    The time type's Encoding and ReferenceTime are expressed as a flat sequence
    rather than nested optional sequences; same documents accepted.

52. .. _v1112-082:

    **1112-082** ``.../AbsoluteTimeArgumentType/Encoding`` (in
    ``EncodingType``), and 3 other places; 1.1 line 1957, 1.2 line 3145.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

53. .. _v1112-084:

    **1112-084** ``.../Encoding/@offset`` (in ``EncodingType``); 1.1 line 1970,
    1.2 line 3798.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

54. .. _v1112-085:

    **1112-085** ``.../Encoding/@scale`` (in ``EncodingType``); 1.1 line 1969,
    1.2 line 3793.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

55. .. _v1112-086:

    **1112-086** ``.../Encoding/@units`` (in ``EncodingType``); 1.1 line 1968,
    1.2 line 3788.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

56. .. _v1112-087:

    **1112-087** ``.../Encoding/BinaryDataEncoding`` (in
    ``BinaryDataEncodingType``), and 6 other places; 1.1 line 1963, 1.2 line
    3767.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

57. .. _v1112-092:

    **1112-092** ``.../BinaryDataEncoding/ErrorDetectCorrect`` (in
    ``ErrorDetectCorrectType``); 1.1 line 2496, 1.2 line 4541.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

58. .. _v1112-093:

    **1112-093** ``.../BinaryDataEncoding/ErrorDetectCorrect`` (in
    ``ErrorDetectCorrectType``); 1.1 line 2152, 1.2 line 3757.

    ErrorDetectCorrect adds Checksum as a choice; 1.1 documents use Parity or
    CRC as before.

59. .. _v1112-096:

    **1112-096** ``.../CRC/@bitsFromReference`` (in ``CRCType``), and 1 other
    places; 1.1 line 2533, 1.2 line 3749.

    CRC bitsFromReference goes from nonNegativeInteger to non-negative long;
    same values in practice.

60. .. _v1112-104:

    **1112-104** ``.../ErrorDetectCorrect/Checksum`` (in
    ``ErrorDetectCorrectType``); 1.2 line 4546.

    Checksum added as an error-check kind; not in 1.1 documents.

61. .. _v1112-107:

    **1112-107** ``.../BinaryDataEncoding/SizeInBits`` (in
    ``IntegerValueType``), and 1 other places; 1.1 line 2289, 1.2 line 3702.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

62. .. _v1112-108:

    **1112-108** ``.../SizeInBits/DiscreteLookupList`` (in
    ``DiscreteLookupListType``), and 2 other places; 1.1 line 2630, 1.2 line
    4642.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

63. .. _v1112-110:

    **1112-110** ``.../DiscreteLookupList/DiscreteLookup`` (in
    ``DiscreteLookupType``); 1.1 line 2636, 1.2 line 4517.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

64. .. _v1112-112:

    **1112-112** ``.../DiscreteLookup/@value`` (in ``DiscreteLookupType``), and
    2 other places; 1.1 line 2640, 1.2 line 5611.

    DiscreteLookup value goes from unbounded integer to 64-bit long; sizes
    beyond 64 bits have no practical meaning.

65. .. _v1112-113:

    **1112-113** ``.../DiscreteLookup/@value`` (in ``DiscreteLookupType``), and
    1 other places; 1.1 line 2640, 1.2 line 5611.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

66. .. _v1112-114:

    **1112-114** ``.../DiscreteLookup/BooleanExpression`` (in
    ``BooleanExpressionType``), and 7 other places; 1.1 line 2702, 1.2 line
    4969.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

67. .. _v1112-115:

    **1112-115** ``.../BooleanExpression/ANDedConditions`` (in
    ``ANDedConditionsType``), and 1 other places; 1.1 line 2359, 1.2 line 4317.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

68. .. _v1112-117:

    **1112-117** ``.../ANDedConditions/Condition`` (in
    ``ComparisonCheckType``), and 1 other places; 1.1 line 2341, 1.2 line 4262.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

69. .. _v1112-119:

    **1112-119** ``.../Condition/ComparisonOperator``, and 1 other places; 1.1
    line 2382, 1.2 line 4364.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

70. .. _v1112-120:

    **1112-120** ``.../Condition/ParameterInstanceRef`` (in
    ``ParameterInstanceRefType``), and 1 other places; 1.1 line 2381, 1.2 line
    4359.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

71. .. _v1112-122:

    **1112-122** ``.../ANDedConditions/ORedConditions`` (in
    ``ORedConditionsType``), and 1 other places; 1.1 line 2342, 1.2 line 4267.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

72. .. _v1112-124:

    **1112-124** ``.../BooleanExpression/Condition`` (in
    ``ComparisonCheckType``); 1.1 line 2358, 1.2 line 4312.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

73. .. _v1112-125:

    **1112-125** ``.../DiscreteLookup/Comparison`` (in ``ComparisonType``), and
    5 other places; 1.1 line 2687, 1.2 line 4959.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

74. .. _v1112-126:

    **1112-126** ``.../Comparison/@comparisonOperator`` (in
    ``ComparisonType``); 1.1 line 2403, 1.2 line 4416.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

75. .. _v1112-128:

    **1112-128** ``.../DiscreteLookup/ComparisonList`` (in
    ``ComparisonListType``), and 8 other places; 1.1 line 2692, 1.2 line 4964.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

76. .. _v1112-130:

    **1112-130** ``.../ComparisonList/Comparison`` (in ``ComparisonType``), and
    2 other places; 1.1 line 2698, 1.2 line 4390.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

77. .. _v1112-132:

    **1112-132** ``.../SizeInBits/DynamicValue`` (in ``DynamicValueType``), and
    3 other places; 1.1 line 2611, 1.2 line 4637.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

78. .. _v1112-134:

    **1112-134** ``.../DynamicValue/LinearAdjustment`` (in
    ``LinearAdjustmentType``), and 2 other places; 1.1 line 2618, 1.2 line
    4534.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning. (Whether an absent 1.1 slope means 0 or 1 is an
    attribute-default question handled under the 11-linear-slope rule, not
    here.)

79. .. _v1112-136:

    **1112-136** ``.../LinearAdjustment/@intercept`` (in
    ``LinearAdjustmentType``); 1.1 line 2624, 1.2 line 5734.

    LinearAdjustment intercept goes from integer to double; every 1.1 value is
    still valid and means the same (integers beyond 2^53 aside).

80. .. _v1112-138:

    **1112-138** ``.../LinearAdjustment/@slope`` (in ``LinearAdjustmentType``);
    1.1 line 2623, 1.2 line 5733.

    slope goes from integer to double; every 1.1 value is still valid with the
    same meaning.

81. .. _v1112-139:

    **1112-139** ``.../DynamicValue/ParameterInstanceRef`` (in
    ``ParameterInstanceRefType``), and 2 other places; 1.1 line 2617, 1.2 line
    4529.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

82. .. _v1112-140:

    **1112-140** ``.../SizeInBits/FixedValue``, and 5 other places; 1.1 line
    2610, 1.2 line 4632.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

83. .. _v1112-142:

    **1112-142** ``.../Encoding/FloatDataEncoding`` (in
    ``FloatDataEncodingType``), and 12 other places; 1.1 line 1964, 1.2 line
    3772.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

84. .. _v1112-143:

    **1112-143** ``.../FloatDataEncoding/@changeThreshold`` (in
    ``FloatDataEncodingType``); 1.2 line 3839.

    FloatDataEncoding gains changeThreshold, whose absence means any change is
    significant, which is how 1.1 behaved.

85. .. _v1112-144:

    **1112-144** ``.../FloatDataEncoding/@encoding`` (in
    ``FloatDataEncodingType``); 1.1 line 2222, 1.2 line 3828.

    Float encoding adds IEEE754, DEC, IBM and TI; 1.1's IEEE754\_1985 and
    MILSTD\_1750A keep their meaning.

86. .. _v1112-145:

    **1112-145** ``.../FloatDataEncoding/@encoding`` (in
    ``FloatDataEncodingType``); 1.1 line 2222, 1.2 line 3828.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

87. .. _v1112-146:

    **1112-146** ``.../FloatDataEncoding/@sizeInBits`` (in
    ``FloatDataEncodingType``); 1.1 line 2230, 1.2 line 3833.

    FloatDataEncoding sizeInBits adds 16, 40, 48 and 80 to 32, 64 and 128 and
    changes base type; 1.1 values unchanged.

88. .. _v1112-147:

    **1112-147** ``.../FloatDataEncoding/@sizeInBits`` (in
    ``FloatDataEncodingType``); 1.1 line 2230, 1.2 line 3833.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

89. .. _v1112-149:

    **1112-149** ``.../FloatDataEncoding/@sizeInBits=32`` (in
    ``FloatDataEncodingType``); 1.1 line 2230, 1.2 line 3833.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

90. .. _v1112-153:

    **1112-153** ``.../FloatDataEncoding/ContextCalibratorList`` (in
    ``ContextCalibratorListType``), and 1 other places; 1.1 line 2211, 1.2 line
    3822.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

91. .. _v1112-155:

    **1112-155** ``.../ContextCalibratorList/ContextCalibrator`` (in
    ``ContextCalibratorType``), and 1 other places; 1.1 line 2217, 1.2 line
    2432.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

92. .. _v1112-156:

    **1112-156** ``.../ContextCalibrator/Calibrator`` (in ``CalibratorType``);
    1.1 line 1574, 1.2 line 2670.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

93. .. _v1112-157:

    **1112-157** ``.../Calibrator/@name`` (in ``CalibratorType``), and 1 other
    places; 1.1 line 2825, 1.2 line 2659.

    A calibrator's name loses 1.1's character pattern (any string in 1.2);
    every 1.1 name still valid, and calibrator names are not referenced.

94. .. _v1112-158:

    **1112-158** ``.../Calibrator/@name`` (in ``CalibratorType``); 1.1 line
    2825, 1.2 line 2659.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

95. .. _v1112-159:

    **1112-159** ``.../Calibrator/@shortDescription`` (in ``CalibratorType``);
    1.1 line 2490, 1.2 line 2664.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

96. .. _v1112-160:

    **1112-160** ``.../ContextCalibrator/Calibrator`` (in ``CalibratorType``);
    1.1 line 2427, 1.2 line 4435.

    *Descriptive.* Calibrator loses LongDescription and AliasSet (keeps
    AncillaryDataSet); both were descriptive only.

    Related issue: `contradictory 52 <xtce-issues.html#contradictory-52>`__.

97. .. _v1112-161:

    **1112-161** ``.../Calibrator/AliasSet`` (in ``CalibratorType``); 1.1 line
    2468.

    *Descriptive.* A calibrator's AliasSet has no 1.2 place; calibrators are
    not referenced, so the aliases only described it.

    Related issue: `contradictory 52 <xtce-issues.html#contradictory-52>`__.

98. .. _v1112-162:

    **1112-162** ``.../Calibrator/AncillaryDataSet`` (in
    ``AncillaryDataSetType``); 1.1 line 2469, 1.2 line 2653.

    Documentation only: 1.2 explains or rewords what the 1.1 schema already did
    here; no change in meaning.

99. .. _v1112-163:

    **1112-163** ``.../Calibrator/LongDescription`` (in ``CalibratorType``);
    1.1 line 2463.

    *Descriptive.* A calibrator's LongDescription has no 1.2 place.

    Related issue: `contradictory 52 <xtce-issues.html#contradictory-52>`__.

100. .. _v1112-164:

     **1112-164** ``.../Calibrator/MathOperationCalibrator`` (in
     ``MathOperationCalibratorType``); 1.1 line 1598, 1.2 line 2687.

     Documentation only: 1.2 explains or rewords what the 1.1 schema already
     did here; no change in meaning.

101. .. _v1112-166:

     **1112-166** ``.../Calibrator/MathOperationCalibrator`` (in
     ``MathOperationCalibratorType``), and 1 other places; 1.1 line 1598, 1.2
     line 2687.

     MathOperationCalibrator gains optional AncillaryDataSet; operand/operator
     choice reordered without effect.

102. .. _v1112-167:

     **1112-167** ``.../MathOperationCalibrator/AncillaryDataSet`` (in
     ``MathOperationCalibratorType``); 1.2 line 2653.

     AncillaryDataSet added to MathOperationCalibrator.

103. .. _v1112-168:

     **1112-168** ``.../Calibrator/PolynomialCalibrator`` (in
     ``PolynomialCalibratorType``); 1.1 line 1593, 1.2 line 2682.

     Documentation only: 1.2 explains or rewords what the 1.1 schema already
     did here; no change in meaning.

104. .. _v1112-170:

     **1112-170** ``.../Calibrator/PolynomialCalibrator`` (in
     ``PolynomialCalibratorType``); 1.1 line 1593, 1.2 line 2682.

     PolynomialCalibrator gains an optional AncillaryDataSet before its terms.

105. .. _v1112-171:

     **1112-171** ``.../PolynomialCalibrator/AncillaryDataSet`` (in
     ``PolynomialCalibratorType``); 1.2 line 2653.

     AncillaryDataSet added to PolynomialCalibrator.

106. .. _v1112-172:

     **1112-172** ``.../PolynomialCalibrator/Term`` (in ``TermType``); 1.1 line
     2876, 1.2 line 2747.

     Documentation only: 1.2 explains or rewords what the 1.1 schema already
     did here; no change in meaning.

107. .. _v1112-174:

     **1112-174** ``.../Term/@coefficient`` (in ``TermType``); 1.1 line 2881,
     1.2 line 5260.

     Documentation only: 1.2 explains or rewords what the 1.1 schema already
     did here; no change in meaning.

108. .. _v1112-177:

     **1112-177** ``.../Calibrator/SplineCalibrator`` (in
     ``SplineCalibratorType``); 1.1 line 1581, 1.2 line 2677.

     Documentation only: 1.2 explains or rewords what the 1.1 schema already
     did here; no change in meaning.

109. .. _v1112-180:

     **1112-180** ``.../SplineCalibrator/@order`` (in
     ``SplineCalibratorType``), and 1 other places; 1.1 line 1589, 1.2 line
     2770.

     SplineCalibrator order goes from positiveInteger to non-negative long, now
     also allowing 0; every 1.1 value keeps its meaning.

     Related issue: `ambiguous 6 <xtce-issues.html#ambiguous-6>`__.

110. .. _v1112-182:

     **1112-182** ``.../Calibrator/SplineCalibrator`` (in
     ``SplineCalibratorType``); 1.1 line 1581, 1.2 line 2677.

     SplineCalibrator gains an optional AncillaryDataSet.

111. .. _v1112-183:

     **1112-183** ``.../SplineCalibrator/AncillaryDataSet`` (in
     ``SplineCalibratorType``); 1.2 line 2653.

     AncillaryDataSet added to SplineCalibrator.

112. .. _v1112-184:

     **1112-184** ``.../SplineCalibrator/SplinePoint`` (in
     ``SplinePointType``); 1.1 line 1587, 1.2 line 2764.

     Documentation only: 1.2 explains or rewords what the 1.1 schema already
     did here; no change in meaning.

113. .. _v1112-186:

     **1112-186** ``.../SplinePoint/@calibrated`` (in ``SplinePointType``); 1.1
     line 2943, 1.2 line 5250.

     Documentation only: 1.2 explains or rewords what the 1.1 schema already
     did here; no change in meaning.

114. .. _v1112-188:

     **1112-188** ``.../SplinePoint/@raw`` (in ``SplinePointType``); 1.1 line
     2942, 1.2 line 5245.

     Documentation only: 1.2 explains or rewords what the 1.1 schema already
     did here; no change in meaning.

115. .. _v1112-189:

     **1112-189** ``.../ContextCalibrator/ContextMatch`` (in
     ``ContextMatchType``); 1.1 line 2682, 1.2 line 4438.

     The context-match annotation changes from listing the forms of match
     criteria to naming the criteria type; no change to what a match means.

116. .. _v1112-190:

     **1112-190** ``.../FloatDataEncoding/DefaultCalibrator`` (in
     ``CalibratorType``), and 1 other places; 1.1 line 2210, 1.2 line 3817.

     1.2 explains that the default calibrator applies when no context
     calibrator matches, which 1.1 left implicit in the element's name.

     Related issue: `undefined 94 <xtce-issues.html#undefined-94>`__.

117. .. _v1112-191:

     **1112-191** ``.../Encoding/IntegerDataEncoding`` (in
     ``IntegerDataEncodingType``), and 12 other places; 1.1 line 1965, 1.2 line
     3777.

     1.2 adds a general description of integer encoding; nothing changes.

118. .. _v1112-192:

     **1112-192** ``.../IntegerDataEncoding/@changeThreshold`` (in
     ``IntegerDataEncodingType``); 1.2 line 3931.

     IntegerDataEncoding gains changeThreshold, whose absence means any change
     is significant, as in 1.1.

     Related issue: `contradictory 53 <xtce-issues.html#contradictory-53>`__.

119. .. _v1112-194:

     **1112-194** ``.../IntegerDataEncoding/@encoding`` (in
     ``IntegerDataEncodingType``); 1.1 line 2187, 1.2 line 3921.

     1.2 states in prose that the integer encoding defaults to unsigned, which
     the 1.1 schema default already said.

120. .. _v1112-195:

     **1112-195** ``.../IntegerDataEncoding/@sizeInBits`` (in
     ``IntegerDataEncodingType``), and 8 other places; 1.1 line 2199, 1.2 line
     3926.

     IntegerDataEncoding sizeInBits goes from positiveInteger to long of at
     least 1; same values in practice.

121. .. _v1112-196:

     **1112-196** ``.../IntegerDataEncoding/@sizeInBits`` (in
     ``IntegerDataEncodingType``); 1.1 line 2199, 1.2 line 3926.

     1.2 states in prose that the integer size defaults to 8 bits, which the
     1.1 schema default already said.

122. .. _v1112-198:

     **1112-198** ``.../Encoding/StringDataEncoding`` (in
     ``StringDataEncodingType``), and 12 other places; 1.1 line 1966, 1.2 line
     3782.

     The string encoding description is expanded (character sequence,
     UTF-8/UTF-16); no change in meaning.

123. .. _v1112-201:

     **1112-201** ``.../StringDataEncoding/@encoding`` (in
     ``StringDataEncodingType``), and 1 other places; 1.1 line 2271, 1.2 line
     4109.

     1.2 adds a one-line description of the string encoding attribute.

124. .. _v1112-205:

     **1112-205** ``.../StringDataEncoding/SizeInBits`` (in
     ``SizeInBitsType``), and 1 other places; 1.1 line 2249, 1.2 line 4098.

     1.2 describes fixed-size strings as possibly ending early within their
     buffer; descriptive only at this place.

125. .. _v1112-207:

     **1112-207** ``.../SizeInBits/Fixed``; 1.1 line 2252, 1.2 line 3971.

     1.2 describes Fixed as the simplest, constant-size case; nothing changes.

126. .. _v1112-212:

     **1112-212** ``.../Fixed/FixedValue``; 1.1 line 2610, 1.2 line 3977.

     1.2 says the fixed size is both the storage size and the size in the
     container, which 1.1's fixed size already meant.

127. .. _v1112-214:

     **1112-214** ``.../SizeInBits/LeadingSize`` (in ``LeadingSizeType``); 1.1
     line 2259, 1.2 line 3990.

     1.2 describes leading-size (Pascal) strings and says a termination
     character has no effect beside one; in 1.1 the two were alternatives and
     could not appear together.

128. .. _v1112-216:

     **1112-216** ``.../LeadingSize/@sizeInBitsOfSizeTag`` (in
     ``LeadingSizeType``); 1.1 line 2264, 1.2 line 3953.

     sizeInBitsOfSizeTag goes from positiveInteger to long of at least 1,
     default 16 in both.

129. .. _v1112-217:

     **1112-217** ``.../SizeInBits/TerminationChar``; 1.1 line 2253, 1.2 line
     3985.

     1.2 rewords the termination character and says null is its default; in 1.1
     the element's content was always given, so no default arises.

130. .. _v1112-218:

     **1112-218** ``.../StringDataEncoding/Variable`` (in
     ``StringDataEncodingType``), and 1 other places; 1.2 line 4103.

     Variable string element added in 1.2; not in 1.1 documents.

131. .. _v1112-219:

     **1112-219** ``.../AbsoluteTimeArgumentType/ReferenceTime`` (in
     ``ReferenceTimeType``), and 3 other places; 1.1 line 1975, 1.2 line 3150.

     1.2 adds a description of the time type's reference (epoch or offset).

132. .. _v1112-220:

     **1112-220** ``.../ReferenceTime/Epoch``; 1.1 line 2904, 1.2 line 5181.

     1.2 describes how an epoch may be written and lists the named epochs; the
     value set itself is a separate (type) difference.

133. .. _v1112-221:

     **1112-221** ``.../ReferenceTime/Epoch``; 1.1 line 2904, 1.2 line 5181.

     Epoch adds dateTime and J2000, UNIX and GPS; 1.1's date and TAI keep their
     meaning.

     Related issue: `contradictory 40 <xtce-issues.html#contradictory-40>`__.

134. .. _v1112-222:

     **1112-222** ``.../ArgumentTypeSet/AggregateArgumentType`` (in
     ``AggregateArgumentType``), and 1 other places; 1.1 line 943, 1.2 line
     1689.

     1.2 greatly expands the aggregate argument description (C-struct analogy,
     packed contiguous members, dot addressing); it describes how 1.1
     aggregates already worked.

135. .. _v1112-224:

     **1112-224** ``.../AggregateArgumentType/MemberList`` (in
     ``MemberListType``), and 1 other places; 1.1 line 1885, 1.2 line 3027.

     1.2 says aggregate members are ordered and contiguous, as 1.1's ordered
     member list already implied.

136. .. _v1112-228:

     **1112-228** ``.../Member/@initialValue`` (in ``MemberType``); 1.2 line
     3525.

     Aggregate members gain an optional initialValue; absent means the type's
     own, as in 1.1.

137. .. _v1112-229:

     **1112-229** ``.../Member/@shortDescription`` (in ``MemberType``), and 1
     other places; 1.2 line 4506.

     Aggregate members gain an optional shortDescription; descriptive.

138. .. _v1112-230:

     **1112-230** ``.../Member/@typeRef`` (in ``MemberType``); 1.1 line 1898,
     1.2 line 3524.

     Member typeRef gains the 1.2 path pattern; every resolvable 1.1 reference
     still matches.

139. .. _v1112-231:

     **1112-231** ``.../MemberList/Member`` (in ``MemberType``); 1.1 line 1891,
     1.2 line 3539.

     Aggregate Member gains optional LongDescription, AliasSet and
     AncillaryDataSet; descriptive.

140. .. _v1112-232:

     **1112-232** ``.../Member/AliasSet`` (in ``MemberType``); 1.2 line 4495.

     AliasSet added to Member.

141. .. _v1112-233:

     **1112-233** ``.../Member/AncillaryDataSet`` (in ``MemberType``); 1.2 line
     4500.

     AncillaryDataSet added to Member.

142. .. _v1112-234:

     **1112-234** ``.../Member/LongDescription`` (in ``MemberType``); 1.2 line
     4490.

     LongDescription added to Member.

143. .. _v1112-235:

     **1112-235** ``.../ArgumentTypeSet/ArrayArgumentType`` (in
     ``ArrayArgumentType``); 1.1 line 942, 1.2 line 1684.

     The array argument description is reworded and expanded; nothing changes.

144. .. _v1112-237:

     **1112-237** ``.../ArrayArgumentType/@arrayTypeRef`` (in
     ``ArrayArgumentType``), and 1 other places; 1.1 line 1914, 1.2 line 3042.

     arrayTypeRef gains the 1.2 path pattern; every resolvable 1.1 reference
     still matches.

145. .. _v1112-238:

     **1112-238** ``.../ArrayArgumentType/@arrayTypeRef`` (in
     ``ArrayArgumentType``), and 1 other places; 1.1 line 1914, 1.2 line 3042.

     1.2 describes arrayTypeRef as naming the element type; nothing changes.

146. .. _v1112-242:

     **1112-242** ``.../ArgumentTypeSet/BinaryArgumentType`` (in
     ``BinaryArgumentType``); 1.1 line 917, 1.2 line 1659.

     The binary argument description is expanded (blob type, optional transform
     algorithms); nothing changes.

147. .. _v1112-244:

     **1112-244** ``.../BinaryArgumentType/@baseType`` (in
     ``BinaryArgumentType``), and 11 other places; 1.1 line 1940, 1.2 line
     3129.

     baseType gains the 1.2 path pattern; every resolvable 1.1 reference still
     matches.

148. .. _v1112-245:

     **1112-245** ``.../BinaryArgumentType/@initialValue`` (in
     ``BinaryArgumentType``), and 1 other places; 1.1 line 1987, 1.2 line 3196.

     1.2 says a binary argument's initial value is in calibrated form; for
     binary that is the same as raw.

149. .. _v1112-246:

     **1112-246** ``.../ArgumentTypeSet/BinaryArgumentType`` (in
     ``BinaryArgumentType``), and 1 other places; 1.1 line 917, 1.2 line 1659.

     BinaryArgumentType's UnitSet goes from required to optional; 1.1 documents
     have one.

150. .. _v1112-247:

     **1112-247** ``.../BinaryArgumentType/BinaryDataEncoding`` (in
     ``ArgumentBinaryDataEncodingType``), and 5 other places; 1.1 line 1934,
     1.2 line 3107.

     The binary encoding description is reworded (pass-through with optional
     custom transform); same meaning.

151. .. _v1112-249:

     **1112-249** ``.../BinaryDataEncoding/FromBinaryTransformAlgorithm`` (in
     ``ArgumentInputAlgorithmType``); 1.1 line 1484, 1.2 line 1467.

     The transform algorithm annotation now says it is the argument variant of
     the input algorithm type; same meaning.

152. .. _v1112-250:

     **1112-250** ``.../FromBinaryTransformAlgorithm/InputSet`` (in
     ``ArgumentInputSetType``); 1.1 line 1491, 1.2 line 1474.

     1.2 adds a description of the algorithm's input set; nothing changes.

153. .. _v1112-254:

     **1112-254** ``.../InputSet/InputArgumentInstanceRef`` (in
     ``ArgumentInputSetType``); 1.2 line 1493.

     InputArgumentInstanceRef added; not in 1.1 documents.

154. .. _v1112-255:

     **1112-255** ``.../InputSet/InputParameterInstanceRef`` (in
     ``InputParameterInstanceRefType``); 1.1 line 1494, 1.2 line 1488.

     1.2 adds a description of a parameter input to the algorithm; nothing
     changes.

155. .. _v1112-256:

     **1112-256** ``.../BinaryDataEncoding/SizeInBits`` (in
     ``ArgumentIntegerValueType``); 1.1 line 2605, 1.2 line 4649.

     1.2 notes the size value is the argument variant of the integer value
     type; nothing changes.

156. .. _v1112-257:

     **1112-257** ``.../SizeInBits/DiscreteLookupList`` (in
     ``ArgumentDiscreteLookupListType``), and 2 other places; 1.1 line 2630,
     1.2 line 4664.

     1.1's 'use the first match' sentence is dropped here, but 1.2's
     DiscreteLookupListType annotation says the table is evaluated first to
     last with the first true condition winning, so the meaning is kept.

157. .. _v1112-259:

     **1112-259** ``.../DiscreteLookupList/DiscreteLookup`` (in
     ``ArgumentDiscreteLookupType``); 1.1 line 2636, 1.2 line 1436.

     1.2 adds a description of a discrete lookup condition; nothing changes.

158. .. _v1112-261:

     **1112-261** ``.../DiscreteLookup/BooleanExpression`` (in
     ``ArgumentBooleanExpressionType``); 1.1 line 2353, 1.2 line 1528.

     The boolean expression annotation now says it is the argument variant;
     same meaning.

159. .. _v1112-262:

     **1112-262** ``.../BooleanExpression/ANDedConditions`` (in
     ``ArgumentANDedConditionsType``), and 1 other places; 1.1 line 2359, 1.2
     line 1538.

     1.1's remark about ORed groups being evaluated first is dropped; the
     nesting of the XML already fixes the grouping, so the result is the same.

160. .. _v1112-264:

     **1112-264** ``.../ANDedConditions/Condition`` (in
     ``ArgumentComparisonCheckType``), and 1 other places; 1.1 line 2341, 1.2
     line 1557.

     The condition annotation is reworded as the argument variant of the
     comparison check; same meaning.

161. .. _v1112-266:

     **1112-266** ``.../ANDedConditions/Condition`` (in
     ``ArgumentComparisonCheckType``); 1.1 line 2341, 1.2 line 1557.

     An argument-context Condition may also name arguments in 1.2; 1.1
     conditions on parameters keep their meaning.

162. .. _v1112-267:

     **1112-267** ``.../Condition/ArgumentInstanceRef`` (in
     ``ArgumentComparisonCheckType``); 1.2 line 1371.

     ArgumentInstanceRef added in Condition.

163. .. _v1112-269:

     **1112-269** ``.../ANDedConditions/ORedConditions`` (in
     ``ArgumentORedConditionsType``), and 1 other places; 1.1 line 2342, 1.2
     line 1562.

     1.1's remark about ANDed groups being evaluated first is dropped; the XML
     nesting fixes the grouping, so the result is the same.

164. .. _v1112-271:

     **1112-271** ``.../BooleanExpression/Condition`` (in
     ``ArgumentComparisonCheckType``); 1.1 line 2358, 1.2 line 1533.

     1.2 adds a description of a condition inside a boolean expression; nothing
     changes.

165. .. _v1112-272:

     **1112-272** ``.../DiscreteLookup/Comparison`` (in
     ``ArgumentComparisonType``), and 1 other places; 1.1 line 2687, 1.2 line
     1597.

     1.1's comparison text (radix prefixes, truncation to the parameter's bit
     size) is dropped at this argument-side place, but 1.2 calls the type
     identical to ComparisonType, whose 1.2 annotation still carries that text.

     Related issue: `contradictory 46 <xtce-issues.html#contradictory-46>`__.

166. .. _v1112-274:

     **1112-274** ``.../Comparison/@comparisonOperator`` (in
     ``ArgumentComparisonType``); 1.1 line 2403, 1.2 line 1347.

     1.2 notes equality is the usual default operator, matching 1.1's schema
     default.

167. .. _v1112-275:

     **1112-275** ``.../Comparison/@instance`` (in ``ArgumentComparisonType``);
     1.1 line 680.

     Comparison's instance attribute moves into a ParameterInstanceRef child in
     1.2's ArgumentComparisonType, with the same default 0.

168. .. _v1112-276:

     **1112-276** ``.../Comparison/@parameterRef`` (in
     ``ArgumentComparisonType``), and 1 other places; 1.1 line 689.

     Comparison's parameterRef moves into a ParameterInstanceRef child.

169. .. _v1112-277:

     **1112-277** ``.../Comparison/@useCalibratedValue`` (in
     ``ArgumentComparisonType``); 1.1 line 681.

     Comparison's useCalibratedValue moves into the ParameterInstanceRef child,
     default true in both.

170. .. _v1112-279:

     **1112-279** ``.../DiscreteLookup/Comparison`` (in
     ``ArgumentComparisonType``); 1.1 line 2687, 1.2 line 1597.

     Comparison in an argument type's size lookup becomes a choice of
     ParameterInstanceRef or ArgumentInstanceRef child carrying what 1.1 put in
     attributes; same meaning.

171. .. _v1112-280:

     **1112-280** ``.../Comparison/ArgumentInstanceRef`` (in
     ``ArgumentComparisonType``); 1.2 line 1341.

     ArgumentInstanceRef added to the argument Comparison.

172. .. _v1112-281:

     **1112-281** ``.../Comparison/ParameterInstanceRef`` (in
     ``ArgumentComparisonType``); 1.2 line 1336.

     ParameterInstanceRef child added to the argument Comparison, holding what
     1.1's attributes held.

173. .. _v1112-282:

     **1112-282** ``.../DiscreteLookup/ComparisonList`` (in
     ``ArgumentComparisonListType``); 1.1 line 2696, 1.2 line 1405.

     The comparison list annotation now says it is the argument variant; same
     meaning.

174. .. _v1112-283:

     **1112-283** ``.../SizeInBits/DynamicValue`` (in
     ``ArgumentDynamicValueType``), and 2 other places; 1.1 line 2611, 1.2 line
     4659.

     1.2 adds a description of a dynamic value taken from an argument or
     parameter; nothing changes.

175. .. _v1112-285:

     **1112-285** ``.../SizeInBits/DynamicValue`` (in
     ``ArgumentDynamicValueType``); 1.1 line 2611, 1.2 line 4659.

     DynamicValue in an argument type may also name an argument in 1.2;
     parameter references unchanged.

176. .. _v1112-286:

     **1112-286** ``.../DynamicValue/ArgumentInstanceRef`` (in
     ``ArgumentDynamicValueType``); 1.2 line 1449.

     ArgumentInstanceRef added to DynamicValue.

177. .. _v1112-287:

     **1112-287** ``.../BinaryArgumentType/StringDataEncoding`` (in
     ``ArgumentStringDataEncodingType``); 1.1 line 2242, 1.2 line 4065.

     The string encoding annotation now says it is the argument variant; same
     meaning.

178. .. _v1112-288:

     **1112-288** ``.../BinaryArgumentType/UnitSet`` (in ``UnitSetType``), and
     5 other places; 1.1 line 1926, 1.2 line 3101.

     1.2 adds a description of the unit set (ordered unit expression); nothing
     changes.

179. .. _v1112-290:

     **1112-290** ``.../UnitSet/Unit`` (in ``UnitType``); 1.1 line 1929, 1.2
     line 3617.

     The unit annotation is expanded; nothing changes.

180. .. _v1112-292:

     **1112-292** ``.../Unit/@description`` (in ``UnitType``); 1.1 line 2963,
     1.2 line 5297.

     Unit description's type written differently; same string type.

181. .. _v1112-293:

     **1112-293** ``.../Unit/@description`` (in ``UnitType``); 1.1 line 2963,
     1.2 line 5297.

     1.2 adds a description of the unit description attribute.

182. .. _v1112-294:

     **1112-294** ``.../Unit/@factor`` (in ``UnitType``); 1.1 line 2962, 1.2
     line 5292.

     1.2 explains the factor attribute; 1.1 already had it with the same
     default.

183. .. _v1112-295:

     **1112-295** ``.../Unit/@form`` (in ``UnitType``); 1.2 line 5302.

     Unit gains form, default calibrated; 1.1 units described the engineering
     value, so the default matches, and units are descriptive.

184. .. _v1112-296:

     **1112-296** ``.../Unit/@power`` (in ``UnitType``); 1.1 line 2961, 1.2
     line 5287.

     Unit power goes from decimal to double; descriptive, same values in
     practice.

185. .. _v1112-297:

     **1112-297** ``.../Unit/@power`` (in ``UnitType``); 1.1 line 2961, 1.2
     line 5287.

     1.2 explains the power attribute; 1.1 already had it with the same
     default.

186. .. _v1112-298:

     **1112-298** ``.../ArgumentTypeSet/BooleanArgumentType`` (in
     ``BooleanArgumentType``); 1.1 line 939, 1.2 line 1669.

     The boolean argument description is expanded (two values, mapped strings);
     nothing changes.

187. .. _v1112-300:

     **1112-300** ``.../BooleanArgumentType/@initialValue`` (in
     ``BooleanArgumentType``), and 1 other places; 1.1 line 2001, 1.2 line
     3224.

     The boolean initial value annotation is reworded; same meaning.

188. .. _v1112-301:

     **1112-301** ``.../BooleanArgumentType/@oneStringValue`` (in
     ``BooleanArgumentType``), and 1 other places; 1.1 line 2007, 1.2 line
     3230.

     1.2 states in prose the oneStringValue default of True, as 1.1's schema
     default already did.

     Related issue: `contradictory 39 <xtce-issues.html#contradictory-39>`__.

189. .. _v1112-302:

     **1112-302** ``.../BooleanArgumentType/@zeroStringValue`` (in
     ``BooleanArgumentType``), and 1 other places; 1.1 line 2008, 1.2 line
     3235.

     1.2 states in prose the zeroStringValue default of False, as 1.1's schema
     default already did.

     Related issue: `contradictory 39 <xtce-issues.html#contradictory-39>`__.

190. .. _v1112-303:

     **1112-303** ``.../ArgumentTypeSet/EnumeratedArgumentType`` (in
     ``EnumeratedArgumentType``); 1.1 line 895, 1.2 line 1649.

     The enumerated argument description is reworded; nothing changes.

191. .. _v1112-305:

     **1112-305** ``.../EnumeratedArgumentType/@initialValue`` (in
     ``EnumeratedArgumentType``), and 1 other places; 1.1 line 2027, 1.2 line
     3334.

     1.2 adds that an enumerated initial value is a label from the list; 1.1's
     calibrated form for an enumeration is already the label.

192. .. _v1112-306:

     **1112-306** ``.../ArgumentTypeSet/EnumeratedArgumentType`` (in
     ``EnumeratedArgumentType``); 1.1 line 895, 1.2 line 1649.

     EnumeratedArgumentType's UnitSet goes from required to optional.

193. .. _v1112-308:

     **1112-308** ``.../EnumerationList/Enumeration`` (in
     ``ValueEnumerationType``); 1.1 line 2965, 1.2 line 5319.

     The enumeration entry annotation is reworded; same meaning.

194. .. _v1112-309:

     **1112-309** ``.../Enumeration/@label`` (in ``ValueEnumerationType``); 1.1
     line 2970, 1.2 line 5333.

     1.2 adds a description of the label attribute.

195. .. _v1112-310:

     **1112-310** ``.../Enumeration/@maxValue`` (in ``ValueEnumerationType``);
     1.2 line 5328.

     Enumeration gains maxValue for ranges; absent means a single value, as in
     1.1.

196. .. _v1112-311:

     **1112-311** ``.../Enumeration/@shortDescription`` (in
     ``ValueEnumerationType``); 1.2 line 5338.

     Enumeration gains a shortDescription; descriptive.

197. .. _v1112-312:

     **1112-312** ``.../Enumeration/@value`` (in ``ValueEnumerationType``); 1.1
     line 2969, 1.2 line 5323.

     1.2 says an enumeration's value is the raw value; 1.1 did not say, and
     whether labels match the raw or calibrated value when a calibrator is
     present stays open in every version.

     Related issue: `undefined 16 <xtce-issues.html#undefined-16>`__.

198. .. _v1112-313:

     **1112-313** ``.../ArgumentTypeSet/FloatArgumentType`` (in
     ``FloatArgumentType``); 1.1 line 918, 1.2 line 1664.

     1.2 adds a float argument description; nothing changes.

199. .. _v1112-315:

     **1112-315** ``.../FloatArgumentType/@initialValue`` (in
     ``FloatArgumentType``); 1.1 line 2048, 1.2 line 3384.

     The float initial value annotation is reworded; same meaning.

200. .. _v1112-316:

     **1112-316** ``.../FloatArgumentType/@sizeInBits`` (in
     ``FloatArgumentType``), and 1 other places; 1.1 line 2053, 1.2 line 3389.

     FloatArgumentType sizeInBits keeps 32, 64 and 128 on a different base
     type.

201. .. _v1112-317:

     **1112-317** ``.../FloatArgumentType/@sizeInBits`` (in
     ``FloatArgumentType``), and 3 other places; 1.1 line 2053, 1.2 line 3389.

     1.2 says a float type's sizeInBits is only a hint for the engineering
     type's size; descriptive.

202. .. _v1112-320:

     **1112-320** ``.../FloatArgumentType/ToString`` (in ``ToStringType``), and
     3 other places; 1.1 line 2095, 1.2 line 3378.

     1.2 adds a description of ToString as a display aid.

203. .. _v1112-321:

     **1112-321** ``.../ToString/@name`` (in ``ToStringType``); 1.1 line 2825.

     *Descriptive.* ToString's optional name has no 1.2 place; descriptive.

204. .. _v1112-322:

     **1112-322** ``.../ToString/@shortDescription`` (in ``ToStringType``); 1.1
     line 2490.

     *Descriptive.* ToString's shortDescription has no 1.2 place.

205. .. _v1112-324:

     **1112-324** ``.../ToString/AliasSet`` (in ``ToStringType``); 1.1 line
     2468.

     *Descriptive.* ToString's AliasSet has no 1.2 place.

206. .. _v1112-325:

     **1112-325** ``.../ToString/AncillaryDataSet`` (in ``ToStringType``); 1.1
     line 2469.

     *Descriptive.* ToString's AncillaryDataSet has no 1.2 place.

207. .. _v1112-326:

     **1112-326** ``.../ToString/LongDescription`` (in ``ToStringType``); 1.1
     line 2463.

     *Descriptive.* ToString's LongDescription has no 1.2 place.

208. .. _v1112-327:

     **1112-327** ``.../ToString/NumberFormat`` (in ``NumberFormatType``); 1.1
     line 2784, 1.2 line 4160.

     1.2 adds a description of NumberFormat (display of numbers).

209. .. _v1112-329:

     **1112-329** ``.../NumberFormat/@maximumFractionDigits`` (in
     ``NumberFormatType``); 1.1 line 2788, 1.2 line 5048.

     NumberFormat maximumFractionDigits goes from nonNegativeInteger to
     non-negative long; same values in practice.

210. .. _v1112-330:

     **1112-330** ``.../NumberFormat/@maximumFractionDigits`` (in
     ``NumberFormatType``); 1.1 line 2788, 1.2 line 5048.

     1.2 says no maximum fraction digits means no limit; display only, and 1.1
     had no default either.

211. .. _v1112-331:

     **1112-331** ``.../NumberFormat/@maximumIntegerDigits`` (in
     ``NumberFormatType``); 1.1 line 2790, 1.2 line 5058.

     NumberFormat maximumIntegerDigits goes from nonNegativeInteger to
     non-negative long; same values in practice.

212. .. _v1112-332:

     **1112-332** ``.../NumberFormat/@maximumIntegerDigits`` (in
     ``NumberFormatType``); 1.1 line 2790, 1.2 line 5058.

     1.2 says no maximum integer digits means no limit; display only, and 1.1
     had no default either.

213. .. _v1112-333:

     **1112-333** ``.../NumberFormat/@minimumFractionDigits`` (in
     ``NumberFormatType``); 1.1 line 2787, 1.2 line 5043.

     minimumFractionDigits gains default 0. 1.1 calls NumberFormat Java style
     and leaves the attribute's absence to that; 1.2's default is the Java
     NumberFormat default, and the attribute only affects display.

214. .. _v1112-334:

     **1112-334** ``.../NumberFormat/@minimumFractionDigits`` (in
     ``NumberFormatType``); 1.1 line 2787, 1.2 line 5043.

     NumberFormat minimumFractionDigits goes from nonNegativeInteger to
     non-negative long; same values in practice.

215. .. _v1112-335:

     **1112-335** ``.../NumberFormat/@minimumFractionDigits`` (in
     ``NumberFormatType``); 1.1 line 2787, 1.2 line 5043.

     1.2 gives minimumFractionDigits a stated default of 0, where 1.1 left it
     to the implementation; display only.

216. .. _v1112-336:

     **1112-336** ``.../NumberFormat/@minimumIntegerDigits`` (in
     ``NumberFormatType``); 1.1 line 2789, 1.2 line 5053.

     minimumIntegerDigits gains default 1. 1.1 calls NumberFormat Java style
     and leaves the attribute's absence to that; 1.2's default is the Java
     NumberFormat default, and the attribute only affects display.

217. .. _v1112-337:

     **1112-337** ``.../NumberFormat/@minimumIntegerDigits`` (in
     ``NumberFormatType``); 1.1 line 2789, 1.2 line 5053.

     NumberFormat minimumIntegerDigits goes from nonNegativeInteger to
     non-negative long; same values in practice.

218. .. _v1112-338:

     **1112-338** ``.../NumberFormat/@minimumIntegerDigits`` (in
     ``NumberFormatType``); 1.1 line 2789, 1.2 line 5053.

     1.2 gives minimumIntegerDigits a stated default of 1, where 1.1 left it to
     the implementation; display only.

219. .. _v1112-339:

     **1112-339** ``.../NumberFormat/@negativePrefix`` (in
     ``NumberFormatType``); 1.1 line 2793, 1.2 line 5073.

     1.2 describes negativePrefix and its '-' default, which 1.1's schema
     default already gave.

220. .. _v1112-340:

     **1112-340** ``.../NumberFormat/@negativeSuffix`` (in
     ``NumberFormatType``); 1.1 line 2791, 1.2 line 5063.

     negativeSuffix gains default empty. 1.1 calls NumberFormat Java style and
     leaves the attribute's absence to that; 1.2's default is the Java
     NumberFormat default, and the attribute only affects display.

221. .. _v1112-341:

     **1112-341** ``.../NumberFormat/@negativeSuffix`` (in
     ``NumberFormatType``); 1.1 line 2791, 1.2 line 5063.

     1.2 describes negativeSuffix with no default suffix; 1.1 had none either;
     display only.

222. .. _v1112-342:

     **1112-342** ``.../NumberFormat/@notation`` (in ``NumberFormatType``); 1.1
     line 2796, 1.2 line 5088.

     1.2 describes notation and its default 'normal', as 1.1's schema default
     already gave.

223. .. _v1112-343:

     **1112-343** ``.../NumberFormat/@numberBase`` (in ``NumberFormatType``);
     1.1 line 2786, 1.2 line 5038.

     numberBase gains default Decimal. 1.1 calls NumberFormat Java style and
     leaves the attribute's absence to that; 1.2's default is the Java
     NumberFormat default, and the attribute only affects display.

224. .. _v1112-344:

     **1112-344** ``.../NumberFormat/@numberBase`` (in ``NumberFormatType``);
     1.1 line 2786, 1.2 line 5038.

     1.2 gives numberBase a stated default of base 10, where 1.1 gave none;
     display only.

225. .. _v1112-345:

     **1112-345** ``.../NumberFormat/@positivePrefix`` (in
     ``NumberFormatType``); 1.1 line 2794, 1.2 line 5078.

     positivePrefix gains default empty. 1.1 calls NumberFormat Java style and
     leaves the attribute's absence to that; 1.2's default is the Java
     NumberFormat default, and the attribute only affects display.

226. .. _v1112-346:

     **1112-346** ``.../NumberFormat/@positivePrefix`` (in
     ``NumberFormatType``); 1.1 line 2794, 1.2 line 5078.

     1.2 describes positivePrefix with no default prefix; 1.1 had none either;
     display only.

227. .. _v1112-347:

     **1112-347** ``.../NumberFormat/@positiveSuffix`` (in
     ``NumberFormatType``); 1.1 line 2792, 1.2 line 5068.

     positiveSuffix gains default empty. 1.1 calls NumberFormat Java style and
     leaves the attribute's absence to that; 1.2's default is the Java
     NumberFormat default, and the attribute only affects display.

228. .. _v1112-348:

     **1112-348** ``.../NumberFormat/@positiveSuffix`` (in
     ``NumberFormatType``); 1.1 line 2792, 1.2 line 5068.

     1.2 describes positiveSuffix with no default suffix; 1.1 had none either;
     display only.

229. .. _v1112-354:

     **1112-354** ``.../FloatArgumentType/ValidRangeSet`` (in
     ``ValidFloatRangeSetType``), and 1 other places; 1.1 line 923, 1.2 line
     1901.

     The valid range set annotation is reworded (one range common, several
     allowed); same meaning.

230. .. _v1112-356:

     **1112-356** ``.../ValidRangeSet/@validRangeAppliesToCalibrated`` (in
     ``ValidFloatRangeSetType``), and 1 other places; 1.1 line 931, 1.2 line
     3635.

     1.2 explains that valid ranges are in calibrated values by default,
     matching 1.1's schema default of true.

231. .. _v1112-357:

     **1112-357** ``.../ValidRangeSet/ValidRange`` (in ``FloatRangeType``), and
     1 other places; 1.1 line 929, 1.2 line 3629.

     1.2 says that with several ranges a value is valid if any range holds; 1.1
     did not say, but intersecting several ranges would be pointless, so the
     union is the only sensible 1.1 reading.

232. .. _v1112-359:

     **1112-359** ``.../ValidRange/@maxExclusive`` (in ``FloatRangeType``), and
     1 other places; 1.1 line 3055, 1.2 line 5708.

     1.2 adds a description of maxExclusive.

233. .. _v1112-360:

     **1112-360** ``.../ValidRange/@maxInclusive`` (in ``FloatRangeType``), and
     1 other places; 1.1 line 3054, 1.2 line 5703.

     1.2 adds a description of maxInclusive.

234. .. _v1112-361:

     **1112-361** ``.../ValidRange/@minExclusive`` (in ``FloatRangeType``), and
     1 other places; 1.1 line 3053, 1.2 line 5698.

     1.2 adds a description of minExclusive.

235. .. _v1112-362:

     **1112-362** ``.../ValidRange/@minInclusive`` (in ``FloatRangeType``), and
     1 other places; 1.1 line 3052, 1.2 line 5693.

     1.2 adds a description of minInclusive.

236. .. _v1112-363:

     **1112-363** ``.../ArgumentTypeSet/IntegerArgumentType`` (in
     ``IntegerArgumentType``); 1.1 line 896, 1.2 line 1654.

     1.2 adds an integer argument description; nothing changes.

237. .. _v1112-365:

     **1112-365** ``.../IntegerArgumentType/@initialValue`` (in
     ``IntegerArgumentType``), and 1 other places; 1.1 line 2078, 1.2 line
     3452.

     The integer initial value annotation is reworded; same meaning.

238. .. _v1112-366:

     **1112-366** ``.../IntegerArgumentType/@signed`` (in
     ``IntegerArgumentType``), and 1 other places; 1.1 line 2084, 1.2 line
     3462.

     1.2 explains the signed flag (engineering type, default true), matching
     1.1's schema default.

239. .. _v1112-368:

     **1112-368** ``.../ValidRangeSet/ValidRange`` (in ``IntegerRangeType``);
     1.1 line 3082, 1.2 line 5714.

     The integer range annotation is reworded; same meaning.

240. .. _v1112-370:

     **1112-370** ``.../ValidRange/@maxInclusive`` (in ``IntegerRangeType``),
     and 1 other places; 1.1 line 3087, 1.2 line 5723.

     1.2 adds a description of the integer maxInclusive.

241. .. _v1112-372:

     **1112-372** ``.../ValidRange/@minInclusive`` (in ``IntegerRangeType``),
     and 1 other places; 1.1 line 3086, 1.2 line 5718.

     1.2 adds a description of the integer minInclusive.

242. .. _v1112-373:

     **1112-373** ``.../ArgumentTypeSet/RelativeTimeAgumentType`` (in
     ``RelativeTimeArgumentType``); 1.1 line 940, 1.2 line 1674.

     The relative time argument description drops 1.1's text on the xs:duration
     form and adds a general one; the value form is a separate (type)
     difference.

243. .. _v1112-375:

     **1112-375** ``.../ArgumentTypeSet/StringArgumentType`` (in
     ``StringArgumentType``); 1.1 line 894, 1.2 line 1644.

     The string argument description is reworded; nothing changes.

244. .. _v1112-377:

     **1112-377** ``.../ArgumentTypeSet/StringArgumentType`` (in
     ``StringArgumentType``); 1.1 line 894, 1.2 line 1644.

     UnitSet goes from required (it may be empty) to optional; an absent
     UnitSet and an empty one both mean no units, so nothing else changes.

245. .. _v1112-378:

     **1112-378** ``.../CommandMetaData/CommandContainerSet`` (in
     ``CommandContainerSetType``); 1.1 line 197, 1.2 line 170.

     The command container set description is reworded; same meaning.

246. .. _v1112-379:

     **1112-379** ``.../CommandContainerSet/CommandContainer`` (in
     ``SequenceContainerType``); 1.1 line 321, 1.2 line 604.

     1.2 rewords the sequence-container description; inheritance still puts the
     base's entries first and a child entry without a location still follows
     them.

     Related issue: `contradictory 22 <xtce-issues.html#contradictory-22>`__.

247. .. _v1112-380:

     **1112-380** ``.../CommandContainer/@abstract`` (in
     ``SequenceContainerType``); 1.1 line 351, 1.2 line 622.

     abstract gains an explicit default of false; a 1.1 container without it
     was already not abstract.

248. .. _v1112-381:

     **1112-381** ``.../CommandContainer/@abstract`` (in
     ``SequenceContainerType``); 1.1 line 351, 1.2 line 622.

     1.2 adds a description of abstract containers; 1.1 already allowed
     abstract bases.

     Related issue: `contradictory 22 <xtce-issues.html#contradictory-22>`__.

249. .. _v1112-382:

     **1112-382** ``.../CommandContainer/@idlePattern`` (in
     ``SequenceContainerType``); 1.1 line 352, 1.2 line 627.

     1.2 adds only a remark that idlePattern is uncommon.

     Related issue: `contradictory 21 <xtce-issues.html#contradictory-21>`__.

250. .. _v1112-383:

     **1112-383** ``.../CommandContainer/BaseContainer`` (in
     ``BaseContainerType``), and 1 other places; 1.1 line 329, 1.2 line 616.

     1.2 documents BaseContainer and its RestrictionCriteria; no change in what
     inheritance means.

251. .. _v1112-385:

     **1112-385** ``.../BaseContainer/@containerRef`` (in
     ``BaseContainerType``), and 1 other places; 1.1 line 347, 1.2 line 416.

     1.2 documents containerRef as the extended container, as 1.1 used it.

252. .. _v1112-386:

     **1112-386** ``.../CommandContainer/BaseContainer`` (in
     ``BaseContainerType``); 1.1 line 329, 1.2 line 616.

     RestrictionCriteria in a BaseContainer becomes optional; a 1.1 document
     always has it, with the same meaning.

253. .. _v1112-389:

     **1112-389** ``.../RestrictionCriteria/NextContainer`` (in
     ``ContainerRefType``), and 1 other places; 1.1 line 340, 1.2 line 815.

     1.2 adds that NextContainer names the container that must follow in the
     stream.

     Related issue: `contradictory 18 <xtce-issues.html#contradictory-18>`__.

254. .. _v1112-390:

     **1112-390** ``.../CommandContainer/DefaultRateInStream`` (in
     ``RateInStreamType``); 1.1 line 576, 1.2 line 757.

     1.2 explains DefaultRateInStream more fully; it remains informative only.

255. .. _v1112-391:

     **1112-391** ``.../DefaultRateInStream/@basis`` (in ``RateInStreamType``),
     and 1 other places; 1.1 line 580, 1.2 line 761.

     1.2 adds a description of basis.

256. .. _v1112-392:

     **1112-392** ``.../DefaultRateInStream/@maximumValue`` (in
     ``RateInStreamType``), and 1 other places; 1.1 line 589, 1.2 line 771.

     1.2 adds a description of maximumValue.

257. .. _v1112-393:

     **1112-393** ``.../DefaultRateInStream/@minimumValue`` (in
     ``RateInStreamType``), and 1 other places; 1.1 line 588, 1.2 line 766.

     1.2 adds a description of minimumValue.

258. .. _v1112-394:

     **1112-394** ``.../CommandContainer/EntryList`` (in ``EntryListType``),
     and 1 other places; 1.1 line 328, 1.2 line 611.

     1.2 adds a description of EntryList.

259. .. _v1112-395:

     **1112-395** ``.../EntryList/ArrayParameterRefEntry`` (in
     ``ArrayParameterRefEntryType``), and 1 other places; 1.1 line 465, 1.2
     line 528.

     1.2 rewords ArrayParameterRefEntry, adding that a whole array may be
     accepted from a ParameterRefEntry by a tolerant reader and that dimension
     counts must match the type.

     Related issue: `contradictory 58 <xtce-issues.html#contradictory-58>`__.

260. .. _v1112-398:

     **1112-398** ``.../ArrayParameterRefEntry/@shortDescription`` (in
     ``ArrayParameterRefEntryType``), and 16 other places; 1.2 line 666.

     An optional shortDescription is added to entries; older documents have
     none.

261. .. _v1112-399:

     **1112-399** ``.../EntryList/ArrayParameterRefEntry`` (in
     ``ArrayParameterRefEntryType``); 1.1 line 465, 1.2 line 528.

     The array entry gains optional TimeAssociation and AncillaryDataSet, and
     its DimensionList becomes optional; a 1.1 entry always has one.

     Related issue: `contradictory 58 <xtce-issues.html#contradictory-58>`__.

262. .. _v1112-400:

     **1112-400** ``.../ArrayParameterRefEntry/AncillaryDataSet`` (in
     ``ArrayParameterRefEntryType``), and 1 other places; 1.2 line 660.

     An optional AncillaryDataSet is added here; an older document has none,
     and having none means nothing new.

263. .. _v1112-401:

     **1112-401** ``.../ArrayParameterRefEntry/DimensionList`` (in
     ``DimensionListType``), and 2 other places; 1.1 line 544, 1.2 line 377.

     1.2 adds that a subsetting DimensionList is smaller than the type's
     dimensions.

     Related issue: `contradictory 58 <xtce-issues.html#contradictory-58>`__.

264. .. _v1112-405:

     **1112-405** ``.../ArrayParameterRefEntry/IncludeCondition`` (in
     ``MatchCriteriaType``), and 16 other places; 1.1 line 390, 1.2 line 650.

     1.1 states plainly that an entry without IncludeCondition is included;
     1.2's 'otherwise it is always included' garbles that, so 1.1 is the clear
     form of the reading tcs-xtce already takes.

     Related issue: `contradictory 45 <xtce-issues.html#contradictory-45>`__.

265. .. _v1112-408:

     **1112-408** ``.../LocationInContainerInBits/@referenceLocation`` (in
     ``LocationInContainerInBitsType``); 1.1 line 368, 1.2 line 554.

     1.2 drops from this attribute the note that containerEnd and nextEntry
     locate the entry's end, but keeps it on ReferenceLocationType, so the
     meaning is unchanged.

     Related issue: `undefined 28 <xtce-issues.html#undefined-28>`__.

266. .. _v1112-409:

     **1112-409** ``.../ArrayParameterRefEntry/RepeatEntry`` (in
     ``RepeatType``), and 16 other places; 1.1 line 385, 1.2 line 645.

     1.2 drops 'not supplied means no repeat' and adds that repeats are not
     arrays; both are already so.

267. .. _v1112-410:

     **1112-410** ``.../RepeatEntry/Offset`` (in ``IntegerValueType``), and 1
     other places; 1.1 line 2923, 1.2 line 5204.

     1.1 documents Offset as the gap from the last bit of one repeat to the
     first of the next; 1.2 leaves Offset undocumented (the offsetSizeInBits
     attribute is a separate item).

     Related issue: `contradictory 16 <xtce-issues.html#contradictory-16>`__.

268. .. _v1112-413:

     **1112-413** ``.../ArrayParameterRefEntry/TimeAssociation`` (in
     ``ArrayParameterRefEntryType``); 1.2 line 655.

     An optional TimeAssociation on the entry is added; without it the
     parameter's own time association applies, as it did in 1.1.

269. .. _v1112-414:

     **1112-414** ``.../EntryList/ContainerRefEntry`` (in
     ``ContainerRefEntryType``), and 1 other places; 1.1 line 461, 1.2 line
     508.

     1.2 adds a description of ContainerRefEntry.

270. .. _v1112-415:

     **1112-415** ``.../EntryList/ContainerRefEntry`` (in
     ``ContainerRefEntryType``), and 4 other places; 1.1 line 461, 1.2 line
     508.

     Container entries gain optional TimeAssociation and AncillaryDataSet;
     older documents have neither.

271. .. _v1112-416:

     **1112-416** ``.../ContainerRefEntry/AncillaryDataSet`` (in
     ``ContainerRefEntryType``), and 1 other places; 1.2 line 660.

     An optional AncillaryDataSet is added here; an older document has none,
     and having none means nothing new.

272. .. _v1112-417:

     **1112-417** ``.../ContainerRefEntry/TimeAssociation`` (in
     ``ContainerRefEntryType``); 1.2 line 655.

     An optional TimeAssociation on the entry is added; without it the
     parameter's own time association applies, as it did in 1.1.

273. .. _v1112-418:

     **1112-418** ``.../EntryList/ContainerSegmentRefEntry`` (in
     ``ContainerSegmentRefEntryType``), and 1 other places; 1.1 line 462, 1.2
     line 513.

     1.2 adds a description of ContainerSegmentRefEntry.

     Related issue: `contradictory 20 <xtce-issues.html#contradictory-20>`__.

274. .. _v1112-419:

     **1112-419** ``.../ContainerSegmentRefEntry/@order`` (in
     ``ContainerSegmentRefEntryType``), and 5 other places; 1.1 line 507, 1.2
     line 476.

     The type changes from an unbounded XML integer to a 64-bit long with the
     same lower bound; only values beyond 2^63-1, which no real document needs,
     are lost.

275. .. _v1112-420:

     **1112-420** ``.../ContainerSegmentRefEntry/AncillaryDataSet`` (in
     ``ContainerSegmentRefEntryType``), and 1 other places; 1.2 line 660.

     An optional AncillaryDataSet is added here; an older document has none,
     and having none means nothing new.

276. .. _v1112-421:

     **1112-421** ``.../ContainerSegmentRefEntry/TimeAssociation`` (in
     ``ContainerSegmentRefEntryType``); 1.2 line 655.

     An optional TimeAssociation on the entry is added; without it the
     parameter's own time association applies, as it did in 1.1.

277. .. _v1112-422:

     **1112-422** ``.../EntryList/IndirectParameterRefEntry`` (in
     ``IndirectParameterRefEntryType``), and 1 other places; 1.1 line 464, 1.2
     line 523.

     1.2 adds a description of IndirectParameterRefEntry.

     Related issue: `contradictory 19 <xtce-issues.html#contradictory-19>`__.

278. .. _v1112-423:

     **1112-423** ``.../EntryList/IndirectParameterRefEntry`` (in
     ``IndirectParameterRefEntryType``); 1.1 line 464, 1.2 line 523.

     The indirect entry gains optional TimeAssociation and AncillaryDataSet;
     older documents have neither.

279. .. _v1112-424:

     **1112-424** ``.../IndirectParameterRefEntry/AncillaryDataSet`` (in
     ``IndirectParameterRefEntryType``), and 1 other places; 1.2 line 660.

     An optional AncillaryDataSet is added here; an older document has none,
     and having none means nothing new.

280. .. _v1112-425:

     **1112-425** ``.../IndirectParameterRefEntry/TimeAssociation`` (in
     ``IndirectParameterRefEntryType``); 1.2 line 655.

     An optional TimeAssociation on the entry is added; without it the
     parameter's own time association applies, as it did in 1.1.

281. .. _v1112-426:

     **1112-426** ``.../EntryList/ParameterRefEntry`` (in
     ``ParameterRefEntryType``), and 1 other places; 1.1 line 459, 1.2 line
     498.

     1.2 adds a description of ParameterRefEntry.

282. .. _v1112-427:

     **1112-427** ``.../ParameterRefEntry/AncillaryDataSet`` (in
     ``ParameterRefEntryType``), and 1 other places; 1.2 line 660.

     An optional AncillaryDataSet is added here; an older document has none,
     and having none means nothing new.

283. .. _v1112-428:

     **1112-428** ``.../ParameterRefEntry/TimeAssociation`` (in
     ``ParameterRefEntryType``); 1.2 line 655.

     An optional TimeAssociation on the entry is added; without it the
     parameter's own time association applies, as it did in 1.1.

284. .. _v1112-429:

     **1112-429** ``.../EntryList/ParameterSegmentRefEntry`` (in
     ``ParameterSegmentRefEntryType``), and 1 other places; 1.1 line 460, 1.2
     line 503.

     1.2 adds a description of ParameterSegmentRefEntry.

     Related issue: `contradictory 20 <xtce-issues.html#contradictory-20>`__.

285. .. _v1112-430:

     **1112-430** ``.../ParameterSegmentRefEntry/AncillaryDataSet`` (in
     ``ParameterSegmentRefEntryType``), and 1 other places; 1.2 line 660.

     An optional AncillaryDataSet is added here; an older document has none,
     and having none means nothing new.

286. .. _v1112-431:

     **1112-431** ``.../ParameterSegmentRefEntry/TimeAssociation`` (in
     ``ParameterSegmentRefEntryType``); 1.2 line 655.

     An optional TimeAssociation on the entry is added; without it the
     parameter's own time association applies, as it did in 1.1.

287. .. _v1112-432:

     **1112-432** ``.../EntryList/StreamSegmentEntry`` (in
     ``StreamSegmentEntryType``), and 1 other places; 1.1 line 463, 1.2 line
     518.

     1.2 adds a description of StreamSegmentEntry.

288. .. _v1112-433:

     **1112-433** ``.../StreamSegmentEntry/@streamRef`` (in
     ``StreamSegmentEntryType``), and 3 other places; 1.1 line 518, 1.2 line
     723.

     The reference changes from any string to the 1.2 reference pattern; every
     reference that can name a 1.1 item (1.1 names allow only letters, digits,
     '\_' and '-', 1.1 line 2746) still matches, so only references that could
     name nothing are refused; alias references are a separate point.

     Related issue: `contradictory 70 <xtce-issues.html#contradictory-70>`__.

289. .. _v1112-434:

     **1112-434** ``.../StreamSegmentEntry/AncillaryDataSet`` (in
     ``StreamSegmentEntryType``), and 1 other places; 1.2 line 660.

     An optional AncillaryDataSet is added here; an older document has none,
     and having none means nothing new.

290. .. _v1112-435:

     **1112-435** ``.../StreamSegmentEntry/TimeAssociation`` (in
     ``StreamSegmentEntryType``); 1.2 line 655.

     An optional TimeAssociation on the entry is added; without it the
     parameter's own time association applies, as it did in 1.1.

291. .. _v1112-436:

     **1112-436** ``.../RateInStreamSet/RateInStream`` (in
     ``RateInStreamWithStreamNameType``); 1.1 line 301, 1.2 line 777.

     1.2 adds a description of RateInStream; informative only.

292. .. _v1112-437:

     **1112-437** ``.../RateInStream/@streamRef`` (in
     ``RateInStreamWithStreamNameType``); 1.1 line 304, 1.2 line 783.

     1.2 adds a description of streamRef.

293. .. _v1112-438:

     **1112-438** ``.../CommandMetaData/MetaCommandSet`` (in
     ``MetaCommandSetType``); 1.1 line 136, 1.2 line 165.

     1.2 adds that MetaCommandSet is unordered and duplicate names are invalid;
     1.1 names were already meant to be unique.

     Related issue: `ambiguous 19 <xtce-issues.html#ambiguous-19>`__.

294. .. _v1112-440:

     **1112-440** ``.../MetaCommandSet/BlockMetaCommand`` (in
     ``BlockMetaCommandType``); 1.1 line 156, 1.2 line 1945.

     1.2 adds that a block is an ordered list of steps that may repeat and
     whose argument values are fully given.

     Related issue: `undefined 60 <xtce-issues.html#undefined-60>`__.

295. .. _v1112-442:

     **1112-442** ``.../BlockMetaCommand/MetaCommandStepList`` (in
     ``MetaCommandStepListType``); 1.1 line 164, 1.2 line 1728.

     1.2 adds a description of MetaCommandStepList.

     Related issue: `undefined 60 <xtce-issues.html#undefined-60>`__.

296. .. _v1112-444:

     **1112-444** ``.../MetaCommandStepList/MetaCommandStep`` (in
     ``MetaCommandStepType``); 1.1 line 167, 1.2 line 1957.

     1.2 adds a description of MetaCommandStep.

     Related issue: `undefined 60 <xtce-issues.html#undefined-60>`__.

297. .. _v1112-446:

     **1112-446** ``.../MetaCommandStep/@metaCommandRef`` (in
     ``MetaCommandStepType``), and 1 other places; 1.1 line 183, 1.2 line 1971.

     The reference changes from any string to the 1.2 reference pattern; every
     reference that can name a 1.1 item (1.1 names allow only letters, digits,
     '\_' and '-', 1.1 line 2746) still matches, so only references that could
     name nothing are refused; alias references are a separate point.

     Related issue: `contradictory 70 <xtce-issues.html#contradictory-70>`__.

298. .. _v1112-449:

     **1112-449** ``.../MetaCommandStep/ArgumentAssigmentList`` (in
     ``ArgumentAssignmentListType``), and 1 other places; 1.1 line 171, 1.2
     line 1304.

     1.2 attaches inheritance-oriented text to a step's assignment list; how a
     step gives values is unchanged.

     Related issue: `contradictory 76 <xtce-issues.html#contradictory-76>`__.

299. .. _v1112-455:

     **1112-455** ``.../MetaCommand/@abstract`` (in ``MetaCommandType``); 1.1
     line 1237, 1.2 line 2036.

     1.2 adds a description of abstract MetaCommands.

300. .. _v1112-456:

     **1112-456** ``.../MetaCommand/ArgumentList`` (in ``ArgumentListType``);
     1.1 line 980, 1.2 line 1990.

     1.2 adds that a derived MetaCommand may refer to its base's arguments in
     assignments.

301. .. _v1112-458:

     **1112-458** ``.../MetaCommand/ArgumentList`` (in ``ArgumentListType``);
     1.1 line 980, 1.2 line 1990.

     A meta-command's ArgumentList content changes from a repeated choice of
     Argument to a plain sequence of Argument; the same lists are allowed.

302. .. _v1112-459:

     **1112-459** ``.../ArgumentList/Argument`` (in ``ArgumentListType``); 1.2
     line 1520.

     Argument becomes the named ArgumentType, with the same attributes (name,
     descriptions, argumentTypeRef, initialValue) as 1.1's anonymous type.

303. .. _v1112-460:

     **1112-460** ``.../ArgumentList/Argument`` (in ``ArgumentListType``); 1.1
     line 986.

     The anonymous 1.1 Argument definition is replaced by ArgumentType with the
     same content.

304. .. _v1112-461:

     **1112-461** ``.../MetaCommand/BaseMetaCommand`` (in
     ``BaseMetaCommandType``); 1.1 line 953, 1.2 line 1980.

     1.2 describes BaseMetaCommand at length and calls the assignment list
     required (a garbled sentence); the schema's structure is a separate item.

     Related issue: `contradictory 24 <xtce-issues.html#contradictory-24>`__.

305. .. _v1112-463:

     **1112-463** ``.../BaseMetaCommand/@metaCommandRef`` (in
     ``BaseMetaCommandType``); 1.1 line 972, 1.2 line 1707.

     1.2 adds a description of metaCommandRef.

306. .. _v1112-464:

     **1112-464** ``.../BaseMetaCommand/ArgumentAssignmentList`` (in
     ``ArgumentAssignmentListType``); 1.1 line 959, 1.2 line 1701.

     1.2 adds a description of ArgumentAssignmentList.

307. .. _v1112-467:

     **1112-467** ``.../ArgumentAssignment/@argumentName`` (in
     ``ArgumentAssignmentType``); 1.1 line 964, 1.2 line 1320.

     The reference changes from any string to the 1.2 reference pattern; every
     reference that can name a 1.1 item (1.1 names allow only letters, digits,
     '\_' and '-', 1.1 line 2746) still matches, so only references that could
     name nothing are refused; alias references are a separate point.

     Related issue: `contradictory 70 <xtce-issues.html#contradictory-70>`__.

308. .. _v1112-468:

     **1112-468** ``.../ArgumentAssignment/@argumentName`` (in
     ``ArgumentAssignmentType``); 1.1 line 964, 1.2 line 1320.

     1.2 adds a description of argumentName.

309. .. _v1112-470:

     **1112-470** ``.../MetaCommand/CommandContainer`` (in
     ``CommandContainerType``); 1.1 line 1006, 1.2 line 1995.

     1.2 rewords CommandContainer, dropping the op-code remark; no change in
     how a command is packed.

310. .. _v1112-472:

     **1112-472** ``.../CommandContainer/BaseContainer`` (in
     ``BaseContainerType``); 1.1 line 1283, 1.2 line 1822.

     1.2 adds that a CommandContainer's BaseContainer refers to the base
     MetaCommand's container.

     Related issue: `contradictory 80 <xtce-issues.html#contradictory-80>`__.

311. .. _v1112-473:

     **1112-473** ``.../CommandContainer/EntryList`` (in
     ``CommandContainerEntryListType``); 1.1 line 1241, 1.2 line 1745.

     1.2 rewords the command entry list description; same content.

312. .. _v1112-474:

     **1112-474** ``.../EntryList/ArgumentRefEntry`` (in
     ``ArgumentArgumentRefEntryType``); 1.1 line 1253, 1.2 line 1785.

     1.2 adds a description of ArgumentRefEntry.

313. .. _v1112-476:

     **1112-476** ``.../ArgumentRefEntry/@argumentRef`` (in
     ``ArgumentArgumentRefEntryType``); 1.1 line 1257, 1.2 line 228.

     The reference changes from any string to the 1.2 reference pattern; every
     reference that can name a 1.1 item (1.1 names allow only letters, digits,
     '\_' and '-', 1.1 line 2746) still matches, so only references that could
     name nothing are refused; alias references are a separate point.

     Related issue: `contradictory 70 <xtce-issues.html#contradictory-70>`__.

314. .. _v1112-477:

     **1112-477** ``.../EntryList/ArgumentRefEntry`` (in
     ``ArgumentArgumentRefEntryType``), and 6 other places; 1.1 line 1253, 1.2
     line 1785.

     The argument entry gains an optional AncillaryDataSet; older documents
     have none.

315. .. _v1112-478:

     **1112-478** ``.../ArgumentRefEntry/AncillaryDataSet`` (in
     ``ArgumentArgumentRefEntryType``); 1.2 line 692.

     An optional AncillaryDataSet is added here; an older document has none,
     and having none means nothing new.

316. .. _v1112-479:

     **1112-479** ``.../ArgumentRefEntry/IncludeCondition`` (in
     ``ArgumentMatchCriteriaType``); 1.1 line 2682, 1.2 line 1592.

     1.2 replaces the match-criteria description with one naming argument
     references.

317. .. _v1112-480:

     **1112-480** ``.../ArgumentRefEntry/LocationInContainerInBits`` (in
     ``ArgumentLocationInContainerInBitsType``); 1.1 line 365, 1.2 line 562.

     1.2 adds that the argument form of the location type mirrors the parameter
     one.

318. .. _v1112-481:

     **1112-481** ``.../LocationInContainerInBits/@referenceLocation`` (in
     ``ArgumentLocationInContainerInBitsType``); 1.1 line 368, 1.2 line 568.

     1.2 drops the reference-location explanation here, kept on
     ReferenceLocationType.

     Related issue: `undefined 28 <xtce-issues.html#undefined-28>`__.

319. .. _v1112-482:

     **1112-482** ``.../ArgumentRefEntry/RepeatEntry`` (in
     ``ArgumentRepeatType``); 1.1 line 2913, 1.2 line 5207.

     1.2 replaces the repeat description with one naming argument references.

320. .. _v1112-483:

     **1112-483** ``.../RepeatEntry/Offset`` (in ``ArgumentIntegerValueType``);
     1.1 line 2927, 1.2 line 4649.

     1.2 adds that the argument form of the integer value mirrors the parameter
     one.

321. .. _v1112-484:

     **1112-484** ``.../EntryList/ArrayArgumentRefEntry`` (in
     ``ArgumentArrayArgumentRefEntryType``), and 1 other places; 1.1 line 1262,
     1.2 line 1790.

     1.2 rewords the array entry description for arguments.

322. .. _v1112-487:

     **1112-487** ``.../EntryList/ArrayArgumentRefEntry`` (in
     ``ArgumentArrayArgumentRefEntryType``), and 1 other places; 1.1 line 1262,
     1.2 line 1790.

     The array argument entry gains an optional AncillaryDataSet and its
     DimensionList becomes optional; a 1.1 entry always has one.

     Related issue: `contradictory 58 <xtce-issues.html#contradictory-58>`__.

323. .. _v1112-488:

     **1112-488** ``.../ArrayArgumentRefEntry/AncillaryDataSet`` (in
     ``ArgumentArrayArgumentRefEntryType``); 1.2 line 692.

     An optional AncillaryDataSet is added here; an older document has none,
     and having none means nothing new.

324. .. _v1112-489:

     **1112-489** ``.../ArrayArgumentRefEntry/DimensionList`` (in
     ``ArgumentDimensionListType``); 1.1 line 548, 1.2 line 3307.

     1.2 adds that ArgumentDimensionList mirrors DimensionList.

325. .. _v1112-490:

     **1112-490** ``.../DimensionList/Dimension`` (in
     ``ArgumentDimensionType``); 1.1 line 556, 1.2 line 3281.

     1.2 adds that ArgumentDimension mirrors Dimension.

326. .. _v1112-491:

     **1112-491** ``.../EntryList/ContainerRefEntry`` (in
     ``ArgumentContainerRefEntryType``); 1.1 line 490, 1.2 line 274.

     1.2 replaces the description with a pointer to the parameter form.

327. .. _v1112-492:

     **1112-492** ``.../EntryList/ContainerSegmentRefEntry`` (in
     ``ArgumentContainerSegmentRefEntryType``); 1.1 line 500, 1.2 line 284.

     1.2 replaces the segment description with a pointer to the parameter form,
     which keeps the order text.

     Related issue: `contradictory 20 <xtce-issues.html#contradictory-20>`__.

328. .. _v1112-493:

     **1112-493** ``.../EntryList/FixedValueEntry`` (in
     ``ArgumentFixedValueEntryType``); 1.1 line 1263, 1.2 line 1795.

     1.2 adds a description of FixedValueEntry.

329. .. _v1112-496:

     **1112-496** ``.../FixedValueEntry/@name`` (in
     ``ArgumentFixedValueEntryType``); 1.2 line 302.

     FixedValueEntry gains an optional name; older documents have none.

330. .. _v1112-499:

     **1112-499** ``.../FixedValueEntry/@sizeInBits`` (in
     ``ArgumentFixedValueEntryType``); 1.1 line 1268, 1.2 line 312.

     1.2 adds a description of sizeInBits.

331. .. _v1112-500:

     **1112-500** ``.../FixedValueEntry/AncillaryDataSet`` (in
     ``ArgumentFixedValueEntryType``); 1.2 line 692.

     An optional AncillaryDataSet is added here; an older document has none,
     and having none means nothing new.

332. .. _v1112-501:

     **1112-501** ``.../EntryList/IndirectParameterRefEntry`` (in
     ``ArgumentIndirectParameterRefEntryType``); 1.1 line 524, 1.2 line 320.

     1.2 replaces the description with a pointer to the parameter form.

     Related issue: `contradictory 19 <xtce-issues.html#contradictory-19>`__.

333. .. _v1112-502:

     **1112-502** ``.../EntryList/IndirectParameterRefEntry`` (in
     ``ArgumentIndirectParameterRefEntryType``); 1.1 line 1251, 1.2 line 1775.

     The command-side indirect entry gains an optional AncillaryDataSet; older
     documents have none.

334. .. _v1112-503:

     **1112-503** ``.../EntryList/ParameterRefEntry`` (in
     ``ArgumentParameterRefEntryType``); 1.1 line 468, 1.2 line 333.

     1.2 replaces the description with a pointer to the parameter form.

335. .. _v1112-504:

     **1112-504** ``.../EntryList/ParameterSegmentRefEntry`` (in
     ``ArgumentParameterSegmentRefEntryType``); 1.1 line 478, 1.2 line 343.

     1.2 replaces the description with a pointer to the parameter form.

     Related issue: `contradictory 20 <xtce-issues.html#contradictory-20>`__.

336. .. _v1112-505:

     **1112-505** ``.../EntryList/StreamSegmentEntry`` (in
     ``ArgumentStreamSegmentEntryType``); 1.1 line 512, 1.2 line 355.

     1.2 replaces the description with a pointer to the stream form.

     Related issue: `contradictory 20 <xtce-issues.html#contradictory-20>`__.

337. .. _v1112-508:

     **1112-508** ``.../ContextSignificanceList/ContextSignificance`` (in
     ``ContextSignificanceType``); 1.1 line 1053, 1.2 line 2133.

     1.2 adds a description of ContextSignificance.

338. .. _v1112-510:

     **1112-510** ``.../ContextSignificance/ContextMatch`` (in
     ``ContextMatchType``); 1.1 line 1056, 1.2 line 2116.

     1.2 adds a description of ContextMatch.

339. .. _v1112-511:

     **1112-511** ``.../ContextSignificance/Significance`` (in
     ``SignificanceType``); 1.1 line 1057, 1.2 line 2121.

     1.2 adds a description of Significance.

340. .. _v1112-512:

     **1112-512** ``.../Significance/@consequenceLevel`` (in
     ``SignificanceType``); 1.1 line 1408, 1.2 line 2062.

     consequenceLevel gains the default normal; a 1.1 Significance without a
     level stated none, which reads as an ordinary command.

     Related issue: `contradictory 63 <xtce-issues.html#contradictory-63>`__.

341. .. _v1112-514:

     **1112-514** ``.../Significance/@consequenceLevel`` (in
     ``SignificanceType``); 1.1 line 1408, 1.2 line 2062.

     1.1 says the levels have no assigned meaning; 1.2 drops that and describes
     them; significance is advisory to the operator.

     Related issue: `contradictory 63 <xtce-issues.html#contradictory-63>`__.

342. .. _v1112-515:

     **1112-515** ``.../Significance/@consequenceLevel=critical`` (in
     ``SignificanceType``); 1.1 line 1408, 1.2 line 2062.

     1.2 adds a description of the critical level; descriptive only.

     Related issue: `contradictory 63 <xtce-issues.html#contradictory-63>`__.

343. .. _v1112-516:

     **1112-516** ``.../Significance/@spaceSystemAtRisk`` (in
     ``SignificanceType``); 1.1 line 1402, 1.2 line 2056.

     The reference changes from any string to the 1.2 reference pattern; every
     reference that can name a 1.1 item (1.1 names allow only letters, digits,
     '\_' and '-', 1.1 line 2746) still matches, so only references that could
     name nothing are refused; alias references are a separate point.

     Related issue: `contradictory 70 <xtce-issues.html#contradictory-70>`__.

344. .. _v1112-517:

     **1112-517** ``.../MetaCommand/Interlock`` (in ``InterlockType``); 1.1
     line 1068, 1.2 line 2164.

     1.2 describes Interlock (holds the next command until a verifier stage,
     scoped to the defining SpaceSystem by default), consistent with 1.1's
     attributes and defaults.

     Related issue: `undefined 58 <xtce-issues.html#undefined-58>`__.

345. .. _v1112-518:

     **1112-518** ``.../Interlock/@scopeToSpaceSystem`` (in ``InterlockType``);
     1.1 line 1069, 1.2 line 2168.

     The reference changes from any string to the 1.2 reference pattern; every
     reference that can name a 1.1 item (1.1 names allow only letters, digits,
     '\_' and '-', 1.1 line 2746) still matches, so only references that could
     name nothing are refused; alias references are a separate point.

     Related issue: `contradictory 70 <xtce-issues.html#contradictory-70>`__.

346. .. _v1112-519:

     **1112-519** ``.../Interlock/@verificationProgressPercentage`` (in
     ``InterlockType``); 1.1 line 1075, 1.2 line 2178.

     verificationProgressPercentage goes from decimal to double; the same
     numbers are written the same way, held to double precision.

     Related issue: `contradictory 67 <xtce-issues.html#contradictory-67>`__.

347. .. _v1112-520:

     **1112-520** ``.../Interlock/@verificationToWaitFor`` (in
     ``InterlockType``); 1.1 line 1074, 1.2 line 2173.

     1.2 documents verificationToWaitFor; its default is complete in both.

348. .. _v1112-521:

     **1112-521** ``.../MetaCommand/ParameterToSetList`` (in
     ``ParameterToSetListType``); 1.1 line 1179, 1.2 line 2025.

     1.2 adds a description of ParameterToSetList.

349. .. _v1112-525:

     **1112-525** ``.../ParameterToSet/@setOnVerification`` (in
     ``ParameterToSetType``); 1.1 line 1206, 1.2 line 2208.

     1.2 documents setOnVerification; its default is complete in both.

350. .. _v1112-526:

     **1112-526** ``.../ParameterToSet/Derivation`` (in ``MathOperationType``);
     1.1 line 1194, 1.2 line 2197.

     1.2 moves the postfix description onto the element; 1.1's
     MathOperationType already said postfix.

351. .. _v1112-528:

     **1112-528** ``.../Derivation/AncillaryDataSet`` (in
     ``MathOperationType``); 1.2 line 2653.

     An optional AncillaryDataSet is added here; an older document has none,
     and having none means nothing new.

352. .. _v1112-530:

     **1112-530** ``.../MetaCommand/ParametersToSuspendAlarmsOnSet`` (in
     ``ParametersToSuspendAlarmsOnSetType``); 1.1 line 1214, 1.2 line 2030.

     1.2 adds a description of ParametersToSuspendAlarmsOnSet.

353. .. _v1112-534:

     **1112-534** ``.../MetaCommand/SystemName``; 1.1 line 975, 1.2 line 1985.

     1.2 adds a description of SystemName; descriptive.

     Related issue: `contradictory 62 <xtce-issues.html#contradictory-62>`__.

354. .. _v1112-535:

     **1112-535** ``.../MetaCommand/TransmissionConstraintList`` (in
     ``TransmissionConstraintListType``); 1.1 line 1011, 1.2 line 2000.

     1.2 adds a description of TransmissionConstraintList.

     Related issue: `contradictory 64 <xtce-issues.html#contradictory-64>`__.

355. .. _v1112-541:

     **1112-541** ``.../MetaCommand/VerifierSet`` (in ``VerifierSetType``); 1.1
     line 1087, 1.2 line 2020.

     ExecutionVerifier may now repeat; a 1.1 document has at most one, with the
     same meaning.

356. .. _v1112-544:

     **1112-544** ``.../AcceptedVerifier/@name`` (in ``AcceptedVerifierType``),
     and 8 other places; 1.1 line 2825, 1.2 line 5108.

     1.2 adds a description of a verifier's name.

357. .. _v1112-545:

     **1112-545** ``.../AcceptedVerifier/BooleanExpression`` (in
     ``BooleanExpressionType``), and 7 other places; 1.1 line 1347, 1.2 line
     1859.

     1.2 adds a description of BooleanExpression as a verifier.

358. .. _v1112-546:

     **1112-546** ``.../AcceptedVerifier/CheckWindow`` (in
     ``CheckWindowType``), and 7 other places; 1.1 line 1351, 1.2 line 1871.

     1.2 adds a description of CheckWindow.

359. .. _v1112-548:

     **1112-548** ``.../AcceptedVerifier/CheckWindowAlgorithms`` (in
     ``CheckWindowAlgorithmsType``), and 7 other places; 1.1 line 1365, 1.2
     line 1876.

     1.2 rewords CheckWindowAlgorithms.

360. .. _v1112-550:

     **1112-550** ``.../AcceptedVerifier/Comparison`` (in ``ComparisonType``),
     and 7 other places; 1.1 line 1348, 1.2 line 1864.

     1.2 adds a description of Comparison as a verifier.

361. .. _v1112-551:

     **1112-551** ``.../AcceptedVerifier/ComparisonList`` (in
     ``ComparisonListType``), and 7 other places; 1.1 line 1316, 1.2 line 1839.

     1.2 adds a description of ComparisonList as a verifier.

362. .. _v1112-552:

     **1112-552** ``.../AcceptedVerifier/ContainerRef`` (in
     ``ContainerRefType``), and 7 other places; 1.1 line 1326, 1.2 line 1844.

     1.2 rewords ContainerRef as verification by a new instance of the
     container.

     Related issue: `contradictory 68 <xtce-issues.html#contradictory-68>`__.

363. .. _v1112-553:

     **1112-553** ``.../AcceptedVerifier/CustomAlgorithm`` (in
     ``InputAlgorithmType``), and 7 other places; 1.1 line 1346, 1.2 line 1854.

     1.2 adds a description of CustomAlgorithm as a verifier.

364. .. _v1112-554:

     **1112-554** ``.../AcceptedVerifier/ParameterValueChange`` (in
     ``ParameterValueChangeType``), and 7 other places; 1.1 line 1331, 1.2 line
     1849.

     1.2 drops 'only useful for numeric parameters' and adds examples;
     ParameterValueChange's meaning is unchanged.

365. .. _v1112-556:

     **1112-556** ``.../ParameterValueChange/Change`` (in ``ChangeValueType``);
     1.1 line 1339, 1.2 line 2696.

     1.2 adds a description of Change.

366. .. _v1112-557:

     **1112-557** ``.../Change/@value`` (in ``ChangeValueType``); 1.1 line
     1340, 1.2 line 2700.

     A ParameterValueChange's Change value goes from decimal to double; the
     same lexical numbers are read, held to double precision.

367. .. _v1112-558:

     **1112-558** ``.../Change/@value`` (in ``ChangeValueType``); 1.1 line
     1340, 1.2 line 2700.

     1.2 documents the verifier's expected change value as a floating point
     number; 1.1 typed it as a decimal with no wording, so a document's value
     reads the same.

368. .. _v1112-563:

     **1112-563** ``.../ExecutionVerifier/PercentComplete`` (in
     ``PercentCompleteType``); 1.1 line 2431, 1.2 line 4462.

     1.2 rewords the percent-complete description and states the fixed form
     runs 0 to 100; the shape (fixed or from a parameter) is unchanged.

369. .. _v1112-565:

     **1112-565** ``.../LinearAdjustment/@intercept`` (in
     ``LinearAdjustmentType``); 1.1 line 2450, 1.2 line 5734.

     LinearAdjustment's intercept goes from decimal to double; the same lexical
     numbers are read, held to double precision.

370. .. _v1112-566:

     **1112-566** ``.../LinearAdjustment/@slope`` (in
     ``LinearAdjustmentType``); 1.1 line 2449, 1.2 line 5733.

     LinearAdjustment's slope goes from decimal to double; the same lexical
     numbers are read, held to double precision.

371. .. _v1112-569:

     **1112-569** ``.../VerifierSet/FailedVerifier`` (in
     ``FailedVerifierType``); 1.1 line 1171, 1.2 line 2354.

     1.2 drops the generic verifier description from the failed verifier's
     documentation; it only described what a verifier is.

372. .. _v1112-571:

     **1112-571** ``.../VerifierSet/FailedVerifier`` (in
     ``FailedVerifierType``); 1.1 line 1171, 1.2 line 2354.

     FailedVerifier gains an optional ReturnParmRef; older documents have none.

373. .. _v1112-572:

     **1112-572** ``.../FailedVerifier/ReturnParmRef`` (in
     ``FailedVerifierType``); 1.2 line 2159.

     ReturnParmRef is added to FailedVerifier; its absence means no return
     parameter, as in 1.1.

374. .. _v1112-581:

     **1112-581** ``.../MetaCommandSet/MetaCommandRef``, and 1 other places;
     1.1 line 151, 1.2 line 1940.

     The reference changes from any string to the 1.2 reference pattern; every
     reference that can name a 1.1 item (1.1 names allow only letters, digits,
     '\_' and '-', 1.1 line 2746) still matches, so only references that could
     name nothing are refused; alias references are a separate point.

     Related issue: `contradictory 70 <xtce-issues.html#contradictory-70>`__.

375. .. _v1112-582:

     **1112-582** ``.../CommandMetaData/ParameterSet`` (in
     ``ParameterSetType``); 1.1 line 2838, 1.2 line 5137.

     1.2 describes the parameter set as unordered with unique names and
     explains why it appears under both telemetry and command metadata; no
     change in meaning.

376. .. _v1112-583:

     **1112-583** ``.../ParameterSet/Parameter`` (in ``ParameterType``); 1.1
     line 2843, 1.2 line 5142.

     1.2 adds a description of Parameter (typed, initial value overrides the
     type's, local parameters lack encodings); 1.1 already let the parameter's
     initial value override the type's.

377. .. _v1112-586:

     **1112-586** ``.../Parameter/@parameterTypeRef`` (in ``ParameterType``);
     1.1 line 2853, 1.2 line 1062.

     The reference changes from any string to the 1.2 reference pattern; every
     reference that can name a 1.1 item (1.1 names allow only letters, digits,
     '\_' and '-', 1.1 line 2746) still matches, so only references that could
     name nothing are refused; alias references are a separate point.

     Related issue: `contradictory 70 <xtce-issues.html#contradictory-70>`__.

378. .. _v1112-587:

     **1112-587** ``.../Parameter/@parameterTypeRef`` (in ``ParameterType``);
     1.1 line 2853, 1.2 line 1062.

     1.2 documents how parameterTypeRef is resolved (local, relative or
     absolute path); 1.1 used the same reference type without wording.

379. .. _v1112-588:

     **1112-588** ``.../Parameter/ParameterProperties`` (in
     ``ParameterPropertiesType``); 1.1 line 2851, 1.2 line 1056.

     1.2 rewords the ParameterProperties description and says absent properties
     take the attribute defaults; same meaning.

380. .. _v1112-590:

     **1112-590** ``.../ParameterProperties/@dataSource`` (in
     ``ParameterPropertiesType``); 1.1 line 635, 1.2 line 1033.

     dataSource gains the value ground; the 1.1 values remain with the same
     meaning.

381. .. _v1112-591:

     **1112-591** ``.../ParameterProperties/@dataSource`` (in
     ``ParameterPropertiesType``); 1.1 line 635, 1.2 line 1033.

     1.2 replaces the per-value explanations of dataSource with a general
     sentence; the enumeration values themselves are not changed by this item.

382. .. _v1112-594:

     **1112-594** ``.../ParameterProperties/PhysicalAddressSet`` (in
     ``PhysicalAddressSetType``); 1.1 line 609, 1.2 line 1022.

     1.2 adds a description of PhysicalAddressSet; purely descriptive.

383. .. _v1112-596:

     **1112-596** ``.../PhysicalAddressSet/PhysicalAddress`` (in
     ``PhysicalAddressType``); 1.1 line 620, 1.2 line 1152.

     1.2 adds a description of PhysicalAddress; purely descriptive.

384. .. _v1112-597:

     **1112-597** ``.../PhysicalAddress/@sourceAddress`` (in
     ``PhysicalAddressType``), and 1 other places; 1.1 line 699, 1.2 line 1168.

     1.2 documents sourceAddress as an address within the named location,
     hardware details left to the program; descriptive.

385. .. _v1112-598:

     **1112-598** ``.../PhysicalAddress/@sourceName`` (in
     ``PhysicalAddressType``), and 1 other places; 1.1 line 698, 1.2 line 1163.

     1.2 documents sourceName as a descriptive name of the memory location;
     descriptive.

386. .. _v1112-599:

     **1112-599** ``.../PhysicalAddress/SubAddress`` (in
     ``PhysicalAddressType``), and 1 other places; 1.1 line 696, 1.2 line 1157.

     1.2 documents SubAddress and moves the physical address wording;
     descriptive only.

387. .. _v1112-602:

     **1112-602** ``.../ParameterProperties/TimeAssociation`` (in
     ``TimeAssociationType``); 1.1 line 654, 1.2 line 1236.

     1.2 rewords the TimeAssociation description (an absolute time parameter
     tied to the value); same meaning.

388. .. _v1112-604:

     **1112-604** ``.../TimeAssociation/@unit`` (in ``TimeAssociationType``);
     1.2 line 1252.

     An offset unit attribute is added defaulting to seconds; a 1.1 document
     has no numeric offset to which it could apply.

389. .. _v1112-607:

     **1112-607** ``.../CommandMetaData/ParameterTypeSet`` (in
     ``ParameterTypeSetType``); 1.1 line 701, 1.2 line 1076.

     1.2 rewords the parameter type set description as an unordered collection
     named by engineering type; same meaning.

390. .. _v1112-608:

     **1112-608** ``.../ParameterTypeSet/AbsoluteTimeParameterType`` (in
     ``AbsoluteTimeParameterType``); 1.1 line 872, 1.2 line 1116.

     1.2 rewords the absolute time parameter type description, keeping the ISO
     8601 text form; same meaning.

391. .. _v1112-610:

     **1112-610** ``.../ParameterTypeSet/AggregateParameterType`` (in
     ``AggregateParameterType``); 1.1 line 878, 1.2 line 1126.

     1.2 rewords the aggregate parameter type description (a structure of
     members); same meaning.

392. .. _v1112-611:

     **1112-611** ``.../ParameterTypeSet/ArrayParameterType`` (in
     ``ArrayParameterType``); 1.1 line 873, 1.2 line 1121.

     1.2 rewords the array parameter type description; the structural change
     from numberOfDimensions to explicit dimensions is reported by other items,
     not this documentation.

393. .. _v1112-614:

     **1112-614** ``.../ParameterTypeSet/BinaryParameterType`` (in
     ``BinaryParameterType``); 1.1 line 780, 1.2 line 1096.

     1.2 adds a description of the binary parameter type; descriptive.

394. .. _v1112-620:

     **1112-620** ``.../ContextAlarm/@minConformance`` (in
     ``BinaryContextAlarmType``), and 11 other places; 1.2 line 5444.

     minConformance is added; when absent it equals minViolations, so alarms
     leave the alarm state as symmetrically as 1.1 implies.

     Related issue: `contradictory 26 <xtce-issues.html#contradictory-26>`__.

395. .. _v1112-621:

     **1112-621** ``.../ContextAlarm/@minViolations`` (in
     ``BinaryContextAlarmType``), and 11 other places; 1.1 line 3026, 1.2 line
     5439.

     The type changes from an unbounded XML integer to a 64-bit long with the
     same lower bound; only values beyond 2^63-1, which no real document needs,
     are lost.

396. .. _v1112-622:

     **1112-622** ``.../ContextAlarm/@minViolations`` (in
     ``BinaryContextAlarmType``), and 11 other places; 1.1 line 3026, 1.2 line
     5439.

     minViolations wording tidied and its default of 1 stated; 1.1 already had
     default 1.

     Related issue: `undefined 44 <xtce-issues.html#undefined-44>`__.

397. .. _v1112-623:

     **1112-623** ``.../ContextAlarm/@name`` (in ``BinaryContextAlarmType``),
     and 15 other places; 1.2 line 394.

     An optional name is added to alarm definitions; older documents have none.

398. .. _v1112-624:

     **1112-624** ``.../ContextAlarm/@shortDescription`` (in
     ``BinaryContextAlarmType``), and 15 other places; 1.2 line 399.

     An optional shortDescription is added to alarm definitions; older
     documents have none.

399. .. _v1112-625:

     **1112-625** ``.../BinaryContextAlarmList/ContextAlarm`` (in
     ``BinaryContextAlarmType``), and 1 other places; 1.1 line 789, 1.2 line
     5498.

     The context alarm gains an optional AncillaryDataSet; the rest is
     unchanged.

400. .. _v1112-626:

     **1112-626** ``.../ContextAlarm/AlarmConditions`` (in
     ``AlarmConditionsType``); 1.1 line 2986, 1.2 line 5346.

     1.2 describes AlarmConditions as up to six levels with the kinds of
     condition; 1.1 said only that it is boolean logic; same meaning.

401. .. _v1112-627:

     **1112-627** ``.../AlarmConditions/CriticalAlarm`` (in
     ``MatchCriteriaType``); 1.1 line 2994, 1.2 line 5366.

     1.2 adds a description of the critical level's place among levels;
     descriptive.

402. .. _v1112-628:

     **1112-628** ``.../AlarmConditions/DistressAlarm`` (in
     ``MatchCriteriaType``); 1.1 line 2993, 1.2 line 5361.

     1.2 adds a description of the distress level's place among levels;
     descriptive.

403. .. _v1112-629:

     **1112-629** ``.../AlarmConditions/SevereAlarm`` (in
     ``MatchCriteriaType``); 1.1 line 2995, 1.2 line 5371.

     1.2 adds a description of the severe level's place among levels;
     descriptive.

404. .. _v1112-630:

     **1112-630** ``.../AlarmConditions/WarningAlarm`` (in
     ``MatchCriteriaType``); 1.1 line 2992, 1.2 line 5356.

     1.2 adds a description of the warning level's place among levels;
     descriptive.

405. .. _v1112-631:

     **1112-631** ``.../AlarmConditions/WatchAlarm`` (in
     ``MatchCriteriaType``); 1.1 line 2991, 1.2 line 5351.

     1.2 adds a description of the watch level's place among levels;
     descriptive.

406. .. _v1112-632:

     **1112-632** ``.../ContextAlarm/AncillaryDataSet`` (in
     ``BinaryContextAlarmType``), and 5 other places; 1.2 line 392.

     An optional AncillaryDataSet is added here; an older document has none,
     and having none means nothing new.

407. .. _v1112-635:

     **1112-635** ``.../CustomAlarm/@name`` (in ``CustomAlarmType``); 1.1 line
     2755, 1.2 line 394.

     1.2 documents that an alarm definition may be named; descriptive.

408. .. _v1112-636:

     **1112-636** ``.../CustomAlarm/@shortDescription`` (in
     ``CustomAlarmType``); 1.1 line 2490, 1.2 line 399.

     1.2 drops the advice to keep shortDescription under 80 characters;
     descriptive.

409. .. _v1112-644:

     **1112-644** ``.../BinaryParameterType/DefaultAlarm`` (in
     ``BinaryAlarmType``), and 1 other places; 1.1 line 785, 1.2 line 869.

     1.2 describes a binary type's DefaultAlarm as applying when no context
     alarm takes precedence; 1.1's wording (numeric alarms) was a generic
     label; same meaning.

410. .. _v1112-646:

     **1112-646** ``.../BinaryParameterType/DefaultAlarm`` (in
     ``BinaryAlarmType``), and 1 other places; 1.1 line 785, 1.2 line 869.

     DefaultAlarm gains an optional AncillaryDataSet; the rest is unchanged.

411. .. _v1112-647:

     **1112-647** ``.../DefaultAlarm/AncillaryDataSet`` (in
     ``BinaryAlarmType``), and 5 other places; 1.2 line 392.

     An optional AncillaryDataSet is added here; an older document has none,
     and having none means nothing new.

412. .. _v1112-648:

     **1112-648** ``.../BinaryParameterType/UnitSet`` (in ``UnitSetType``), and
     5 other places; 1.1 line 1926, 1.2 line 3057.

     1.2 adds a description of UnitSet; descriptive.

413. .. _v1112-649:

     **1112-649** ``.../ParameterTypeSet/BooleanParameterType`` (in
     ``BooleanParameterType``); 1.1 line 826, 1.2 line 1106.

     1.2 adds a description of the boolean parameter type and its string
     mapping attributes; same meaning.

414. .. _v1112-651:

     **1112-651** ``.../ParameterTypeSet/BooleanParameterType`` (in
     ``BooleanParameterType``); 1.1 line 826, 1.2 line 1106.

     UnitSet goes from required (it may be empty) to optional; an absent
     UnitSet and an empty one both mean no units, so nothing else changes.

415. .. _v1112-652:

     **1112-652** ``.../ParameterTypeSet/EnumeratedParameterType`` (in
     ``EnumeratedParameterType``); 1.1 line 734, 1.2 line 1086.

     1.2 adds a description of the enumerated parameter type (label/value
     pairs); descriptive.

416. .. _v1112-654:

     **1112-654** ``.../ParameterTypeSet/EnumeratedParameterType`` (in
     ``EnumeratedParameterType``); 1.1 line 734, 1.2 line 1086.

     UnitSet goes from required (it may be empty) to optional; an absent
     UnitSet and an empty one both mean no units, so nothing else changes.

417. .. _v1112-657:

     **1112-657** ``.../EnumeratedParameterType/ContextAlarmList`` (in
     ``EnumerationContextAlarmListType``); 1.1 line 740, 1.2 line 916.

     An enumerated type's ContextAlarmList may hold more than one ContextAlarm;
     1.1 allowed exactly one.

418. .. _v1112-658:

     **1112-658** ``.../ContextAlarmList/ContextAlarm`` (in
     ``EnumerationContextAlarmType``); 1.1 line 743, 1.2 line 930.

     1.2 adds a description of an enumeration context alarm; descriptive.

419. .. _v1112-660:

     **1112-660** ``.../ContextAlarm/@defaultAlarmLevel`` (in
     ``EnumerationContextAlarmType``), and 1 other places; 1.1 line 3078, 1.2
     line 5673.

     1.2 documents defaultAlarmLevel (default normal, other levels invert the
     list); 1.1 had the same attribute and default.

420. .. _v1112-661:

     **1112-661** ``.../ContextAlarmList/ContextAlarm`` (in
     ``EnumerationContextAlarmType``); 1.1 line 743, 1.2 line 930.

     The enumeration context alarm gains an optional AncillaryDataSet and its
     EnumerationAlarmList becomes optional; a 1.1 document always has one.

421. .. _v1112-662:

     **1112-662** ``.../ContextAlarm/ContextMatch`` (in ``ContextMatchType``);
     1.1 line 748, 1.2 line 5650.

     1.2 adds a description of ContextMatch; descriptive.

422. .. _v1112-663:

     **1112-663** ``.../ContextAlarm/EnumerationAlarmList`` (in
     ``EnumerationAlarmListType``), and 1 other places; 1.1 line 3065, 1.2 line
     5667.

     1.2 adds a description of EnumerationAlarmList; descriptive.

423. .. _v1112-664:

     **1112-664** ``.../EnumerationAlarmList/EnumerationAlarm`` (in
     ``EnumerationAlarmLevelType``); 1.1 line 3068, 1.2 line 5636.

     1.2 documents that an enumeration alarm names a label, which may stand for
     several raw values; same meaning.

424. .. _v1112-666:

     **1112-666** ``.../EnumerationAlarm/@alarmLevel`` (in
     ``EnumerationAlarmLevelType``); 1.1 line 3070, 1.2 line 5623.

     1.2 documents the six alarm levels and that unlisted labels are normal for
     enumeration alarms; consistent with 1.1's defaultAlarmLevel default.

425. .. _v1112-669:

     **1112-669** ``.../EnumeratedParameterType/DefaultAlarm`` (in
     ``EnumerationAlarmType``); 1.1 line 739, 1.2 line 911.

     1.2 documents the enumeration DefaultAlarm and adds that raw values with
     no label should be treated as an alarm case in an implementation-defined
     way; 1.1 said nothing of unlabeled raw values, and the point is open in
     every version.

     Related issue: `undefined 46 <xtce-issues.html#undefined-46>`__;
     `undefined 13 <xtce-issues.html#undefined-13>`__.

426. .. _v1112-671:

     **1112-671** ``.../EnumeratedParameterType/DefaultAlarm`` (in
     ``EnumerationAlarmType``); 1.1 line 739, 1.2 line 911.

     The enumeration default alarm gains an optional AncillaryDataSet and its
     EnumerationAlarmList becomes optional.

427. .. _v1112-672:

     **1112-672** ``.../ParameterTypeSet/FloatParameterType`` (in
     ``FloatParameterType``); 1.1 line 808, 1.2 line 1101.

     1.2 adds a description of the float parameter type; descriptive.

428. .. _v1112-674:

     **1112-674** ``.../ParameterTypeSet/FloatParameterType`` (in
     ``FloatParameterType``), and 1 other places; 1.1 line 808, 1.2 line 1101.

     UnitSet goes from required (it may be empty) to optional; an absent
     UnitSet and an empty one both mean no units, so nothing else changes.
     ToString and ValidRange are regrouped into one sequence in the same order.

429. .. _v1112-677:

     **1112-677** ``.../ContextAlarmList/ContextAlarm`` (in
     ``NumericContextAlarmType``), and 1 other places; 1.1 line 817, 1.2 line
     989.

     1.2 rewords the numeric context alarm description; the precedence point is
     item 1112-675.

430. .. _v1112-679:

     **1112-679** ``.../ContextAlarmList/ContextAlarm`` (in
     ``NumericContextAlarmType``); 1.1 line 817, 1.2 line 989.

     The numeric context alarm gains optional AncillaryDataSet and
     AlarmMultiRanges; older documents have neither.

431. .. _v1112-680:

     **1112-680** ``.../ContextAlarm/AlarmMultiRanges`` (in
     ``NumericContextAlarmType``); 1.2 line 5772.

     AlarmMultiRanges is added; its absence means no multi-range alarm, as in
     1.1.

432. .. _v1112-683:

     **1112-683** ``.../ChangeAlarmRanges/@rangeForm`` (in
     ``ChangeAlarmRangesType``), and 3 other places; 1.2 line 5411.

     rangeForm is added with default outside, which is how 1.1 nests its alarm
     ranges (most severe outermost).

     Related issue: `contradictory 33 <xtce-issues.html#contradictory-33>`__.

433. .. _v1112-684:

     **1112-684** ``.../ChangeAlarmRanges/@spanOfInterestInSamples`` (in
     ``ChangeAlarmRangesType``); 1.1 line 3136, 1.2 line 5532.

     The type changes from an unbounded XML integer to a 64-bit long with the
     same lower bound; only values beyond 2^63-1, which no real document needs,
     are lost.

434. .. _v1112-685:

     **1112-685** ``.../ChangeAlarmRanges/@spanOfInterestInSeconds`` (in
     ``ChangeAlarmRangesType``); 1.1 line 3137, 1.2 line 5533.

     spanOfInterestInSeconds goes from decimal to double; the same lexical
     numbers are read, held to double precision.

435. .. _v1112-686:

     **1112-686** ``.../ContextAlarm/ChangeAlarmRanges`` (in
     ``ChangeAlarmRangesType``), and 3 other places; 1.1 line 3113, 1.2 line
     5767.

     ChangeAlarmRanges gains an optional AncillaryDataSet; the ranges are
     unchanged.

436. .. _v1112-687:

     **1112-687** ``.../ChangeAlarmRanges/AncillaryDataSet`` (in
     ``ChangeAlarmRangesType``); 1.2 line 392.

     An optional AncillaryDataSet is added here; an older document has none,
     and having none means nothing new.

437. .. _v1112-688:

     **1112-688** ``.../ChangeAlarmRanges/CriticalRange`` (in
     ``FloatRangeType``), and 3 other places; 1.1 line 3006, 1.2 line 5400.

     1.2 adds a description of the critical change range; descriptive.

438. .. _v1112-689:

     **1112-689** ``.../ChangeAlarmRanges/DistressRange`` (in
     ``FloatRangeType``), and 3 other places; 1.1 line 3005, 1.2 line 5395.

     1.2 adds a description of the distress change range; descriptive.

439. .. _v1112-690:

     **1112-690** ``.../ChangeAlarmRanges/SevereRange`` (in
     ``FloatRangeType``), and 3 other places; 1.1 line 3007, 1.2 line 5405.

     1.2 adds a description of the severe change range; descriptive.

440. .. _v1112-691:

     **1112-691** ``.../ChangeAlarmRanges/WarningRange`` (in
     ``FloatRangeType``), and 3 other places; 1.1 line 3004, 1.2 line 5390.

     1.2 adds a description of the warning change range; descriptive.

441. .. _v1112-692:

     **1112-692** ``.../ChangeAlarmRanges/WatchRange`` (in ``FloatRangeType``),
     and 3 other places; 1.1 line 3003, 1.2 line 5385.

     1.2 adds a description of the watch change range; descriptive.

442. .. _v1112-693:

     **1112-693** ``.../ContextAlarm/ContextMatch`` (in ``ContextMatchType``);
     1.1 line 3096, 1.2 line 5788.

     1.2 adds a description of ContextMatch; descriptive.

443. .. _v1112-696:

     **1112-696** ``.../StaticAlarmRanges/AncillaryDataSet`` (in
     ``AlarmRangesType``), and 1 other places; 1.2 line 392.

     An optional AncillaryDataSet is added here; an older document has none,
     and having none means nothing new.

444. .. _v1112-697:

     **1112-697** ``.../FloatParameterType/DefaultAlarm`` (in
     ``NumericAlarmType``), and 3 other places; 1.1 line 813, 1.2 line 944.

     1.2 explains when an alarm belongs in DefaultAlarm versus
     ContextAlarmList; same meaning.

445. .. _v1112-699:

     **1112-699** ``.../FloatParameterType/DefaultAlarm`` (in
     ``NumericAlarmType``); 1.1 line 813, 1.2 line 944.

     The numeric default alarm gains optional AncillaryDataSet and
     AlarmMultiRanges; older documents have neither.

446. .. _v1112-700:

     **1112-700** ``.../DefaultAlarm/AlarmMultiRanges`` (in
     ``NumericAlarmType``); 1.2 line 5772.

     AlarmMultiRanges is added to the default alarm; absent means no
     multi-range alarm, as in 1.1.

447. .. _v1112-703:

     **1112-703** ``.../ValidRange/@validRangeAppliesToCalibrated``, and 1
     other places; 1.2 line 3416.

     validRangeAppliesToCalibrated moves onto ValidRange with the same default
     true that 1.1 gave it on the type; a 1.1 value is carried onto the
     ValidRange.

     Related issue: `contradictory 35 <xtce-issues.html#contradictory-35>`__.

448. .. _v1112-704:

     **1112-704** ``.../ParameterTypeSet/IntegerParameterType`` (in
     ``IntegerParameterType``); 1.1 line 762, 1.2 line 1091.

     1.2 adds a description of the integer parameter type; descriptive.

449. .. _v1112-707:

     **1112-707** ``.../IntegerParameterType/ValidRange``; 1.1 line 3082, 1.2
     line 3486.

     Integer ValidRange's 1.1 range description is dropped; the raw/calibrated
     question it shares with the float case is item 1112-701.

     Related issue: `contradictory 35 <xtce-issues.html#contradictory-35>`__.

450. .. _v1112-708:

     **1112-708** ``.../ParameterTypeSet/RelativeTimeParameterType`` (in
     ``RelativeTimeParameterType``); 1.1 line 854, 1.2 line 1111.

     1.2 adds a description of the relative time parameter type; descriptive.

451. .. _v1112-710:

     **1112-710** ``.../ParameterTypeSet/RelativeTimeParameterType`` (in
     ``RelativeTimeParameterType``); 1.1 line 854, 1.2 line 1111.

     RelativeTimeParameterType's nested sequences are flattened; the same
     children in the same order are allowed.

452. .. _v1112-711:

     **1112-711** ``.../ContextAlarmList/ContextAlarm`` (in
     ``TimeContextAlarmType``); 1.1 line 863, 1.2 line 5875.

     The time context alarm gains an optional AncillaryDataSet; the rest is
     unchanged.

453. .. _v1112-712:

     **1112-712** ``.../ChangePerSecondAlarmRanges/AncillaryDataSet`` (in
     ``TimeAlarmRangesType``); 1.2 line 392.

     An optional AncillaryDataSet is added here; an older document has none,
     and having none means nothing new.

454. .. _v1112-713:

     **1112-713** ``.../RelativeTimeParameterType/DefaultAlarm`` (in
     ``TimeAlarmType``); 1.1 line 859, 1.2 line 1210.

     The time default alarm gains an optional AncillaryDataSet; the rest is
     unchanged.

455. .. _v1112-714:

     **1112-714** ``.../ParameterTypeSet/StringParameterType`` (in
     ``StringParameterType``); 1.1 line 706, 1.2 line 1081.

     1.2 adds a description of the string parameter type's three size forms;
     descriptive.

456. .. _v1112-716:

     **1112-716** ``.../ParameterTypeSet/StringParameterType`` (in
     ``StringParameterType``); 1.1 line 706, 1.2 line 1081.

     UnitSet goes from required (it may be empty) to optional; an absent
     UnitSet and an empty one both mean no units, so nothing else changes.

457. .. _v1112-718:

     **1112-718** ``.../ContextAlarmList/ContextAlarm`` (in
     ``StringContextAlarmType``); 1.1 line 716, 1.2 line 5825.

     1.2 adds a description of a string context alarm; descriptive.

458. .. _v1112-719:

     **1112-719** ``.../ContextAlarmList/ContextAlarm`` (in
     ``StringContextAlarmType``); 1.1 line 715, 1.2 line 5842.

     The string context alarm gains an optional AncillaryDataSet and its
     StringAlarmList becomes optional.

459. .. _v1112-721:

     **1112-721** ``.../StringAlarmList/StringAlarm`` (in
     ``StringAlarmLevelType``); 1.1 line 3156, 1.2 line 5809.

     1.2 rewords the string alarm description and says the regular expression
     dialect is unspecified; 1.1 also left it open.

     Related issue: `undefined 40 <xtce-issues.html#undefined-40>`__.

460. .. _v1112-723:

     **1112-723** ``.../StringParameterType/DefaultAlarm`` (in
     ``StringAlarmType``); 1.1 line 3146, 1.2 line 5812.

     1.2 adds a description of the string DefaultAlarm, evaluated in list
     order; same meaning apart from the ordering point in 1112-720.

461. .. _v1112-724:

     **1112-724** ``.../StringParameterType/DefaultAlarm`` (in
     ``StringAlarmType``); 1.1 line 711, 1.2 line 1189.

     The string default alarm gains an optional AncillaryDataSet and its
     StringAlarmList becomes optional.

462. .. _v1112-725:

     **1112-725** ``.../StringParameterType/SizeRangeInCharacters`` (in
     ``IntegerRangeType``); 1.1 line 2124, 1.2 line 3592.

     1.2 documents SizeRangeInCharacters with wording about bits; 1.1 had no
     wording, so its element name (characters) stands.

     Related issue: `contradictory 8 <xtce-issues.html#contradictory-8>`__.

463. .. _v1112-726:

     **1112-726** ``.../CommandMetaData/StreamSet`` (in ``StreamSetType``); 1.1
     line 202, 1.2 line 175.

     1.2 documents StreamSet as unordered; descriptive.

464. .. _v1112-727:

     **1112-727** ``.../CustomStream/@decodedStreamRef`` (in
     ``CustomStreamType``); 1.1 line 1792, 1.2 line 2814.

     The reference changes from any string to the 1.2 reference pattern; every
     reference that can name a 1.1 item (1.1 names allow only letters, digits,
     '\_' and '-', 1.1 line 2746) still matches, so only references that could
     name nothing are refused; alias references are a separate point.

     Related issue: `contradictory 70 <xtce-issues.html#contradictory-70>`__.

465. .. _v1112-728:

     **1112-728** ``.../CustomStream/@encodedStreamRef`` (in
     ``CustomStreamType``); 1.1 line 1791, 1.2 line 2813.

     The reference changes from any string to the 1.2 reference pattern; every
     reference that can name a 1.1 item (1.1 names allow only letters, digits,
     '\_' and '-', 1.1 line 2746) still matches, so only references that could
     name nothing are refused; alias references are a separate point.

     Related issue: `contradictory 70 <xtce-issues.html#contradictory-70>`__.

466. .. _v1112-729:

     **1112-729** ``.../FixedFrameStream/@syncApertureInBits`` (in
     ``FixedFrameStreamType``); 1.1 line 1730, 1.2 line 2864.

     The type changes from an unbounded XML integer to a 64-bit long with the
     same lower bound; only values beyond 2^63-1, which no real document needs,
     are lost.

467. .. _v1112-730:

     **1112-730** ``.../ServiceRef/@serviceRef`` (in ``ServiceRefType``); 1.1
     line 266, 1.2 line 5226.

     The reference changes from any string to the 1.2 reference pattern; every
     reference that can name a 1.1 item (1.1 names allow only letters, digits,
     '\_' and '-', 1.1 line 2746) still matches, so only references that could
     name nothing are refused; alias references are a separate point.

     Related issue: `contradictory 70 <xtce-issues.html#contradictory-70>`__.

468. .. _v1112-731:

     **1112-731** ``.../FixedFrameStream/SyncStrategy`` (in
     ``FixedFrameSyncStrategyType``); 1.1 line 1696, 1.2 line 2873.

     1.2 adds a description of the fixed frame sync strategy; descriptive.

469. .. _v1112-732:

     **1112-732** ``.../SyncStrategy/@checkToLockGoodFrames`` (in
     ``FixedFrameSyncStrategyType``), and 1 other places; 1.1 line 1857, 1.2
     line 2939.

     The type changes from an unbounded XML integer to a 64-bit long with the
     same lower bound; only values beyond 2^63-1, which no real document needs,
     are lost.

470. .. _v1112-733:

     **1112-733** ``.../SyncStrategy/@maxBitErrorsInSyncPattern`` (in
     ``FixedFrameSyncStrategyType``), and 1 other places; 1.1 line 1858, 1.2
     line 2940.

     The type changes from an unbounded XML integer to a 64-bit long with the
     same lower bound; only values beyond 2^63-1, which no real document needs,
     are lost.

471. .. _v1112-734:

     **1112-734** ``.../SyncStrategy/@verifyToLockGoodFrames`` (in
     ``FixedFrameSyncStrategyType``), and 1 other places; 1.1 line 1856, 1.2
     line 2938.

     The type changes from an unbounded XML integer to a 64-bit long with the
     same lower bound; only values beyond 2^63-1, which no real document needs,
     are lost.

472. .. _v1112-737:

     **1112-737** ``.../AutoInvert/@badFramesToAutoInvert`` (in
     ``AutoInvertType``); 1.1 line 1852, 1.2 line 2796.

     The type changes from an unbounded XML integer to a 64-bit long with the
     same lower bound; only values beyond 2^63-1, which no real document needs,
     are lost.

473. .. _v1112-738:

     **1112-738** ``.../SyncStrategy/SyncPattern`` (in ``SyncPatternType``),
     and 1 other places; 1.1 line 1700, 1.2 line 2880.

     1.2 adds a cross-reference for SyncPattern; descriptive.

474. .. _v1112-740:

     **1112-740** ``.../SyncPattern/@bitLocationFromStartOfContainer`` (in
     ``SyncPatternType``); 1.1 line 1710, 1.2 line 2955.

     The type changes from an unbounded XML integer to a 64-bit long with the
     same lower bound; only values beyond 2^63-1, which no real document needs,
     are lost.

475. .. _v1112-741:

     **1112-741** ``.../SyncPattern/@maskLengthInBits`` (in
     ``SyncPatternType``); 1.1 line 1712, 1.2 line 2957.

     The type changes from an unbounded XML integer to a 64-bit long with the
     same lower bound; only values beyond 2^63-1, which no real document needs,
     are lost.

476. .. _v1112-742:

     **1112-742** ``.../SyncPattern/@patternLengthInBits`` (in
     ``SyncPatternType``); 1.1 line 1717, 1.2 line 2962.

     The type changes from an unbounded XML integer to a 64-bit long with the
     same lower bound; only values beyond 2^63-1, which no real document needs,
     are lost.

477. .. _v1112-744:

     **1112-744** ``.../Flag/@flagSizeInBits`` (in ``FlagType``); 1.1 line
     1756, 1.2 line 2828.

     The type changes from an unbounded XML integer to a 64-bit long with the
     same lower bound; only values beyond 2^63-1, which no real document needs,
     are lost.

478. .. _v1112-745:

     **1112-745** ``SpaceSystem/Header`` (in ``HeaderType``); 1.1 line 101, 1.2
     line 114.

     1.2 adds a description of a Header element or attribute; purely
     descriptive.

479. .. _v1112-746:

     **1112-746** ``.../Header/@classification`` (in ``HeaderType``); 1.1 line
     2581, 1.2 line 4588.

     1.2 adds a description of a Header element or attribute; purely
     descriptive.

480. .. _v1112-747:

     **1112-747** ``.../Header/@classificationInstructions`` (in
     ``HeaderType``); 1.1 line 2582, 1.2 line 4593.

     1.2 adds a description of a Header element or attribute; purely
     descriptive.

481. .. _v1112-748:

     **1112-748** ``.../Header/@date`` (in ``HeaderType``); 1.1 line 2580, 1.2
     line 4583.

     1.2 adds a description of a Header element or attribute; purely
     descriptive.

482. .. _v1112-749:

     **1112-749** ``.../Header/@validationStatus`` (in ``HeaderType``); 1.1
     line 2583, 1.2 line 4598.

     1.2 adds a description of a Header element or attribute; purely
     descriptive.

483. .. _v1112-750:

     **1112-750** ``.../Header/@version`` (in ``HeaderType``); 1.1 line 2579,
     1.2 line 4578.

     1.2 adds a description of a Header element or attribute; purely
     descriptive.

484. .. _v1112-751:

     **1112-751** ``.../Header/AuthorSet`` (in ``AuthorSetType``); 1.1 line
     2557, 1.2 line 4562.

     1.2 adds a description of a Header element or attribute; purely
     descriptive.

485. .. _v1112-753:

     **1112-753** ``.../AuthorSet/Author``; 1.1 line 2560, 1.2 line 4281.

     1.2 adds a description of a Header element or attribute; purely
     descriptive.

486. .. _v1112-754:

     **1112-754** ``.../Header/HistorySet`` (in ``HistorySetType``); 1.1 line
     2571, 1.2 line 4572.

     1.2 adds a description of a Header element or attribute; purely
     descriptive.

487. .. _v1112-756:

     **1112-756** ``.../HistorySet/History``; 1.1 line 2574, 1.2 line 4617.

     1.2 adds a description of a Header element or attribute; purely
     descriptive.

488. .. _v1112-757:

     **1112-757** ``.../Header/NoteSet`` (in ``NoteSetType``); 1.1 line 2564,
     1.2 line 4567.

     1.2 adds a description of a Header element or attribute; purely
     descriptive.

489. .. _v1112-759:

     **1112-759** ``.../NoteSet/Note``; 1.1 line 2567, 1.2 line 5024.

     1.2 adds a description of a Header element or attribute; purely
     descriptive.

490. .. _v1112-762:

     **1112-762** ``.../MessageRef/@messageRef`` (in ``MessageRefType``); 1.1
     line 411, 1.2 line 576.

     The reference changes from any string to the 1.2 reference pattern; every
     reference that can name a 1.1 item (1.1 names allow only letters, digits,
     '\_' and '-', 1.1 line 2746) still matches, so only references that could
     name nothing are refused; alias references are a separate point.

     Related issue: `contradictory 70 <xtce-issues.html#contradictory-70>`__.

491. .. _v1112-763:

     **1112-763** ``SpaceSystem/SpaceSystem`` (in ``SpaceSystemType``); 1.1
     line 114, 1.2 line 130.

     1.2 adds a description of nested SpaceSystems as namespaces; same meaning.

492. .. _v1112-764:

     **1112-764** ``SpaceSystem/TelemetryMetaData`` (in
     ``TelemetryMetaDataType``); 1.1 line 102, 1.2 line 119.

     1.2 adds a description of TelemetryMetaData; descriptive.

493. .. _v1112-765:

     **1112-765** ``.../MessageSet/@name`` (in ``MessageSetType``); 1.1 line
     253, 1.2 line 5108.

     *Descriptive.* MessageSet's name goes from any string to the 1.2 name
     pattern; nothing references a MessageSet, so a 1.1 name with characters
     1.2 refuses is a label 1.2 cannot keep.

494. .. _v1112-766:

     **1112-766** ``.../TelemetryMetaData/MessageSet`` (in ``MessageSetType``);
     1.1 line 230, 1.2 line 207.

     MessageSet gains optional LongDescription, AliasSet and AncillaryDataSet;
     older documents have none.

495. .. _v1112-767:

     **1112-767** ``.../MessageSet/AliasSet`` (in ``MessageSetType``); 1.2 line
     4495.

     An optional AliasSet is added to MessageSet; older documents have none.

496. .. _v1112-768:

     **1112-768** ``.../MessageSet/AncillaryDataSet`` (in ``MessageSetType``);
     1.2 line 4500.

     An optional AncillaryDataSet is added here; an older document has none,
     and having none means nothing new.

497. .. _v1112-769:

     **1112-769** ``.../MessageSet/LongDescription`` (in ``MessageSetType``);
     1.2 line 4490.

     An optional LongDescription is added to MessageSet; older documents have
     none.

From XTCE 1.2 to 1.3
====================

Kept in the model: 1.3 cannot say it (category iv), 1.2-1.3
-----------------------------------------------------------

1. .. _v1213-073:

   **1213-073** ``.../BinaryEncoding/@bitOrder`` (in
   ``ContainerBinaryDataEncodingType``); 1.2 line 3759.

   A CommandContainer's BinaryEncoding has a bitOrder in 1.2 that 1.3's
   container encoding type no longer has; a non-default value cannot be stated
   in 1.3.

   Related issue: `contradictory 2 <xtce-issues.html#contradictory-2>`__.

2. .. _v1213-074:

   **1213-074** ``.../BinaryEncoding/@byteOrder`` (in
   ``ContainerBinaryDataEncodingType``); 1.2 line 3760.

   A CommandContainer's BinaryEncoding has a byteOrder (name or byte list) in
   1.2 that 1.3 dropped; a non-default value cannot be stated in 1.3.

   Related issue: `contradictory 2 <xtce-issues.html#contradictory-2>`__.

Open points (category iii), 1.2-1.3
-----------------------------------

1. .. _v1213-006:

   **1213-006** ``.../Constant/@constantName`` (in ``ConstantType``); 1.2 line
   2424, 1.3 line 2551.

   constantName on an algorithm's Constant is optional in 1.2 but required in
   1.3.

   Open: 1.2 says the name is the variable the algorithm sees the value as, yet
   lets it be left out and never says how an unnamed constant reaches the
   algorithm.

   - refuse: reject a Constant without constantName, naming the option that
     relaxes it

   - answer-supplied: take the name from the answers file

   - positional: pass unnamed constants by their position among the inputs,
     under a generated name

   Recommended: refuse by default with answer-supplied as the option, since
   only the algorithm's author knows which variable the constant binds to; a
   generated name (the converter's current guess) can bind nothing.

2. .. _v1213-022:

   **1213-022** ``.../CRC/@bitsFromReference`` (in ``CRCType``), and 2 other
   places; 1.2 line 3749, 1.3 line 3960.

   The CRC's bitsFromReference gains a default of 0 in 1.3; 1.2 has no default
   and does not say what an absent offset means.

   Open: Whether a 1.2 CRC without bitsFromReference starts at the reference
   point itself is not stated, though it is the evident intent.

   - refuse: reject a 1.2 CRC without bitsFromReference

   - zero-offset: read the absent offset as 0, as 1.3 does

   Recommended: zero-offset as a selectable reading, since no other offset is
   plausible; refuse stays the default under the restrictive rule.

   Related issue: `undefined 25 <xtce-issues.html#undefined-25>`__ (related:
   what an error check covers).

3. .. _v1213-024:

   **1213-024** ``.../CRC/@direction`` (in ``CRCType``); 1.3 line 3955.

   1.3 adds CRC direction with default mostSignificantBitFirst; 1.2 has no such
   attribute, only reflectData and reflectRemainder.

   Open: 1.3 never says how direction combines with reflectData and
   reflectRemainder, so it is unclear whether applying the 1.3 default to a 1.2
   CRC leaves its computation as 1.2 meant.

   - no-op-default: treat the default direction as adding nothing, so only the
     reflect flags decide, as in 1.2

   - refuse: reject 1.2 CRCs until undefined 51 is settled

   Recommended: no-op-default, since a 1.2 CRC can only have meant what its
   reflect flags say, whatever 1.3's direction later means.

   Related issue: `undefined 51 <xtce-issues.html#undefined-51>`__.

4. .. _v1213-029:

   **1213-029** ``.../CRC/@width`` (in ``CRCType``); 1.2 line 3746, 1.3 line
   3940.

   The CRC's width is optional in 1.2 and required in 1.3.

   Open: 1.2 gives no width rule when it is absent; the truncated hex
   polynomial suggests 4 bits per hex digit, but that fails for widths that are
   not a multiple of 8 (hexBinary has whole bytes).

   - refuse: reject a CRC without width

   - from-polynomial: width is 4 times the polynomial's hex digits (the
     converter's current guess)

   - answer-supplied: take the width from the answers file

   Recommended: refuse by default with from-polynomial and answer-supplied as
   options, since from-polynomial is right for the common 8/16/32-bit CRCs but
   silently wrong for e.g. CRC-5.

   Related issue: `contradictory 59 <xtce-issues.html#contradictory-59>`__
   (related: polynomial form).

5. .. _v1213-047:

   **1213-047** ``.../DiscreteLookupList/@defaultValue`` (in
   ``DiscreteLookupListType``), and 1 other places; 1.3 line 4797.

   DiscreteLookupList gains a required defaultValue in 1.3; 1.2 has none and
   does not say what happens when no lookup matches.

   Open: The 1.2 result when no condition is true is undefined, and 1.3 cannot
   be read without a default.

   - refuse: reject a 1.2 list without a default

   - fail-on-no-match: keep no default and report an error for a sample where
     nothing matches

   - answer-supplied: take the default from the answers file (the converter's
     current approach)

   Recommended: fail-on-no-match, as it invents no value and fails exactly
   where 1.2 is silent; answer-supplied as a further choice.

6. .. _v1213-049:

   **1213-049** ``.../DynamicValue/LinearAdjustment`` (in
   ``LinearAdjustmentType``); 1.2 line 5729, 1.3 line 6147.

   1.3 states LinearAdjustment's defaults as slope 1 and intercept 0; in 1.2
   intercept defaults to 0 but slope has no default and no documentation (1.1
   defaulted it to 0).

   Open: What a 1.2 LinearAdjustment without slope means is unsaid.

   - reject: refuse a 1.2 LinearAdjustment that omits slope

   - slope-1: no scaling, as 1.3's default

   - slope-0: multiply by zero, as 1.1's default and the editor converter's
     current guess

   Recommended: Default reject, offering slope-1, since 1.2 dropped 1.1's
   default of 0 and 1.3 then named 1, the identity.

7. .. _v1213-050:

   **1213-050** ``.../LinearAdjustment/@slope`` (in ``LinearAdjustmentType``);
   1.2 line 5733, 1.3 line 6151.

   LinearAdjustment's slope gets a default of 1 in 1.3; in 1.2 it has none, so
   an absent slope has no stated meaning.

   Open: 1.2 does not say what a LinearAdjustment without slope does.

   - refuse: reject a 1.2 LinearAdjustment without slope

   - slope-one: use slope 1, the identity, as 1.3 does

   Recommended: slope-one as an option, as it is the only sensible reading and
   matches 1.3's wording; refuse remains the default.

8. .. _v1213-053:

   **1213-053** ``.../StringDataEncoding/Variable`` (in
   ``VariableStringType``), and 1 other places; 1.2 line 4103, 1.3 line 4372.

   A 1.2 Variable string must have a size source and may have LeadingSize
   and/or TerminationChar; 1.3 makes the size source optional and requires
   exactly one of LeadingSize or TerminationChar.

   Open: With neither LeadingSize nor TerminationChar, 1.2 does not say whether
   the string ends at a 00 terminator (the element's default, which XSD applies
   only to a present empty element) or fills the dynamic size; with both, 1.2
   says the terminator has no function.

   - refuse: reject a 1.2 Variable with neither or both

   - terminator-00: treat neither as TerminationChar 00 (the converter's
     current guess)

   - whole-allocation: the string occupies the whole dynamic size with no
     terminator (not expressible in a 1.3 Variable)

   - drop-terminator: with both present, ignore TerminationChar as 1.2's note
     says

   Recommended: refuse by default; offer terminator-00 and whole-allocation for
   neither, and drop-terminator for both, since 1.2 states the last and the
   first two are both plausible.

   Related issue: `contradictory 7 <xtce-issues.html#contradictory-7>`__ (both
   present); compare `contradictory 73 <xtce-issues.html#contradictory-73>`__.

9. .. _v1213-080:

   **1213-080** ``.../ArrayParameterRefEntry/RepeatEntry`` (in ``RepeatType``);
   1.2 line 5194, 1.3 line 5549.

   1.3 says a Count of 1 means no repetition and that Offset defaults to 0; 1.2
   said only that the structure repeats Count times.

   Open: Whether a 1.2 Count counts all appearances or the repeats after the
   first is unclear; the readings give different layouts for every count.

   - reject: refuse a 1.2 RepeatEntry

   - count-all: Count is the number of appearances, as 1.3 states

   - count-extra: Count is repeats after the first, as the Green Book says

   Recommended: Default reject, offering count-all, since 1.2's 'repeated X
   times' fits it and 1.3 and Yamcs read it so.

   Related issue: `contradictory 15 <xtce-issues.html#contradictory-15>`__.

10. .. _v1213-081:

    **1213-081** ``.../RepeatEntry/Count`` (in ``IntegerValueType``); 1.2 line
    5199, 1.3 line 5554.

    1.3 says Count is the number of appearances and must be positive, 1 being
    no repetition; 1.2 called it the count of repeated structures.

    Open: Same as for RepeatType: a 1.2 Count may count all appearances or only
    the extra ones, and whether 0 is allowed is unsaid.

    - reject: refuse a 1.2 RepeatEntry

    - count-all: Count is the number of appearances

    - count-extra: Count is repeats after the first

    Recommended: Default reject, offering count-all, as 1.3 and Yamcs read it.

    Related issue: `contradictory 15 <xtce-issues.html#contradictory-15>`__.

11. .. _v1213-082:

    **1213-082** ``.../RepeatEntry/Offset`` (in ``IntegerValueType``); 1.2 line
    5204, 1.3 line 5559.

    1.3 adds that Offset defaults to 0, must not be negative, and that no gap
    is reserved after the last repeat; 1.2 has Offset with no documentation at
    all.

    Open: In 1.2 it is unsaid whether the offset also follows the last repeat,
    which moves every later entry.

    - reject: refuse a 1.2 RepeatEntry with a non-zero Offset

    - no-trailing-gap: the offset lies only between repeats, as 1.3 states

    - trailing-gap: the offset also follows the last repeat

    Recommended: Default reject, offering no-trailing-gap, which is what 1.3
    states and tcs-xtce reads.

    Related issue: `contradictory 16 <xtce-issues.html#contradictory-16>`__.

12. .. _v1213-091:

    **1213-091** ``.../ArgumentAssignment/@argumentName`` (in
    ``ArgumentAssignmentType``); 1.2 line 1320, 1.3 line 1357.

    A block step's ArgumentAssignment argumentName may be a path in 1.2 but
    only a name with optional indices and members in 1.3.

    Open: 1.2 lets an argument reference be a slash path, but arguments are not
    SpaceSystem members, so it never says what a path to an argument names.

    - refuse: reject an argument reference containing a slash

    - last-segment: use the name after the last slash if it names an argument
      of the command concerned

    Recommended: refuse, since no 1.2 text gives a path to an argument any
    meaning (the converter already refuses).

    Related issue: `undefined 60 <xtce-issues.html#undefined-60>`__ (related).

13. .. _v1213-093:

    **1213-093** ``.../Argument/@initialValue`` (in ``ArgumentType``), and 1
    other places; 1.2 line 1630, 1.3 line 1689.

    1.3 adds that array and aggregate argument initial values are written in
    JSON; 1.2 lists forms only for scalar types, though it has array and
    aggregate argument types.

    Open: How a 1.2 document writes an initialValue for an array or aggregate
    argument is undefined.

    - reject: refuse an initialValue on a 1.2 array or aggregate argument

    - json: read it as 1.3's JSON form

    Recommended: Default reject, offering json, since 1.3's form is the only
    one any version describes.

    Related issue: `undefined 53 <xtce-issues.html#undefined-53>`__.

14. .. _v1213-094:

    **1213-094** ``.../ArgumentRefEntry/@argumentRef`` (in
    ``ArgumentArgumentRefEntryType``), and 1 other places; 1.2 line 228, 1.3
    line 265.

    ArgumentRefEntry's argumentRef may be a path in 1.2 but only a name with
    optional indices and members in 1.3.

    Open: 1.2 lets an argument reference be a slash path, but arguments are not
    SpaceSystem members, so it never says what a path to an argument names.

    - refuse: reject an argument reference containing a slash

    - last-segment: use the name after the last slash if it names an argument
      of the command concerned

    Recommended: refuse, since no 1.2 text gives a path to an argument any
    meaning (the converter already refuses).

15. .. _v1213-105:

    **1213-105** ``.../Derivation/ThisParameterOperand``; 1.2 line 2721, 1.3
    line 5290.

    In a ParameterToSet's Derivation, 1.2 called ThisParameterOperand the
    calibrator's value; 1.3 says it is the target parameter's calibrated value.

    Open: 'The calibrator's value' has no clear sense outside a calibrator, so
    a 1.2 ParameterToSet's operand may be the target's calibrated or raw value.

    - reject: refuse ThisParameterOperand in a 1.2 ParameterToSet Derivation

    - calibrated: the target parameter's engineering value, as 1.3 states

    - raw: the target's raw value, as tcs-xtce's calibrator-this:raw reads the
      calibrator case

    Recommended: Default reject, offering calibrated, since there is no
    calibrator here and 1.3 settles on it.

    Related issue: `ambiguous 5 <xtce-issues.html#ambiguous-5>`__.

16. .. _v1213-141:

    **1213-141** ``.../ContextAlarmList/ContextAlarm`` (in
    ``BinaryContextAlarmType``), and 3 other places; 1.2 line 5498, 1.3 line
    5881.

    XTCE 1.3 adds that a context alarm whose match holds and that has no alarm
    definition means no alarm, and that the first matching context wins; 1.2
    already gave first-match order but said nothing of an empty definition,
    which its schema allows.

    Open: In 1.2 a matching ContextAlarm with no alarm content may mean no
    alarm (it takes precedence as the first match) or may pass on to later
    contexts and the DefaultAlarm, as the Green Book's fall-through wording
    suggests.

    - reject: refuse a 1.2 context alarm that matches and defines no alarm (the
      default)

    - no-alarm: the context matched, so the level is normal

    - default-alarm: fall back to the default alarm

    Decided: a new open point, empty-context-alarm, with the three readings
    above, reject the default (the user, 2026-12-17).

    Related issue: `contradictory 82 <xtce-issues.html#contradictory-82>`__.

17. .. _v1213-148:

    **1213-148** ``.../ContextAlarmList/ContextAlarm`` (in
    ``EnumerationContextAlarmType``); 1.2 line 930, 1.3 line 967.

    XTCE 1.3 adds that a context alarm whose match holds and that has no alarm
    definition means no alarm, and that the first matching context wins; 1.2
    already gave first-match order but said nothing of an empty definition,
    which its schema allows.

    Open: In 1.2 a matching ContextAlarm with no alarm content may mean no
    alarm (it takes precedence as the first match) or may pass on to later
    contexts and the DefaultAlarm, as the Green Book's fall-through wording
    suggests.

    - reject: refuse a 1.2 context alarm that matches and defines no alarm (the
      default)

    - no-alarm: the context matched, so the level is normal

    - default-alarm: fall back to the default alarm

    Decided: a new open point, empty-context-alarm, with the three readings
    above, reject the default (the user, 2026-12-17).

    Related issue: `contradictory 82 <xtce-issues.html#contradictory-82>`__.

18. .. _v1213-157:

    **1213-157** ``.../ContextAlarmList/ContextAlarm`` (in
    ``NumericContextAlarmType``); 1.2 line 989, 1.3 line 1026.

    XTCE 1.3 adds that a context alarm whose match holds and that has no alarm
    definition means no alarm, and that the first matching context wins; 1.2
    already gave first-match order but said nothing of an empty definition,
    which its schema allows.

    Open: In 1.2 a matching ContextAlarm with no alarm content may mean no
    alarm (it takes precedence as the first match) or may pass on to later
    contexts and the DefaultAlarm, as the Green Book's fall-through wording
    suggests.

    - reject: refuse a 1.2 context alarm that matches and defines no alarm (the
      default)

    - no-alarm: the context matched, so the level is normal

    - default-alarm: fall back to the default alarm

    Decided: a new open point, empty-context-alarm, with the three readings
    above, reject the default (the user, 2026-12-17).

    Related issue: `contradictory 82 <xtce-issues.html#contradictory-82>`__.

19. .. _v1213-175:

    **1213-175** ``.../FixedFrameStream/ServiceRef`` (in ``ServiceRefType``);
    1.2 line 2844, 1.3 line 2987.

    1.2's ServiceRef holds a service name both as its text and in the required
    serviceRef attribute; 1.3 keeps only the attribute.

    Open: 1.2 does not say which reference wins when the text and the attribute
    name different services.

    - refuse-if-differ: accept when the text is empty or the same as
      serviceRef, refuse otherwise

    - attribute-wins: use serviceRef and drop the text (the converter's current
      choice, recording the loss)

    - text-wins: use the text

    Recommended: refuse-if-differ, since a matching or empty text loses nothing
    and a conflict has no stated resolution.

Different meaning, with a 1.3 equivalent (category ii), 1.2-1.3
---------------------------------------------------------------

1. .. _v1213-015:

   **1213-015** ``.../Encoding/@units`` (in ``EncodingType``); 1.2 line 3788,
   1.3 line 4024.

   The time encoding's units spell picoseconds with a capital S in 1.2; 1.3
   renames it and adds more units.

   In 1.3: units="picoseconds" for 1.2's picoSeconds; other 1.2 values are
   unchanged.

2. .. _v1213-048:

   **1213-048** ``.../DiscreteLookup/Comparison`` (in ``ComparisonType``); 1.2
   line 4410, 1.3 line 4684.

   XTCE 1.2 says integer constants in a comparison may carry 0x, 0o or 0b
   prefixes; 1.3 says integers are base 10, so a prefixed 1.2 value meant its
   value in the prefix's base.

   In 1.3: Write the decimal value (or keep the prefix under --resolve-open
   integer-prefix:prefixed).

   Related issue: `contradictory 46 <xtce-issues.html#contradictory-46>`__.

3. .. _v1213-055:

   **1213-055** ``.../Member/@initialValue`` (in ``MemberType``); 1.2 line
   3525, 1.3 line 3678.

   1.2 said integer member initial values may use 0b, 0o or 0x prefixes; 1.3
   says base 10 only (and extends the text to arguments), so a prefixed 1.2
   value meant its value in that base.

   In 1.3: Write the decimal value (or keep the prefix under --resolve-open
   integer-prefix:prefixed).

   Related issue: `contradictory 46 <xtce-issues.html#contradictory-46>`__.

4. .. _v1213-066:

   **1213-066** ``.../IntegerArgumentType/@initialValue`` (in
   ``IntegerArgumentType``); 1.2 line 3452, 1.3 line 3605.

   IntegerArgumentType's initialValue accepts any integer or a 0x/0o/0b string
   in 1.2 but only a decimal long in 1.3.

   In 1.3: Write the same number in decimal; a 1.2 value outside the long range
   (such as a large unsigned 64-bit value) has no 1.3 form and must be kept in
   tcs-xtce's model or refused.

5. .. _v1213-067:

   **1213-067** ``.../IntegerArgumentType/@initialValue`` (in
   ``IntegerArgumentType``), and 1 other places; 1.2 line 3452, 1.3 line 3605.

   1.2 said an integer type's initialValue may use 0b, 0o or 0x prefixes; 1.3
   says base 10, though the argument type's attribute still accepts the
   prefixed forms, so a prefixed 1.2 value meant its value in that base.

   In 1.3: Write the decimal value (or keep the prefix under --resolve-open
   integer-prefix:prefixed).

   Related issue: `contradictory 46 <xtce-issues.html#contradictory-46>`__.

6. .. _v1213-084:

   **1213-084** ``.../TimeAssociation/@unit`` (in ``TimeAssociationType``); 1.2
   line 1252, 1.3 line 1289.

   TimeAssociation's unit names change from 1.2's si\_\* / minute / day /
   julianYear list to 1.3's TimeUnitsType names.

   In 1.3: si\_nanosecond->nanoseconds, si\_microsecond->microseconds,
   si\_millsecond->milliseconds, si\_second->seconds, minute->minutes,
   day->days; julianYear (exactly 365.25 days) -> offset times 31557600 in
   seconds, since 1.3's years has no stated length.

   Related issue: `incomplete 4 <xtce-issues.html#incomplete-4>`__ (related:
   lengths of day and year).

7. .. _v1213-143:

   **1213-143** ``.../ContextAlarm/@minConformance`` (in
   ``BinaryContextAlarmType``), and 11 other places; 1.2 line 5444, 1.3 line
   5822.

   minConformance gets a schema default of 1 in 1.3, while 1.2 says an absent
   minConformance equals minViolations.

   In 1.3: Write minConformance equal to the alarm's minViolations when 1.2
   left it out and minViolations is not 1.

   Related issue: `contradictory 26 <xtce-issues.html#contradictory-26>`__.

8. .. _v1213-167:

   **1213-167** ``.../ChangePerSecondAlarmRanges/@timeUnits`` (in
   ``TimeAlarmRangesType``); 1.2 line 5869, 1.3 line 6291.

   ChangePerSecondAlarmRanges timeUnits spell picoseconds with a capital S in
   1.2; 1.3 renames it and adds units.

   In 1.3: timeUnits="picoseconds" for 1.2's picoSeconds.

Same meaning (category i), 1.2-1.3
----------------------------------

1. .. _v1213-000:

   **1213-000** ``SpaceSystem/@assetType`` (in ``SpaceSystemType``); 1.3 line
   141.

   1.3 adds an optional, purely descriptive assetType with default unknown; an
   older SpaceSystem lacking it is simply of unknown asset type, which changes
   no value.

2. .. _v1213-001:

   **1213-001** ``SpaceSystem/@name`` (in ``SpaceSystemType``), and 46 other
   places; 1.2 line 5003, 1.3 line 5334.

   1.3's name pattern also shuts out tab, but a normalizedString already turns
   a tab into a space before the pattern is checked, so both accept the same
   names.

   Related issue: `contradictory 32 <xtce-issues.html#contradictory-32>`__
   (related, not version-specific).

3. .. _v1213-002:

   **1213-002** ``SpaceSystem/@systemType`` (in ``SpaceSystemType``); 1.3 line
   136.

   1.3 adds an optional, purely descriptive systemType with default unknown;
   its absence in an older document affects no value.

4. .. _v1213-003:

   **1213-003** ``.../CustomAlgorithm/@triggerContainer`` (in
   ``InputOutputTriggerAlgorithmType``); 1.2 line 2489, 1.3 line 2624.

   The reference pattern changes form and shuts out spaces and tabs (which no
   1.2 name could hold); every reference that could resolve in 1.2 is still
   accepted and means the same.

5. .. _v1213-004:

   **1213-004** ``.../CustomAlgorithm/InputSet`` (in ``InputSetType``); 1.2
   line 2458, 1.3 line 2593.

   1.2 marks Constant optional inside a repeated choice; that only permits an
   empty pick, so the set of valid input lists is the same.

6. .. _v1213-005:

   **1213-005** ``.../InputSet/Constant`` (in ``ConstantType``); 1.2 line 2515,
   1.3 line 2654.

   1.3 adds a description of a custom algorithm's input Constant; no change in
   meaning.

7. .. _v1213-007:

   **1213-007** ``.../Constant/@constantName`` (in ``ConstantType``); 1.2 line
   2424, 1.3 line 2551.

   1.3 adds a description of constantName; no change in meaning.

8. .. _v1213-008:

   **1213-008** ``.../Constant/@value`` (in ``ConstantType``); 1.2 line 2425,
   1.3 line 2556.

   1.3 adds a description of a Constant's value; no change in meaning.

9. .. _v1213-009:

   **1213-009** ``.../InputSet/InputParameterInstanceRef`` (in
   ``InputParameterInstanceRefType``); 1.2 line 2514, 1.3 line 2649.

   1.3 adds a description of an algorithm's InputParameterInstanceRef; no
   change in meaning.

10. .. _v1213-010:

    **1213-010** ``.../InputParameterInstanceRef/@parameterRef`` (in
    ``InputParameterInstanceRefType``), and 14 other places; 1.2 line 1137, 1.3
    line 1174.

    The reference pattern also allows array indices and member paths in 1.3 and
    shuts out whitespace; every 1.2 reference that could resolve means the
    same.

11. .. _v1213-011:

    **1213-011** ``.../OnContainerUpdateTrigger/@containerRef`` (in
    ``OnContainerUpdateTriggerType``), and 6 other places; 1.2 line 2540, 1.3
    line 2683.

    The reference pattern changes form and shuts out spaces and tabs (which no
    1.2 name could hold); every reference that could resolve in 1.2 is still
    accepted and means the same.

12. .. _v1213-012:

    **1213-012** ``.../MathOperation/@outputParameterRef`` (in
    ``TriggeredMathOperationType``); 1.2 line 2610, 1.3 line 2753.

    The reference pattern also allows array indices and member paths in 1.3 and
    shuts out whitespace; every 1.2 reference that could resolve means the
    same.

13. .. _v1213-013:

    **1213-013** ``.../CommandMetaData/ArgumentTypeSet`` (in
    ``ArgumentTypeSetType``); 1.2 line 160, 1.3 line 197.

    The ArgumentTypeSet's choice lists the misspelled RelativeTimeAgumentType
    in 1.2 and RelativeTimeArgumentType in 1.3; same element, corrected
    spelling (see 1213-068).

14. .. _v1213-014:

    **1213-014** ``.../AbsoluteTimeArgumentType/@baseType`` (in
    ``AbsoluteTimeArgumentType``), and 15 other places; 1.2 line 3156, 1.3 line
    3309.

    The reference pattern changes form and shuts out spaces and tabs (which no
    1.2 name could hold); every reference that could resolve in 1.2 is still
    accepted and means the same.

15. .. _v1213-016:

    **1213-016** ``.../BinaryDataEncoding/@bitOrder`` (in
    ``BinaryDataEncodingType``), and 5 other places; 1.2 line 3759, 1.3 line
    3987.

    1.3 adds a short description of bitOrder on a binary encoding; no change in
    meaning.

16. .. _v1213-017:

    **1213-017** ``.../BinaryDataEncoding/@byteOrder`` (in
    ``BinaryDataEncodingType``), and 5 other places; 1.2 line 3760, 1.3 line
    3992.

    1.3 adds a short description of byteOrder on a binary encoding; no change
    in meaning.

17. .. _v1213-018:

    **1213-018** ``.../BinaryDataEncoding/ErrorDetectCorrect`` (in
    ``ErrorDetectCorrectType``), and 5 other places; 1.2 line 3757, 1.3 line
    3981.

    1.3 marks ErrorDetectCorrect inside a data encoding as deprecated in favor
    of the container's and describes its alternatives; it is still allowed, so
    an older document means the same.

    Related issue: `undefined 63 <xtce-issues.html#undefined-63>`__.

18. .. _v1213-020:

    **1213-020** ``.../BinaryDataEncoding/ErrorDetectCorrect`` (in
    ``ErrorDetectCorrectType``); 1.2 line 3757, 1.3 line 3981.

    1.3 lets ErrorDetectCorrect hold several checks and adds XOR; an older one
    with exactly one check means the same.

19. .. _v1213-021:

    **1213-021** ``.../ErrorDetectCorrect/CRC`` (in ``CRCType``); 1.2 line
    4547, 1.3 line 4830.

    1.3 adds a description of CRC as applied to a container; no change in
    meaning.

    Related issue: `undefined 63 <xtce-issues.html#undefined-63>`__.

20. .. _v1213-023:

    **1213-023** ``.../CRC/@bitsFromReference`` (in ``CRCType``), and 2 other
    places; 1.2 line 3749, 1.3 line 3960.

    1.3 adds that a non-zero bitsFromReference skips bits from the reference
    point; that was already what the attribute did.

21. .. _v1213-025:

    **1213-025** ``.../CRC/@parameterRef`` (in ``CRCType``); 1.3 line 3970.

    1.3 adds an optional parameterRef naming the parameter holding the CRC; its
    absence means no link, as in 1.2.

22. .. _v1213-026:

    **1213-026** ``.../CRC/@reference`` (in ``CRCType``), and 2 other places;
    1.2 line 3750, 1.3 line 3965.

    1.3 adds that the checked bits may be counted from the start or end of the
    container; that only explains the existing reference attribute.

23. .. _v1213-027:

    **1213-027** ``.../CRC/@reflectData`` (in ``CRCType``); 1.2 line 3747, 1.3
    line 3945.

    1.3 describes reflectData as input endianness, where 1.2 only describes it
    (in CRCType's annotation) as reversing bit order; tcs-xtce reads 1.3 as bit
    reflection too, so an older document means the same under that reading.

    Related issue: `ambiguous 11 <xtce-issues.html#ambiguous-11>`__.

24. .. _v1213-028:

    **1213-028** ``.../CRC/@reflectRemainder`` (in ``CRCType``); 1.2 line 3748,
    1.3 line 3950.

    1.3 describes reflectRemainder as output endianness, where 1.2 only
    describes it as reversing the result's bit order; under tcs-xtce's reading
    of ambiguous 11 the meaning is unchanged.

    Related issue: `ambiguous 11 <xtce-issues.html#ambiguous-11>`__.

25. .. _v1213-030:

    **1213-030** ``.../CRC/@width`` (in ``CRCType``); 1.2 line 3746, 1.3 line
    3940.

    1.3 adds that a CRC's width is the shift-register size, not necessarily the
    parameter's size; that explains the existing attribute.

26. .. _v1213-031:

    **1213-031** ``.../CRC/FinalXOR``; 1.2 line 3744, 1.3 line 3934.

    1.3 adds a description of FinalXOR as a hexadecimal value applied to the
    final register; no change in meaning.

27. .. _v1213-032:

    **1213-032** ``.../CRC/InitRemainder``; 1.2 line 3743, 1.3 line 3929.

    1.3 adds a description of InitRemainder as the register's starting
    hexadecimal value; no change in meaning.

    Related issue: `ambiguous 21 <xtce-issues.html#ambiguous-21>`__.

28. .. _v1213-033:

    **1213-033** ``.../CRC/Polynomial``; 1.2 line 3742, 1.3 line 3924.

    1.3 adds that Polynomial is in hexadecimal form as described for CRCType;
    no change in meaning for an older document.

    Related issue: `contradictory 59 <xtce-issues.html#contradictory-59>`__.

29. .. _v1213-034:

    **1213-034** ``.../ErrorDetectCorrect/Checksum`` (in ``ChecksumType``); 1.2
    line 4546, 1.3 line 4825.

    1.3 rewords the Checksum description to mention hash functions and
    container coverage; no change in meaning.

30. .. _v1213-036:

    **1213-036** ``.../Checksum/@hashSizeInBits`` (in ``ChecksumType``); 1.2
    line 2418, 1.3 line 2536.

    1.3 adds that the hash's internal size may exceed the stored value's size;
    that explains the existing hashSizeInBits.

31. .. _v1213-037:

    **1213-037** ``.../Checksum/@name`` (in ``ChecksumType``); 1.2 line 2391,
    1.3 line 2509.

    Wording fix to the description of the checksum name list.

32. .. _v1213-038:

    **1213-038** ``.../Checksum/@name=custom`` (in ``ChecksumType``); 1.2 line
    2391, 1.3 line 2509.

    1.3 adds that a custom checksum is documented in InputAlgorithm; no change
    in meaning.

33. .. _v1213-039:

    **1213-039** ``.../Checksum/@parameterRef`` (in ``ChecksumType``); 1.3 line
    2541.

    1.3 adds an optional parameterRef to Checksum; its absence means no link,
    as in 1.2.

34. .. _v1213-040:

    **1213-040** ``.../Checksum/InputAlgorithm`` (in ``InputAlgorithmType``);
    1.2 line 2383, 1.3 line 2493.

    1.3 adds that InputAlgorithm is for an algorithm not otherwise enumerated;
    no change in meaning.

35. .. _v1213-041:

    **1213-041** ``.../ErrorDetectCorrect/Parity`` (in ``ParityType``); 1.2
    line 4548, 1.3 line 4840.

    1.2 said parity bit positions count from zero; 1.3 drops that and treats
    bitsFromReference as an offset with 0 meaning no skip, which is the same
    counting.

    Related issue: `contradictory 14 <xtce-issues.html#contradictory-14>`__.

36. .. _v1213-043:

    **1213-043** ``.../Parity/@bitsFromReference`` (in ``ParityType``); 1.2
    line 3966, 1.3 line 4206.

    Parity's bitsFromReference goes from required to optional; every 1.2
    document already gives it.

37. .. _v1213-044:

    **1213-044** ``.../Parity/@parameterRef`` (in ``ParityType``); 1.3 line
    4216.

    1.3 adds an optional parameterRef to Parity; its absence means no link, as
    in 1.2.

38. .. _v1213-045:

    **1213-045** ``.../Parity/@type`` (in ``ParityType``); 1.2 line 3965, 1.3
    line 4201.

    1.3 adds a short description of the parity type; no change in meaning.

39. .. _v1213-046:

    **1213-046** ``.../ErrorDetectCorrect/XOR`` (in
    ``ErrorDetectCorrectType``); 1.3 line 4835.

    1.3 adds an XOR check, which a 1.2 document cannot contain.

40. .. _v1213-051:

    **1213-051** ``.../FloatDataEncoding/ContextCalibratorList`` (in
    ``ContextCalibratorListType``), and 1 other places; 1.2 line 3822, 1.3 line
    4058.

    1.3 adds that the first matching context calibrator takes precedence; 1.2's
    list type already said the first match decides.

41. .. _v1213-052:

    **1213-052** ``.../ContextCalibrator/ContextMatch`` (in
    ``ContextMatchType``); 1.2 line 4438, 1.3 line 4712.

    1.3 adds that with no match the default is used and that an empty context
    change removes the default; 1.2's schema, like 1.3's, requires a Calibrator
    in each context, so an older document cannot hold the empty case.

    Related issue: `contradictory 13 <xtce-issues.html#contradictory-13>`__.

42. .. _v1213-054:

    **1213-054** ``.../AggregateArgumentType/@initialValue`` (in
    ``AggregateArgumentType``), and 1 other places; 1.3 line 3176.

    1.3 adds an optional JSON initialValue to AggregateArgumentType; an older
    type without one means the same.

43. .. _v1213-056:

    **1213-056** ``.../Member/@typeRef`` (in ``MemberType``); 1.2 line 3524,
    1.3 line 3677.

    The reference pattern changes form and shuts out spaces and tabs (which no
    1.2 name could hold); every reference that could resolve in 1.2 is still
    accepted and means the same.

44. .. _v1213-057:

    **1213-057** ``.../ArrayArgumentType/@arrayTypeRef`` (in
    ``ArrayArgumentType``), and 1 other places; 1.2 line 3042, 1.3 line 3190.

    The reference pattern changes form and shuts out spaces and tabs (which no
    1.2 name could hold); every reference that could resolve in 1.2 is still
    accepted and means the same.

45. .. _v1213-058:

    **1213-058** ``.../ArrayArgumentType/@initialValue`` (in
    ``ArrayArgumentType``), and 1 other places; 1.3 line 3195.

    1.3 adds an optional JSON initialValue to ArrayArgumentType; an older type
    without one means the same.

46. .. _v1213-059:

    **1213-059** ``.../ArgumentInstanceRef/@argumentRef`` (in
    ``ArgumentInstanceRefType``); 1.2 line 1504, 1.3 line 1551.

    The argumentRef pattern widens from a plain name to also allow array
    indices and member paths; every 1.2 value still means the same argument.

47. .. _v1213-060:

    **1213-060** ``.../CustomAlgorithm/InputSet`` (in
    ``ArgumentInputSetType``); 1.2 line 1474, 1.3 line 1516.

    1.3 lets an argument algorithm's InputSet hold a Constant; older documents
    cannot, and mean the same.

48. .. _v1213-061:

    **1213-061** ``.../InputSet/Constant`` (in ``ArgumentInputSetType``); 1.3
    line 1540.

    Constant added to ArgumentInputSet in 1.3; nothing in an older document
    changes.

49. .. _v1213-062:

    **1213-062** ``.../Unit/@form=calibrated`` (in ``UnitType``); 1.2 line
    5302, 1.3 line 5662.

    1.3 adds a description of unit form calibrated; no change in meaning.

50. .. _v1213-063:

    **1213-063** ``.../Unit/@form=raw`` (in ``UnitType``); 1.2 line 5302, 1.3
    line 5662.

    1.3 adds a description of unit form raw; no change in meaning.

51. .. _v1213-064:

    **1213-064** ``.../Unit/@form=uncalibrated`` (in ``UnitType``); 1.2 line
    5302, 1.3 line 5662.

    1.3 adds a description of unit form uncalibrated; no change in meaning.

52. .. _v1213-068:

    **1213-068** ``.../ArgumentTypeSet/RelativeTimeAgumentType`` (in
    ``ArgumentTypeSetType``); 1.2 line 160, 1.3 line 197.

    The misspelled RelativeTimeAgumentType element is renamed
    RelativeTimeArgumentType; same content and meaning.

53. .. _v1213-069:

    **1213-069** ``.../StringArgumentType/@characterWidth`` (in
    ``StringArgumentType``), and 1 other places; 1.2 line 3581, 1.3 line 3734.

    1.3 adds a 32-bit characterWidth; older values 8 and 16 mean the same.

54. .. _v1213-070:

    **1213-070** ``.../StringArgumentType/@characterWidth`` (in
    ``StringArgumentType``), and 1 other places; 1.2 line 3581, 1.3 line 3734.

    1.3 adds that characterWidth is an optional sizing hint; no change in
    decoded meaning.

55. .. _v1213-071:

    **1213-071** ``.../CommandContainer/@idlePattern`` (in
    ``SequenceContainerType``); 1.2 line 627, 1.3 line 664.

    idlePattern's default is written 0x0 in 1.2 and 0 in 1.3, the same value.

    Related issue: `contradictory 21 <xtce-issues.html#contradictory-21>`__
    (related, not version-specific).

56. .. _v1213-072:

    **1213-072** ``.../CommandContainer/BinaryEncoding`` (in
    ``ContainerBinaryDataEncodingType``); 1.2 line 3695, 1.3 line 3892.

    1.3 rewords the command container's BinaryEncoding description to name the
    container; no change in meaning.

57. .. _v1213-075:

    **1213-075** ``.../CommandContainer/BinaryEncoding`` (in
    ``ContainerBinaryDataEncodingType``); 1.2 line 435, 1.3 line 472.

    A container's BinaryEncoding needs SizeInBits in 1.2 but not in 1.3; every
    1.2 form remains valid with the same meaning.

58. .. _v1213-076:

    **1213-076** ``.../BinaryEncoding/ErrorDetectCorrect`` (in
    ``ErrorDetectCorrectType``); 1.2 line 3757, 1.3 line 3897.

    1.3 adds a description of ErrorDetectCorrect in a container's binary
    encoding; no change in meaning.

59. .. _v1213-078:

    **1213-078** ``.../BinaryEncoding/SizeInBits`` (in ``IntegerValueType``);
    1.2 line 3702, 1.3 line 3902.

    1.3 rewords the container's SizeInBits to say it forces a fixed container
    length; that explains what it already did.

60. .. _v1213-083:

    **1213-083** ``.../TimeAssociation/@unit`` (in ``TimeAssociationType``);
    1.2 line 1252, 1.3 line 1289.

    TimeAssociation unit's default is si\_second in 1.2 and seconds in 1.3, the
    same unit.

61. .. _v1213-085:

    **1213-085** ``.../TimeAssociation/@unit`` (in ``TimeAssociationType``);
    1.2 line 1252, 1.3 line 1289.

    The documented default unit of a time association's offset is respelt from
    si\_second to seconds, the same unit (the enumeration's respelling is a
    separate item).

62. .. _v1213-086:

    **1213-086** ``.../StreamSegmentEntry/@streamRef`` (in
    ``StreamSegmentEntryType``), and 3 other places; 1.2 line 723, 1.3 line
    760.

    The reference pattern changes form and shuts out spaces and tabs (which no
    1.2 name could hold); every reference that could resolve in 1.2 is still
    accepted and means the same.

63. .. _v1213-087:

    **1213-087** ``.../MetaCommandStep/@metaCommandRef`` (in
    ``MetaCommandStepType``), and 1 other places; 1.2 line 1971, 1.3 line 2035.

    The reference pattern changes form and shuts out spaces and tabs (which no
    1.2 name could hold); every reference that could resolve in 1.2 is still
    accepted and means the same.

64. .. _v1213-088:

    **1213-088** ``.../MetaCommandStepList/MetaCommandStep`` (in
    ``MetaCommandStepType``); 1.2 line 1957, 1.3 line 2021.

    MetaCommandStep's child list names ArgumentAssigmentList in 1.2 and
    ArgumentAssignmentList in 1.3; a spelling fix (see 1213-089).

65. .. _v1213-089:

    **1213-089** ``.../MetaCommandStep/ArgumentAssigmentList`` (in
    ``MetaCommandStepType``); 1.2 line 1957, 1.3 line 2021.

    The misspelled ArgumentAssigmentList is renamed ArgumentAssignmentList;
    same content and meaning.

    Related issue: `contradictory 24 <xtce-issues.html#contradictory-24>`__
    (related, not version-specific).

66. .. _v1213-092:

    **1213-092** ``.../Argument/@argumentTypeRef`` (in ``ArgumentType``); 1.2
    line 1625, 1.3 line 1684.

    The reference pattern changes form and shuts out spaces and tabs (which no
    1.2 name could hold); every reference that could resolve in 1.2 is still
    accepted and means the same.

67. .. _v1213-095:

    **1213-095** ``.../ContextSignificanceList/ContextSignificance`` (in
    ``ContextSignificanceType``); 1.2 line 2133, 1.3 line 2197.

    1.3 rewords ContextSignificance to say the first matching context overrides
    the default; 1.2's list type already said so.

68. .. _v1213-096:

    **1213-096** ``.../Significance/@spaceSystemAtRisk`` (in
    ``SignificanceType``); 1.2 line 2056, 1.3 line 2120.

    The reference pattern changes form and shuts out spaces and tabs (which no
    1.2 name could hold); every reference that could resolve in 1.2 is still
    accepted and means the same.

69. .. _v1213-097:

    **1213-097** ``.../Interlock/@scopeToSpaceSystem`` (in ``InterlockType``);
    1.2 line 2168, 1.3 line 2232.

    The reference pattern changes form and shuts out spaces and tabs (which no
    1.2 name could hold); every reference that could resolve in 1.2 is still
    accepted and means the same.

70. .. _v1213-098:

    **1213-098** ``.../ParameterToSet/Derivation`` (in
    ``ArgumentMathOperationType``); 1.2 line 2197, 1.3 line 2261.

    The Derivation's description follows its type change from MathOperationType
    to ArgumentMathOperationType and drops the postfix tutorial; the
    documentation change itself alters no meaning (the type change is its own
    item).

71. .. _v1213-100:

    **1213-100** ``.../Derivation/@name`` (in ``ArgumentMathOperationType``);
    1.2 line 2659.

    *Descriptive.* ParameterToSet's Derivation loses its optional name in 1.3,
    as it is no longer a calibrator type.

72. .. _v1213-101:

    **1213-101** ``.../Derivation/@shortDescription`` (in
    ``ArgumentMathOperationType``); 1.2 line 2664.

    *Descriptive.* ParameterToSet's Derivation loses its optional
    shortDescription in 1.3.

73. .. _v1213-102:

    **1213-102** ``.../ParameterToSet/Derivation`` (in
    ``ArgumentMathOperationType``); 1.2 line 2197, 1.3 line 2261.

    *Descriptive.* Derivation drops AncillaryDataSet and gains
    ArgumentInstanceRefOperand in 1.3; the operand list of an older document
    means the same.

74. .. _v1213-103:

    **1213-103** ``.../Derivation/AncillaryDataSet`` (in
    ``ArgumentMathOperationType``); 1.2 line 2653.

    *Descriptive.* Derivation's AncillaryDataSet is gone in 1.3.

75. .. _v1213-104:

    **1213-104** ``.../Derivation/ArgumentInstanceRefOperand`` (in
    ``ArgumentMathOperationType``); 1.3 line 5305.

    1.3 adds ArgumentInstanceRefOperand to Derivation; an older document cannot
    use it.

76. .. _v1213-106:

    **1213-106** ``.../TransmissionConstraintList/TransmissionConstraint`` (in
    ``TransmissionConstraintType``); 1.2 line 2323, 1.3 line 2397.

    1.3 adds a description of TransmissionConstraint; no change in meaning.

77. .. _v1213-107:

    **1213-107** ``.../TransmissionConstraintList/TransmissionConstraint`` (in
    ``TransmissionConstraintType``); 1.2 line 2323, 1.3 line 2397.

    TransmissionConstraint gains an optional ArgumentRestrictionList in 1.3;
    without one the constraint applies whatever the arguments, as in 1.2.

78. .. _v1213-108:

    **1213-108** ``.../TransmissionConstraint/ArgumentRestrictionList`` (in
    ``TransmissionConstraintType``); 1.3 line 2372.

    ArgumentRestrictionList added to TransmissionConstraint; its absence means
    no restriction.

79. .. _v1213-109:

    **1213-109** ``.../MetaCommand/VerifierSet`` (in ``VerifierSetType``); 1.2
    line 2342, 1.3 line 2420.

    Spelling fix in the verifier set description.

80. .. _v1213-110:

    **1213-110** ``.../VerifierSet/AcceptedVerifier`` (in
    ``AcceptedVerifierType``); 1.2 line 2350, 1.3 line 2440.

    The accepting party is now called the destination rather than the
    SpaceSystem; same meaning.

81. .. _v1213-112:

    **1213-112** ``.../VerifierSet/AcceptedVerifier`` (in
    ``AcceptedVerifierType``), and 4 other places; 1.2 line 2350, 1.3 line
    2440.

    AcceptedVerifier's content gains an optional ArgumentRestrictionList in
    1.3; without it the verifier applies for all argument values, as in 1.2.

82. .. _v1213-113:

    **1213-113** ``.../AcceptedVerifier/ArgumentRestrictionList`` (in
    ``AcceptedVerifierType``); 1.3 line 1941.

    ArgumentRestrictionList added to AcceptedVerifier; its absence means the
    verifier is not restricted, as in 1.2.

83. .. _v1213-115:

    **1213-115** ``.../VerifierSet/CompleteVerifier`` (in
    ``CompleteVerifierType``); 1.2 line 2353, 1.3 line 2455.

    1.3 adds a note that some verifiers may not take part because of an
    argument restriction; no change in meaning.

84. .. _v1213-117:

    **1213-117** ``.../VerifierSet/CompleteVerifier`` (in
    ``CompleteVerifierType``), and 1 other places; 1.2 line 2353, 1.3 line
    2455.

    CompleteVerifier's content gains an optional ArgumentRestrictionList in
    1.3; without it the verifier applies for all argument values, as in 1.2.

85. .. _v1213-118:

    **1213-118** ``.../CompleteVerifier/ArgumentRestrictionList`` (in
    ``CompleteVerifierType``); 1.3 line 1941.

    ArgumentRestrictionList added to CompleteVerifier; its absence means the
    verifier is not restricted, as in 1.2.

86. .. _v1213-119:

    **1213-119** ``.../VerifierSet/ExecutionVerifier`` (in
    ``ExecutionVerifierType``); 1.2 line 2352, 1.3 line 2450.

    1.3 adds a description of the execution verifier and its progress element;
    no change in meaning.

87. .. _v1213-120:

    **1213-120** ``.../VerifierSet/ExecutionVerifier`` (in
    ``ExecutionVerifierType``); 1.2 line 2352, 1.3 line 2450.

    ExecutionVerifier's content gains an optional ArgumentRestrictionList in
    1.3; without it the verifier applies for all argument values, as in 1.2.

88. .. _v1213-121:

    **1213-121** ``.../ExecutionVerifier/ArgumentRestrictionList`` (in
    ``ExecutionVerifierType``); 1.3 line 1941.

    ArgumentRestrictionList added to ExecutionVerifier; its absence means the
    verifier is not restricted, as in 1.2.

89. .. _v1213-122:

    **1213-122** ``.../VerifierSet/FailedVerifier`` (in
    ``FailedVerifierType``); 1.2 line 2354, 1.3 line 2460.

    1.3 adds a description of FailedVerifier and timeToWait; no change in
    meaning.

90. .. _v1213-123:

    **1213-123** ``.../FailedVerifier/ArgumentRestrictionList`` (in
    ``FailedVerifierType``); 1.3 line 1941.

    ArgumentRestrictionList added to FailedVerifier; its absence means the
    verifier is not restricted, as in 1.2.

91. .. _v1213-124:

    **1213-124** ``.../VerifierSet/QueuedVerifier`` (in
    ``QueuedVerifierType``); 1.2 line 2351, 1.3 line 2445.

    The scheduling party is now called the destination rather than the
    SpaceSystem; same meaning.

92. .. _v1213-126:

    **1213-126** ``.../QueuedVerifier/ArgumentRestrictionList`` (in
    ``QueuedVerifierType``); 1.3 line 1941.

    ArgumentRestrictionList added to QueuedVerifier; its absence means the
    verifier is not restricted, as in 1.2.

93. .. _v1213-127:

    **1213-127** ``.../VerifierSet/ReceivedVerifier`` (in
    ``ReceivedVerifierType``); 1.2 line 2349, 1.3 line 2435.

    The receiving party is now called the destination rather than the
    SpaceSystem; same meaning.

94. .. _v1213-129:

    **1213-129** ``.../ReceivedVerifier/ArgumentRestrictionList`` (in
    ``ReceivedVerifierType``); 1.3 line 1941.

    ArgumentRestrictionList added to ReceivedVerifier; its absence means the
    verifier is not restricted, as in 1.2.

95. .. _v1213-130:

    **1213-130** ``.../VerifierSet/SentFromRangeVerifier`` (in
    ``SentFromRangeVerifierType``); 1.2 line 2348, 1.3 line 2430.

    The note that this verifier comes from outside the spacecraft is softened
    from 'obviously' to 'typically'; no change in decoding or verification.

96. .. _v1213-132:

    **1213-132** ``.../SentFromRangeVerifier/ArgumentRestrictionList`` (in
    ``SentFromRangeVerifierType``); 1.3 line 1941.

    ArgumentRestrictionList added to SentFromRangeVerifier; its absence means
    the verifier is not restricted, as in 1.2.

97. .. _v1213-133:

    **1213-133** ``.../VerifierSet/TransferredToRangeVerifier`` (in
    ``TransferredToRangeVerifierType``); 1.2 line 2347, 1.3 line 2425.

    The note that this verifier comes from outside the spacecraft is softened
    from 'obviously' to 'typically'; no change in decoding or verification.

98. .. _v1213-135:

    **1213-135** ``.../TransferredToRangeVerifier/ArgumentRestrictionList`` (in
    ``TransferredToRangeVerifierType``); 1.3 line 1941.

    ArgumentRestrictionList added to TransferredToRangeVerifier; its absence
    means the verifier is not restricted, as in 1.2.

99. .. _v1213-136:

    **1213-136** ``.../MetaCommandSet/MetaCommandRef``; 1.2 line 1940, 1.3 line
    2004.

    The reference pattern changes form and shuts out spaces and tabs (which no
    1.2 name could hold); every reference that could resolve in 1.2 is still
    accepted and means the same.

100. .. _v1213-138:

     **1213-138** ``.../Parameter/@parameterTypeRef`` (in ``ParameterType``);
     1.2 line 1062, 1.3 line 1099.

     The reference pattern changes form and shuts out spaces and tabs (which no
     1.2 name could hold); every reference that could resolve in 1.2 is still
     accepted and means the same.

101. .. _v1213-139:

     **1213-139** ``.../ParameterTypeSet/BinaryParameterType`` (in
     ``BinaryParameterType``); 1.2 line 1096, 1.3 line 1133.

     BinaryParameterType's BinaryContextAlarmList child is called
     ContextAlarmList in 1.3 (see 1213-140).

102. .. _v1213-140:

     **1213-140** ``.../BinaryParameterType/BinaryContextAlarmList`` (in
     ``BinaryParameterType``); 1.2 line 1096, 1.3 line 1133.

     BinaryContextAlarmList is renamed ContextAlarmList for binary parameter
     types; same content.

103. .. _v1213-142:

     **1213-142** ``.../ContextAlarm/@disabled`` (in
     ``BinaryContextAlarmType``), and 11 other places; 1.3 line 5827.

     1.3 adds disabled to alarms with default false, which leaves an older
     alarm enabled as it was.

     Related issue: `ambiguous 14 <xtce-issues.html#ambiguous-14>`__ (related,
     1.3 only).

104. .. _v1213-144:

     **1213-144** ``.../ContextAlarmList/ContextAlarm`` (in
     ``BinaryContextAlarmType``), and 1 other places; 1.2 line 5498, 1.3 line
     5881.

     A one-time sequence around the optional AlarmConditions/CustomAlarm choice
     is removed; the content accepted and its meaning are the same.

105. .. _v1213-145:

     **1213-145** ``.../BinaryParameterType/DefaultAlarm`` (in
     ``BinaryAlarmType``), and 1 other places; 1.2 line 869, 1.3 line 906.

     A one-time sequence around the optional AlarmConditions/CustomAlarm choice
     is removed; the content accepted and its meaning are the same.

106. .. _v1213-147:

     **1213-147** ``.../BooleanParameterType/ContextAlarmList`` (in
     ``BooleanContextAlarmListType``); 1.2 line 5519, 1.3 line 5906.

     1.3 adds a description of the boolean context alarm list; no change in
     meaning.

107. .. _v1213-149:

     **1213-149** ``.../ContextAlarm/@defaultAlarmLevel=critical`` (in
     ``EnumerationContextAlarmType``), and 6 other places; 1.2 line 5673, 1.3
     line 6091.

     1.3 adds a description of the critical alarm level; no change in meaning.

     Related issue: `contradictory 63 <xtce-issues.html#contradictory-63>`__.

108. .. _v1213-150:

     **1213-150** ``.../ContextAlarm/@defaultAlarmLevel=distress`` (in
     ``EnumerationContextAlarmType``), and 6 other places; 1.2 line 5673, 1.3
     line 6091.

     1.3 adds a description of the distress alarm level; no change in meaning.

     Related issue: `contradictory 63 <xtce-issues.html#contradictory-63>`__.

109. .. _v1213-151:

     **1213-151** ``.../ContextAlarm/@defaultAlarmLevel=normal`` (in
     ``EnumerationContextAlarmType``), and 6 other places; 1.2 line 5673, 1.3
     line 6091.

     1.3 adds a description of the normal alarm level; no change in meaning.

110. .. _v1213-152:

     **1213-152** ``.../ContextAlarm/@defaultAlarmLevel=severe`` (in
     ``EnumerationContextAlarmType``), and 6 other places; 1.2 line 5673, 1.3
     line 6091.

     1.3 marks the severe alarm level deprecated but keeps it; an older
     document means the same.

111. .. _v1213-153:

     **1213-153** ``.../ContextAlarm/@defaultAlarmLevel=warning`` (in
     ``EnumerationContextAlarmType``), and 6 other places; 1.2 line 5673, 1.3
     line 6091.

     1.3 adds a description of the warning alarm level; no change in meaning.

112. .. _v1213-154:

     **1213-154** ``.../ContextAlarm/@defaultAlarmLevel=watch`` (in
     ``EnumerationContextAlarmType``), and 6 other places; 1.2 line 5673, 1.3
     line 6091.

     1.3 marks the watch alarm level deprecated but keeps it; an older document
     means the same.

113. .. _v1213-155:

     **1213-155** ``.../ContextAlarmList/ContextAlarm`` (in
     ``EnumerationContextAlarmType``); 1.2 line 930, 1.3 line 967.

     A one-time sequence around the optional AlarmConditions/CustomAlarm choice
     is removed; the content accepted and its meaning are the same.

114. .. _v1213-156:

     **1213-156** ``.../EnumeratedParameterType/DefaultAlarm`` (in
     ``EnumerationAlarmType``); 1.2 line 911, 1.3 line 948.

     A one-time sequence around the optional AlarmConditions/CustomAlarm choice
     is removed; the content accepted and its meaning are the same.

115. .. _v1213-158:

     **1213-158** ``.../ContextAlarmList/ContextAlarm`` (in
     ``NumericContextAlarmType``); 1.2 line 989, 1.3 line 1026.

     A one-time sequence around the optional AlarmConditions/CustomAlarm choice
     is removed; the content accepted and its meaning are the same.

116. .. _v1213-159:

     **1213-159** ``.../ContextAlarm/AlarmMultiRanges`` (in
     ``AlarmMultiRangesType``); 1.2 line 5452, 1.3 line 5835.

     1.3 spells out the inside and outside forms in interval notation and fixes
     a spelling; the inclusive-bound question it raises is the same open point
     in both versions.

     Related issue: `ambiguous 13 <xtce-issues.html#ambiguous-13>`__.

117. .. _v1213-160:

     **1213-160** ``.../AlarmMultiRanges/Range`` (in ``MultiRangeType``); 1.2
     line 5459, 1.3 line 5842.

     Same rewording as for AlarmMultiRanges, on its Range; no change in
     meaning.

     Related issue: `ambiguous 13 <xtce-issues.html#ambiguous-13>`__.

118. .. _v1213-161:

     **1213-161** ``.../Range/@rangeForm`` (in ``MultiRangeType``), and 3 other
     places; 1.2 line 5742, 1.3 line 6160.

     1.3 explains rangeForm with interval notation and renames green to normal
     in the inverted band list; outside stays the default, so the meaning is
     unchanged.

     Related issue: `ambiguous 13 <xtce-issues.html#ambiguous-13>`__.

119. .. _v1213-162:

     **1213-162** ``.../FloatParameterType/DefaultAlarm`` (in
     ``NumericAlarmType``); 1.2 line 944, 1.3 line 981.

     A one-time sequence around the optional AlarmConditions/CustomAlarm choice
     is removed; the content accepted and its meaning are the same.

120. .. _v1213-163:

     **1213-163** ``.../FloatParameterType/ValidRange``; 1.2 line 3409, 1.3
     line 3562.

     1.3 expands the float ValidRange description with an example and says the
     effect of an unreasonable value is implementation dependent; 1.2 already
     called such values unreasonable and not alarms.

     Related issue: `contradictory 34 <xtce-issues.html#contradictory-34>`__.

121. .. _v1213-164:

     **1213-164** ``.../IntegerParameterType/ValidRange``; 1.2 line 3482, 1.3
     line 3635.

     1.3 expands the integer ValidRange description in the same way; same
     meaning.

     Related issue: `contradictory 34 <xtce-issues.html#contradictory-34>`__.

122. .. _v1213-165:

     **1213-165** ``.../RelativeTimeParameterType/ContextAlarmList`` (in
     ``TimeContextAlarmListType``); 1.2 line 5873, 1.3 line 6299.

     1.3 adds a description of the relative time context alarm list; no change
     in meaning.

123. .. _v1213-166:

     **1213-166** ``.../ContextAlarmList/ContextAlarm`` (in
     ``TimeContextAlarmType``); 1.2 line 5875, 1.3 line 6304.

     A one-time sequence around the optional AlarmConditions/CustomAlarm choice
     is removed; the content accepted and its meaning are the same.

124. .. _v1213-168:

     **1213-168** ``.../ChangePerSecondAlarmRanges/@timeUnits`` (in
     ``TimeAlarmRangesType``); 1.2 line 5869, 1.3 line 6291.

     1.3 documents timeUnits' default of seconds, which 1.2's schema already
     had.

125. .. _v1213-169:

     **1213-169** ``.../RelativeTimeParameterType/DefaultAlarm`` (in
     ``TimeAlarmType``); 1.2 line 1210, 1.3 line 1247.

     A one-time sequence around the optional AlarmConditions/CustomAlarm choice
     is removed; the content accepted and its meaning are the same.

126. .. _v1213-170:

     **1213-170** ``.../StringParameterType/ContextAlarmList`` (in
     ``StringContextAlarmListType``); 1.2 line 5837, 1.3 line 6255.

     1.3 corrects the string context alarm list's description, which 1.2 copied
     from the numeric one; no change in meaning.

127. .. _v1213-171:

     **1213-171** ``.../ContextAlarmList/ContextAlarm`` (in
     ``StringContextAlarmType``); 1.2 line 5842, 1.3 line 6260.

     A one-time sequence around the optional AlarmConditions/CustomAlarm choice
     is removed; the content accepted and its meaning are the same.

128. .. _v1213-172:

     **1213-172** ``.../StringParameterType/DefaultAlarm`` (in
     ``StringAlarmType``); 1.2 line 1189, 1.3 line 1226.

     A one-time sequence around the optional AlarmConditions/CustomAlarm choice
     is removed; the content accepted and its meaning are the same.

129. .. _v1213-173:

     **1213-173** ``.../CustomStream/@decodedStreamRef`` (in
     ``CustomStreamType``); 1.2 line 2814, 1.3 line 2957.

     The reference pattern changes form and shuts out spaces and tabs (which no
     1.2 name could hold); every reference that could resolve in 1.2 is still
     accepted and means the same.

130. .. _v1213-174:

     **1213-174** ``.../CustomStream/@encodedStreamRef`` (in
     ``CustomStreamType``); 1.2 line 2813, 1.3 line 2956.

     The reference pattern changes form and shuts out spaces and tabs (which no
     1.2 name could hold); every reference that could resolve in 1.2 is still
     accepted and means the same.

131. .. _v1213-176:

     **1213-176** ``.../ServiceRef/@serviceRef`` (in ``ServiceRefType``); 1.2
     line 5226, 1.3 line 5583.

     The reference pattern changes form and shuts out spaces and tabs (which no
     1.2 name could hold); every reference that could resolve in 1.2 is still
     accepted and means the same.

132. .. _v1213-177:

     **1213-177** ``.../MessageRef/@messageRef`` (in ``MessageRefType``); 1.2
     line 576, 1.3 line 613.

     The reference pattern changes form and shuts out spaces and tabs (which no
     1.2 name could hold); every reference that could resolve in 1.2 is still
     accepted and means the same.


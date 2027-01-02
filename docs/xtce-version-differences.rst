===============================================
Differences in meaning between XTCE 1.2 and 1.3
===============================================

.. contents:: Contents
   :depth: 2
   :local:

Purpose
=======

tcs-xtce reads XTCE 1.2 documents as well as 1.3 ones. To read a 1.2
document without changing what it says, tcs-xtce must know every place
where 1.2 means something other than 1.3 does. This is that list: every
difference found between the XTCE 1.2 and 1.3 schemas, each sorted by
what it means for reading a 1.2 document.

tcs-xtce doesn't read XTCE 1.1, and refuses a 1.1 document. An earlier
edition of this list covered the differences between the 1.1 and 1.2
schemas too; they were taken out when tcs-xtce stopped reading 1.1
(2026-12-25).

It is the list the reading of older versions is built from, and a
record of the decisions that reading needs. Every open point has been
decided, and each entry says how; decisions are numbered as they were
put to the user.

How the list was made
=====================

The two schemas were compared by a program that walks both from the root ``SpaceSystem`` element at once,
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
``SpaceSystem``; 1.3's unused ``ByteType`` can't occur in a document and
so isn't compared.

The renames the comparison follows are those the editor's converter
knows, each the same element under another name:
``RelativeTimeAgumentType`` to ``RelativeTimeArgumentType``; a
``BinaryParameterType``'s ``BinaryContextAlarmList`` to
``ContextAlarmList``; ``ArgumentAssigmentList`` to
``ArgumentAssignmentList``.

The schemas
===========

.. list-table:: The schemas compared
   :header-rows: 1
   :widths: 15 45 40

   * - Version
     - Where OMG publishes it
     - Namespace
   * - 1.2
     - https://www.omg.org/spec/XTCE/20180204/SpaceSystem.xsd
     - ``http://www.omg.org/spec/XTCE/20180204``
   * - 1.3
     - https://www.omg.org/spec/XTCE/20250214/SpaceSystem.xsd
     - ``http://www.omg.org/spec/XTCE/20250214``

OMG doesn't allow its schemas to be redistributed, so none is in this
repository; ``make -C references editor`` downloads them, as
``xtce-1.2.xsd`` and ``xtce-1.3.xsd``. Everything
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

Each entry is named by the step and a number, such as ``1213-073``,
which stays the same as long as the schemas do.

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

   Decided: decision A: an open point, container-order, refused (the user,
   2026-12-17). Its reading ignore, which took the container's orders to
   have no effect, each entry using its own, as 660.1-G-2 4.3.4.7 note 1
   says, was dropped, as the 1.2 schema's annotation gives them an effect
   (the user, 2026-12-31).

   Related issue: `contradictory 2 <xtce-issues.html#contradictory-2>`__.

2. .. _v1213-074:

   **1213-074** ``.../BinaryEncoding/@byteOrder`` (in
   ``ContainerBinaryDataEncodingType``); 1.2 line 3760.

   A CommandContainer's BinaryEncoding has a byteOrder (name or byte list) in
   1.2 that 1.3 dropped; a non-default value cannot be stated in 1.3.

   Decided: decision A: an open point, container-order, refused (the user,
   2026-12-17). Its reading ignore, which took the container's orders to
   have no effect, each entry using its own, as 660.1-G-2 4.3.4.7 note 1
   says, was dropped, as the 1.2 schema's annotation gives them an effect
   (the user, 2026-12-31).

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

   Decided: decision 1: refused, with no other reading. (the user, 2026-12-17)

   Issue: `undefined 163 <xtce-issues.html#undefined-163>`__.

2. .. _v1213-022:

   **1213-022** ``.../CRC/@bitsFromReference`` (in ``CRCType``), and 2 other
   places; 1.2 line 3749, 1.3 line 3960.

   The CRC's bitsFromReference gains a default of 0 in 1.3; 1.2 has no default
   and does not say what an absent offset means.

   Open: Whether a 1.2 CRC without bitsFromReference starts at the reference
   point itself is not stated, though it is the evident intent.

   - reject: refuse a 1.2 CRC that has no bitsFromReference (the default)

   - zero-offset: the CRC starts at the reference point itself

   Decided: decision 2: an open point, reject by default, offering zero-offset.
   (the user, 2026-12-17)

   Decided: the same point, v12-crc-offset, covered an XTCE 1.1 CRC with no
   bitsFromReference too, with the same readings (the user, 2026-12-17),
   until tcs-xtce stopped reading XTCE 1.1 (the user, 2026-12-25).

   Related issue: `undefined 25 <xtce-issues.html#undefined-25>`__ (related:
   what an error check covers).

   Issue: `undefined 164 <xtce-issues.html#undefined-164>`__.

3. .. _v1213-029:

   **1213-029** ``.../CRC/@width`` (in ``CRCType``); 1.2 line 3746, 1.3 line
   3940.

   The CRC's width is optional in 1.2 and required in 1.3.

   Open: 1.2 gives no width rule when it is absent; the truncated hex
   polynomial suggests 4 bits per hex digit, but that fails for widths that are
   not a multiple of 8 (hexBinary has whole bytes).

   - reject: refuse a 1.2 CRC that has no width (the default)

   - from-polynomial: the width is 8 times the number of bytes the polynomial's
     hex digits fill; this is wrong for any CRC whose width isn't a multiple of
     8, such as CRC-5 or CRC-15

   Decided: decision 4: an open point, reject by default, offering
   from-polynomial, documented as wrong for widths that aren't a multiple of 8.
   For a permanent upgrade, tcs-xtcee convert --answers may state the true
   width; that is the editor's, not a tcs-xtce reading. (the user, 2026-12-17)

   Related issue: `contradictory 59 <xtce-issues.html#contradictory-59>`__
   (related: polynomial form).

   Issue: `undefined 164 <xtce-issues.html#undefined-164>`__.

4. .. _v1213-047:

   **1213-047** ``.../DiscreteLookupList/@defaultValue`` (in
   ``DiscreteLookupListType``), and 1 other places; 1.3 line 4797.

   DiscreteLookupList gains a required defaultValue in 1.3; 1.2 has none and
   does not say what happens when no lookup matches.

   Open: The 1.2 result when no condition is true is undefined, and 1.3 cannot
   be read without a default.

   - reject: refuse a 1.2 DiscreteLookupList with no defaultValue (the default)

   - fail-on-no-match: read it, and fail the decode or encode where no lookup
     holds

   Decided: decision 5: an open point, reject by default, offering
   fail-on-no-match. Supplying a value is not a tcs-xtce reading, though
   tcs-xtcee convert --answers may give a real default for a permanent upgrade.
   (the user, 2026-12-17)

   Issue: `undefined 165 <xtce-issues.html#undefined-165>`__.

5. .. _v1213-049:

   **1213-049** ``.../DynamicValue/LinearAdjustment`` (in
   ``LinearAdjustmentType``); 1.2 line 5729, 1.3 line 6147.

   1.3 states LinearAdjustment's defaults as slope 1 and intercept 0; in 1.2
   intercept defaults to 0 but slope has no default and no documentation (1.1,
   which tcs-xtce doesn't read, defaulted it to 0).

   Open: What a 1.2 LinearAdjustment without slope means is unsaid.

   - reject: refuse a 1.2 LinearAdjustment with no slope (the default)

   - slope-1: read the slope as 1

   Decided: decision 6: an open point, reject by default, offering slope-1; no
   slope-0 reading for 1.2. (the user, 2026-12-17)

   Issue: `undefined 169 <xtce-issues.html#undefined-169>`__.

6. .. _v1213-050:

   **1213-050** ``.../LinearAdjustment/@slope`` (in ``LinearAdjustmentType``);
   1.2 line 5733, 1.3 line 6151.

   LinearAdjustment's slope gets a default of 1 in 1.3; in 1.2 it has none, so
   an absent slope has no stated meaning.

   Open: 1.2 does not say what a LinearAdjustment without slope does.

   - reject: refuse a 1.2 LinearAdjustment with no slope (the default)

   - slope-1: read the slope as 1

   Decided: decision 6: an open point, reject by default, offering slope-1; no
   slope-0 reading for 1.2. (the user, 2026-12-17)

7. .. _v1213-053:

   **1213-053** ``.../StringDataEncoding/Variable`` (in
   ``VariableStringType``), and 1 other places; 1.2 line 4103, 1.3 line 4372.

   A 1.2 Variable string must have a size source and may have LeadingSize
   and/or TerminationChar; 1.3 makes the size source optional and requires
   exactly one of LeadingSize or TerminationChar.

   Open: With neither LeadingSize nor TerminationChar, 1.2 does not say whether
   the string ends at a 00 terminator (the element's default, which XSD applies
   only to a present empty element) or fills the dynamic size; with both, 1.2
   says the terminator has no function.

   - reject: refuse a 1.2 Variable string with neither LeadingSize nor
     TerminationChar (the default)

   - terminator-00: the string ends at a 00 terminator

   - whole-allocation: the string fills its whole size, trailing zeros falling
     under string-fixed-padding

   Decided: decision 7: with both LeadingSize and TerminationChar, 1.2's own
   text says the terminator has no function, so that case is category ii: the
   size tag decides. With neither, an open point, reject by default, offering
   terminator-00 and whole-allocation. (the user, 2026-12-17)
   whole-allocation is offered as fills-size (the user, 2026-12-31), not
   built yet, as XTCE 1.3 can't say it.

   With one of them beside the size source, 1.3's schema says the tag or
   terminator ends the string within the allocation the size source gives;
   1.2's doesn't, and the Element Description calls more than one size an
   error, so such a 1.2 string is asked about as it is converted, under
   ``string-sizes`` (``reject`` by default, or ``tag-or-terminator``),
   whether its terminator is written or is the 00 that terminator-00
   supplies.

   Related issue: `contradictory 7 <xtce-issues.html#contradictory-7>`__ (both
   present); compare `contradictory 73 <xtce-issues.html#contradictory-73>`__.

   Issue: `undefined 166 <xtce-issues.html#undefined-166>`__.

8. .. _v1213-080:

   **1213-080** ``.../ArrayParameterRefEntry/RepeatEntry`` (in ``RepeatType``);
   1.2 line 5194, 1.3 line 5549.

   1.3 says a Count of 1 means no repetition and that Offset defaults to 0; 1.2
   said only that the structure repeats Count times.

   Open: Whether a 1.2 Count counts all appearances or the repeats after the
   first is unclear; the readings give different layouts for every count.

   - reject: refuse a 1.2 RepeatEntry

   - count-all: Count is the number of appearances, as 1.3 states

   - count-extra: Count is repeats after the first, as the Green Book says

   Decided: decision 56: older documents use the existing open point named
   under Related issue, with its readings. (the user, 2026-12-17) Since
   XTCE 1.3's text settles the point for 1.3 documents (the user,
   2026-12-31), the point is ``--resolve-open repeat-count-12``, for XTCE
   1.2 documents alone, with the same readings; ``count-extra`` adds one
   to the Count as the document is converted.

   Related issue: `contradictory 15 <xtce-issues.html#contradictory-15>`__.

9. .. _v1213-081:

   **1213-081** ``.../RepeatEntry/Count`` (in ``IntegerValueType``); 1.2 line
   5199, 1.3 line 5554.

   1.3 says Count is the number of appearances and must be positive, 1 being no
   repetition; 1.2 called it the count of repeated structures.

   Open: Same as for RepeatType: a 1.2 Count may count all appearances or only
   the extra ones, and whether 0 is allowed is unsaid.

   - reject: refuse a 1.2 RepeatEntry

   - count-all: Count is the number of appearances

   - count-extra: Count is repeats after the first

   Decided: decision 56: older documents use the existing open point named
   under Related issue, with its readings. (the user, 2026-12-17) Since
   XTCE 1.3's text settles the point for 1.3 documents (the user,
   2026-12-31), the point is ``--resolve-open repeat-count-12``, for XTCE
   1.2 documents alone, with the same readings; ``count-extra`` adds one
   to the Count as the document is converted.

   Related issue: `contradictory 15 <xtce-issues.html#contradictory-15>`__.

10. .. _v1213-082:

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

    Decided: decision 57: older documents use the existing open point named
    under Related issue, with its readings. (the user, 2026-12-17)

    Related issue: `contradictory 16 <xtce-issues.html#contradictory-16>`__.

11. .. _v1213-091:

    **1213-091** ``.../ArgumentAssignment/@argumentName`` (in
    ``ArgumentAssignmentType``); 1.2 line 1320, 1.3 line 1357.

    A block step's ArgumentAssignment argumentName may be a path in 1.2 but
    only a name with optional indices and members in 1.3.

    Open: 1.2 lets an argument reference be a slash path, but arguments are not
    SpaceSystem members, so it never says what a path to an argument names.

    Decided: decision 8: refused, with no other reading. (the user, 2026-12-17)

    Related issue: `undefined 60 <xtce-issues.html#undefined-60>`__ (related).

    Issue: `undefined 162 <xtce-issues.html#undefined-162>`__.

12. .. _v1213-093:

    **1213-093** ``.../Argument/@initialValue`` (in ``ArgumentType``), and 1
    other places; 1.2 line 1630, 1.3 line 1689.

    1.3 adds that array and aggregate argument initial values are written in
    JSON; 1.2 lists forms only for scalar types, though it has array and
    aggregate argument types.

    Open: How a 1.2 document writes an initialValue for an array or aggregate
    argument is undefined.

    - reject: refuse it (the default)

    - json: the same JSON form as 1.3's initial values

    Decided: decision 10: an open point, reject by default, offering json. (the
    user, 2026-12-17)

    Related issue: `undefined 53 <xtce-issues.html#undefined-53>`__.

13. .. _v1213-094:

    **1213-094** ``.../ArgumentRefEntry/@argumentRef`` (in
    ``ArgumentArgumentRefEntryType``), and 1 other places; 1.2 line 228, 1.3
    line 265.

    ArgumentRefEntry's argumentRef may be a path in 1.2 but only a name with
    optional indices and members in 1.3.

    Open: 1.2 lets an argument reference be a slash path, but arguments are not
    SpaceSystem members, so it never says what a path to an argument names.

    Decided: decision 8: refused, with no other reading. (the user, 2026-12-17)

    Issue: `undefined 162 <xtce-issues.html#undefined-162>`__.

14. .. _v1213-105:

    **1213-105** ``.../Derivation/ThisParameterOperand``; 1.2 line 2721, 1.3
    line 5290.

    In a ParameterToSet's Derivation, 1.2 called ThisParameterOperand the
    calibrator's value; 1.3 says it is the target parameter's calibrated value.

    Open: 'The calibrator's value' has no clear sense outside a calibrator, so
    a 1.2 ParameterToSet's operand may be the target's calibrated or raw value.

    - reject: refuse ThisParameterOperand in a 1.2 ParameterToSet Derivation

    - calibrated: the target parameter's engineering value, as 1.3 states

    - raw: the target's raw value, as tcs-xtce's --resolve-open reading
      calibrator-this:raw, since gone, read the calibrator case

    Decided: decision 44: older documents use the existing open point named
    under Related issue, with its readings. (the user, 2026-12-17) That
    point, calibrator-this, has had the calibrated reading above as well
    since 2026-12-28: a 1.2 ParameterToSet's operand is then kept, as 1.3
    reads it, while in a calibrator the reading is refused as a loop.
    (the user, 2026-12-28) Settled since: calibrated, with no option, and
    the --resolve-open point calibrator-this is gone. 1.2's own annotation says "If the raw value
    is needed, specify it explicitly using ParameterInstanceRefOperand"
    (1.2 schema, line 2723), so the raw reading contradicts it; the
    operand is kept, as 1.3 reads it. In a calibrator the point is read
    by calibrated-self. (the user, 2027-01-01, Q-dp-13) In a calibrator,
    --match-implementation calibrator-this:yamcs reads the operand as the
    raw value being calibrated, as Yamcs does; it has no effect on a
    ParameterToSet's Derivation. (the user, 2027-01-01, Q-dp-21)

    Related issue: `ambiguous 5 <xtce-issues.html#ambiguous-5>`__.

15. .. _v1213-141:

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

    - no-alarm: the context matched and raises no level, as a 1.3 context
      alarm with no alarm definition does

    - default-alarm: fall back to the default alarm

    Decided: a new open point, empty-context-alarm, with the three readings
    above, reject the default (the user, 2026-12-17); under no-alarm the
    context behaves as an empty 1.3 one does (the user, 2026-12-31,
    Q-eca-1). Settled since: no-alarm, with no option, as a matching
    context takes precedence over the default and enables its own alarm
    definition (XTCE 1.2 schema, lines 951 and 5783), and the first
    context whose match holds gives the level (contradictory 82): the
    level is normal, and nothing after it is consulted.

    Related issue: `contradictory 82 <xtce-issues.html#contradictory-82>`__.

16. .. _v1213-148:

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

    - no-alarm: the context matched and raises no level, as a 1.3 context
      alarm with no alarm definition does

    - default-alarm: fall back to the default alarm

    Decided: a new open point, empty-context-alarm, with the three readings
    above, reject the default (the user, 2026-12-17); under no-alarm the
    context behaves as an empty 1.3 one does (the user, 2026-12-31,
    Q-eca-1). Settled since: no-alarm, with no option, as a matching
    context takes precedence over the default and enables its own alarm
    definition (XTCE 1.2 schema, lines 951 and 5783), and the first
    context whose match holds gives the level (contradictory 82): the
    level is normal, and nothing after it is consulted.

    Related issue: `contradictory 82 <xtce-issues.html#contradictory-82>`__.

17. .. _v1213-157:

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

    - no-alarm: the context matched and raises no level, as a 1.3 context
      alarm with no alarm definition does

    - default-alarm: fall back to the default alarm

    Decided: a new open point, empty-context-alarm, with the three readings
    above, reject the default (the user, 2026-12-17); under no-alarm the
    context behaves as an empty 1.3 one does (the user, 2026-12-31,
    Q-eca-1). Settled since: no-alarm, with no option, as a matching
    context takes precedence over the default and enables its own alarm
    definition (XTCE 1.2 schema, lines 951 and 5783), and the first
    context whose match holds gives the level (contradictory 82): the
    level is normal, and nothing after it is consulted.

    Related issue: `contradictory 82 <xtce-issues.html#contradictory-82>`__.

18. .. _v1213-175:

    **1213-175** ``.../FixedFrameStream/ServiceRef`` (in ``ServiceRefType``);
    1.2 line 2844, 1.3 line 2987.

    1.2's ServiceRef holds a service name both as its text and in the required
    serviceRef attribute; 1.3 keeps only the attribute.

    Open: 1.2 does not say which reference wins when the text and the attribute
    name different services.

    - reject: refuse a 1.2 ServiceRef whose text names another service than its
      serviceRef attribute (the default); an empty or matching text is read

    - attribute-wins: read the serviceRef attribute and drop the text, with the
      note for descriptive items

    Decided: decision 9: an open point, reject by default, refusing only where
    the text and the attribute differ, and offering attribute-wins. (the user,
    2026-12-17)

    Correction: 1.2's schema doesn't allow an empty text (its pattern needs a
    name), so in a 1.2 document only a matching text is read under reject; an
    empty text is possible only in 1.1, which tcs-xtce doesn't read. The Green Book's
    example, a ServiceRef with no text, is invalid against the 1.2 schema.

    Issue: `undefined 167 <xtce-issues.html#undefined-167>`__.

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

   In 1.3: Write the decimal value. A 1.2 value compared with an integer or
   a float is read as --resolve-open integer-prefix-12 says, as 1.2's value is
   also an xs:integer, which has no prefix: refused by default, or written in
   base 10 under integer-prefix-12:prefixed. A prefixed value in a 1.3
   document is invalid.

   Related issue: `contradictory 46 <xtce-issues.html#contradictory-46>`__.

3. .. _v1213-055:

   **1213-055** ``.../Member/@initialValue`` (in ``MemberType``); 1.2 line
   3525, 1.3 line 3678.

   1.2 said integer member initial values may use 0b, 0o or 0x prefixes; 1.3
   says base 10 only (and extends the text to arguments), so a prefixed 1.2
   value meant its value in that base.

   In 1.3: Write the decimal value, as the conversion does.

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

   In 1.3: Write the decimal value, as the conversion does.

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
   ``TimeAlarmRangesType``), and 1 other place; 1.2 line 5869, 1.3 line
   6291.

   The timeUnits of a time type's ChangePerSecondAlarmRanges and
   StaticAlarmRanges, both of TimeAlarmRangesType, spell picoseconds with a
   capital S in 1.2; 1.3 renames it and adds units.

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

21. .. _v1213-024:

    **1213-024** ``.../CRC/@direction`` (in ``CRCType``); 1.3 line 3955.

    1.3 adds the CRC's direction attribute. tcs-xtce's crc-direction readings
    differ only where a document writes direction together with reflectData; a
    1.2 CRC can never have direction, so every reading computes it as 1.2
    meant.

    Decided: decision 3: no open point; the same meaning. (the user,
    2026-12-17)

    Related issue: `undefined 51 <xtce-issues.html#undefined-51>`__.

22. .. _v1213-025:

    **1213-025** ``.../CRC/@parameterRef`` (in ``CRCType``); 1.3 line 3970.

    1.3 adds an optional parameterRef naming the parameter holding the CRC; its
    absence means no link, as in 1.2.

23. .. _v1213-026:

    **1213-026** ``.../CRC/@reference`` (in ``CRCType``), and 2 other places;
    1.2 line 3750, 1.3 line 3965.

    1.3 adds that the checked bits may be counted from the start or end of the
    container; that only explains the existing reference attribute.

24. .. _v1213-027:

    **1213-027** ``.../CRC/@reflectData`` (in ``CRCType``); 1.2 line 3747, 1.3
    line 3945.

    1.3 describes reflectData as input endianness, where 1.2 only describes it
    (in CRCType's annotation) as reversing bit order; tcs-xtce reads 1.3 as bit
    reflection too, so an older document means the same under that reading.

    Related issue: `ambiguous 11 <xtce-issues.html#ambiguous-11>`__.

25. .. _v1213-028:

    **1213-028** ``.../CRC/@reflectRemainder`` (in ``CRCType``); 1.2 line 3748,
    1.3 line 3950.

    1.3 describes reflectRemainder as output endianness, where 1.2 only
    describes it as reversing the result's bit order; under tcs-xtce's reading
    of ambiguous 11 the meaning is unchanged.

    Related issue: `ambiguous 11 <xtce-issues.html#ambiguous-11>`__.

26. .. _v1213-030:

    **1213-030** ``.../CRC/@width`` (in ``CRCType``); 1.2 line 3746, 1.3 line
    3940.

    1.3 adds that a CRC's width is the shift-register size, not necessarily the
    parameter's size; that explains the existing attribute.

27. .. _v1213-031:

    **1213-031** ``.../CRC/FinalXOR``; 1.2 line 3744, 1.3 line 3934.

    1.3 adds a description of FinalXOR as a hexadecimal value applied to the
    final register; no change in meaning.

28. .. _v1213-032:

    **1213-032** ``.../CRC/InitRemainder``; 1.2 line 3743, 1.3 line 3929.

    1.3 adds a description of InitRemainder as the register's starting
    hexadecimal value; no change in meaning.

    Related issue: `ambiguous 21 <xtce-issues.html#ambiguous-21>`__.

29. .. _v1213-033:

    **1213-033** ``.../CRC/Polynomial``; 1.2 line 3742, 1.3 line 3924.

    1.3 adds that Polynomial is in hexadecimal form as described for CRCType;
    no change in meaning for an older document.

    Related issue: `contradictory 59 <xtce-issues.html#contradictory-59>`__.

30. .. _v1213-034:

    **1213-034** ``.../ErrorDetectCorrect/Checksum`` (in ``ChecksumType``); 1.2
    line 4546, 1.3 line 4825.

    1.3 rewords the Checksum description to mention hash functions and
    container coverage; no change in meaning.

31. .. _v1213-036:

    **1213-036** ``.../Checksum/@hashSizeInBits`` (in ``ChecksumType``); 1.2
    line 2418, 1.3 line 2536.

    1.3 adds that the hash's internal size may exceed the stored value's size;
    that explains the existing hashSizeInBits.

32. .. _v1213-037:

    **1213-037** ``.../Checksum/@name`` (in ``ChecksumType``); 1.2 line 2391,
    1.3 line 2509.

    Wording fix to the description of the checksum name list.

33. .. _v1213-038:

    **1213-038** ``.../Checksum/@name=custom`` (in ``ChecksumType``); 1.2 line
    2391, 1.3 line 2509.

    1.3 adds that a custom checksum is documented in InputAlgorithm; no change
    in meaning.

34. .. _v1213-039:

    **1213-039** ``.../Checksum/@parameterRef`` (in ``ChecksumType``); 1.3 line
    2541.

    1.3 adds an optional parameterRef to Checksum; its absence means no link,
    as in 1.2.

35. .. _v1213-040:

    **1213-040** ``.../Checksum/InputAlgorithm`` (in ``InputAlgorithmType``);
    1.2 line 2383, 1.3 line 2493.

    1.3 adds that InputAlgorithm is for an algorithm not otherwise enumerated;
    no change in meaning.

36. .. _v1213-041:

    **1213-041** ``.../ErrorDetectCorrect/Parity`` (in ``ParityType``); 1.2
    line 4548, 1.3 line 4840.

    1.2 said parity bit positions count from zero; 1.3 drops that and treats
    bitsFromReference as an offset with 0 meaning no skip, which is the same
    counting.

    Related issue: `contradictory 14 <xtce-issues.html#contradictory-14>`__.

37. .. _v1213-043:

    **1213-043** ``.../Parity/@bitsFromReference`` (in ``ParityType``); 1.2
    line 3966, 1.3 line 4206.

    Parity's bitsFromReference goes from required to optional; every 1.2
    document already gives it.

38. .. _v1213-044:

    **1213-044** ``.../Parity/@parameterRef`` (in ``ParityType``); 1.3 line
    4216.

    1.3 adds an optional parameterRef to Parity; its absence means no link, as
    in 1.2.

39. .. _v1213-045:

    **1213-045** ``.../Parity/@type`` (in ``ParityType``); 1.2 line 3965, 1.3
    line 4201.

    1.3 adds a short description of the parity type; no change in meaning.

40. .. _v1213-046:

    **1213-046** ``.../ErrorDetectCorrect/XOR`` (in
    ``ErrorDetectCorrectType``); 1.3 line 4835.

    1.3 adds an XOR check, which a 1.2 document cannot contain.

41. .. _v1213-051:

    **1213-051** ``.../FloatDataEncoding/ContextCalibratorList`` (in
    ``ContextCalibratorListType``), and 1 other places; 1.2 line 3822, 1.3 line
    4058.

    1.3 adds that the first matching context calibrator takes precedence; 1.2's
    list type already said the first match decides.

42. .. _v1213-052:

    **1213-052** ``.../ContextCalibrator/ContextMatch`` (in
    ``ContextMatchType``); 1.2 line 4438, 1.3 line 4712.

    1.3 adds that with no match the default is used and that an empty context
    change removes the default; 1.2's schema, like 1.3's, requires a Calibrator
    in each context, so an older document cannot hold the empty case.

    Related issue: `contradictory 13 <xtce-issues.html#contradictory-13>`__.

43. .. _v1213-054:

    **1213-054** ``.../AggregateArgumentType/@initialValue`` (in
    ``AggregateArgumentType``), and 1 other places; 1.3 line 3176.

    1.3 adds an optional JSON initialValue to AggregateArgumentType; an older
    type without one means the same.

44. .. _v1213-056:

    **1213-056** ``.../Member/@typeRef`` (in ``MemberType``); 1.2 line 3524,
    1.3 line 3677.

    The reference pattern changes form and shuts out spaces and tabs (which no
    1.2 name could hold); every reference that could resolve in 1.2 is still
    accepted and means the same.

45. .. _v1213-057:

    **1213-057** ``.../ArrayArgumentType/@arrayTypeRef`` (in
    ``ArrayArgumentType``), and 1 other places; 1.2 line 3042, 1.3 line 3190.

    The reference pattern changes form and shuts out spaces and tabs (which no
    1.2 name could hold); every reference that could resolve in 1.2 is still
    accepted and means the same.

46. .. _v1213-058:

    **1213-058** ``.../ArrayArgumentType/@initialValue`` (in
    ``ArrayArgumentType``), and 1 other places; 1.3 line 3195.

    1.3 adds an optional JSON initialValue to ArrayArgumentType; an older type
    without one means the same.

47. .. _v1213-059:

    **1213-059** ``.../ArgumentInstanceRef/@argumentRef`` (in
    ``ArgumentInstanceRefType``); 1.2 line 1504, 1.3 line 1551.

    The argumentRef pattern widens from a plain name to also allow array
    indices and member paths; every 1.2 value still means the same argument.

48. .. _v1213-060:

    **1213-060** ``.../CustomAlgorithm/InputSet`` (in
    ``ArgumentInputSetType``); 1.2 line 1474, 1.3 line 1516.

    1.3 lets an argument algorithm's InputSet hold a Constant; older documents
    cannot, and mean the same.

49. .. _v1213-061:

    **1213-061** ``.../InputSet/Constant`` (in ``ArgumentInputSetType``); 1.3
    line 1540.

    Constant added to ArgumentInputSet in 1.3; nothing in an older document
    changes.

50. .. _v1213-062:

    **1213-062** ``.../Unit/@form=calibrated`` (in ``UnitType``); 1.2 line
    5302, 1.3 line 5662.

    1.3 adds a description of unit form calibrated; no change in meaning.

51. .. _v1213-063:

    **1213-063** ``.../Unit/@form=raw`` (in ``UnitType``); 1.2 line 5302, 1.3
    line 5662.

    1.3 adds a description of unit form raw; no change in meaning.

52. .. _v1213-064:

    **1213-064** ``.../Unit/@form=uncalibrated`` (in ``UnitType``); 1.2 line
    5302, 1.3 line 5662.

    1.3 adds a description of unit form uncalibrated; no change in meaning.

53. .. _v1213-068:

    **1213-068** ``.../ArgumentTypeSet/RelativeTimeAgumentType`` (in
    ``ArgumentTypeSetType``); 1.2 line 160, 1.3 line 197.

    The misspelled RelativeTimeAgumentType element is renamed
    RelativeTimeArgumentType; same content and meaning.

54. .. _v1213-069:

    **1213-069** ``.../StringArgumentType/@characterWidth`` (in
    ``StringArgumentType``), and 1 other places; 1.2 line 3581, 1.3 line 3734.

    1.3 adds a 32-bit characterWidth; older values 8 and 16 mean the same.

55. .. _v1213-070:

    **1213-070** ``.../StringArgumentType/@characterWidth`` (in
    ``StringArgumentType``), and 1 other places; 1.2 line 3581, 1.3 line 3734.

    1.3 adds that characterWidth is an optional sizing hint; no change in
    decoded meaning.

56. .. _v1213-071:

    **1213-071** ``.../CommandContainer/@idlePattern`` (in
    ``SequenceContainerType``); 1.2 line 627, 1.3 line 664.

    idlePattern's default is written 0x0 in 1.2 and 0 in 1.3, the same value.

    Related issue: `contradictory 21 <xtce-issues.html#contradictory-21>`__
    (related, not version-specific).

57. .. _v1213-072:

    **1213-072** ``.../CommandContainer/BinaryEncoding`` (in
    ``ContainerBinaryDataEncodingType``); 1.2 line 3695, 1.3 line 3892.

    1.3 rewords the command container's BinaryEncoding description to name the
    container; no change in meaning.

58. .. _v1213-075:

    **1213-075** ``.../CommandContainer/BinaryEncoding`` (in
    ``ContainerBinaryDataEncodingType``); 1.2 line 435, 1.3 line 472.

    A container's BinaryEncoding needs SizeInBits in 1.2 but not in 1.3; every
    1.2 form remains valid with the same meaning.

59. .. _v1213-076:

    **1213-076** ``.../BinaryEncoding/ErrorDetectCorrect`` (in
    ``ErrorDetectCorrectType``); 1.2 line 3757, 1.3 line 3897.

    1.3 adds a description of ErrorDetectCorrect in a container's binary
    encoding; no change in meaning.

60. .. _v1213-078:

    **1213-078** ``.../BinaryEncoding/SizeInBits`` (in ``IntegerValueType``);
    1.2 line 3702, 1.3 line 3902.

    1.3 rewords the container's SizeInBits to say it forces a fixed container
    length; that explains what it already did.

61. .. _v1213-083:

    **1213-083** ``.../TimeAssociation/@unit`` (in ``TimeAssociationType``);
    1.2 line 1252, 1.3 line 1289.

    TimeAssociation unit's default is si\_second in 1.2 and seconds in 1.3, the
    same unit.

62. .. _v1213-085:

    **1213-085** ``.../TimeAssociation/@unit`` (in ``TimeAssociationType``);
    1.2 line 1252, 1.3 line 1289.

    The documented default unit of a time association's offset is respelt from
    si\_second to seconds, the same unit (the enumeration's respelling is a
    separate item).

63. .. _v1213-086:

    **1213-086** ``.../StreamSegmentEntry/@streamRef`` (in
    ``StreamSegmentEntryType``), and 3 other places; 1.2 line 723, 1.3 line
    760.

    The reference pattern changes form and shuts out spaces and tabs (which no
    1.2 name could hold); every reference that could resolve in 1.2 is still
    accepted and means the same.

64. .. _v1213-087:

    **1213-087** ``.../MetaCommandStep/@metaCommandRef`` (in
    ``MetaCommandStepType``), and 1 other places; 1.2 line 1971, 1.3 line 2035.

    The reference pattern changes form and shuts out spaces and tabs (which no
    1.2 name could hold); every reference that could resolve in 1.2 is still
    accepted and means the same.

65. .. _v1213-088:

    **1213-088** ``.../MetaCommandStepList/MetaCommandStep`` (in
    ``MetaCommandStepType``); 1.2 line 1957, 1.3 line 2021.

    MetaCommandStep's child list names ArgumentAssigmentList in 1.2 and
    ArgumentAssignmentList in 1.3; a spelling fix (see 1213-089).

66. .. _v1213-089:

    **1213-089** ``.../MetaCommandStep/ArgumentAssigmentList`` (in
    ``MetaCommandStepType``); 1.2 line 1957, 1.3 line 2021.

    The misspelled ArgumentAssigmentList is renamed ArgumentAssignmentList;
    same content and meaning.

    Related issue: `contradictory 24 <xtce-issues.html#contradictory-24>`__
    (related, not version-specific).

67. .. _v1213-092:

    **1213-092** ``.../Argument/@argumentTypeRef`` (in ``ArgumentType``); 1.2
    line 1625, 1.3 line 1684.

    The reference pattern changes form and shuts out spaces and tabs (which no
    1.2 name could hold); every reference that could resolve in 1.2 is still
    accepted and means the same.

68. .. _v1213-095:

    **1213-095** ``.../ContextSignificanceList/ContextSignificance`` (in
    ``ContextSignificanceType``); 1.2 line 2133, 1.3 line 2197.

    1.3 rewords ContextSignificance to say the first matching context overrides
    the default; 1.2's list type already said so.

69. .. _v1213-096:

    **1213-096** ``.../Significance/@spaceSystemAtRisk`` (in
    ``SignificanceType``); 1.2 line 2056, 1.3 line 2120.

    The reference pattern changes form and shuts out spaces and tabs (which no
    1.2 name could hold); every reference that could resolve in 1.2 is still
    accepted and means the same.

70. .. _v1213-097:

    **1213-097** ``.../Interlock/@scopeToSpaceSystem`` (in ``InterlockType``);
    1.2 line 2168, 1.3 line 2232.

    The reference pattern changes form and shuts out spaces and tabs (which no
    1.2 name could hold); every reference that could resolve in 1.2 is still
    accepted and means the same.

71. .. _v1213-098:

    **1213-098** ``.../ParameterToSet/Derivation`` (in
    ``ArgumentMathOperationType``); 1.2 line 2197, 1.3 line 2261.

    The Derivation's description follows its type change from MathOperationType
    to ArgumentMathOperationType and drops the postfix tutorial; the
    documentation change itself alters no meaning (the type change is its own
    item).

72. .. _v1213-100:

    **1213-100** ``.../Derivation/@name`` (in ``ArgumentMathOperationType``);
    1.2 line 2659.

    *Descriptive.* ParameterToSet's Derivation loses its optional name in 1.3,
    as it is no longer a calibrator type.

73. .. _v1213-101:

    **1213-101** ``.../Derivation/@shortDescription`` (in
    ``ArgumentMathOperationType``); 1.2 line 2664.

    *Descriptive.* ParameterToSet's Derivation loses its optional
    shortDescription in 1.3.

74. .. _v1213-102:

    **1213-102** ``.../ParameterToSet/Derivation`` (in
    ``ArgumentMathOperationType``); 1.2 line 2197, 1.3 line 2261.

    *Descriptive.* Derivation drops AncillaryDataSet and gains
    ArgumentInstanceRefOperand in 1.3; the operand list of an older document
    means the same.

75. .. _v1213-103:

    **1213-103** ``.../Derivation/AncillaryDataSet`` (in
    ``ArgumentMathOperationType``); 1.2 line 2653.

    *Descriptive.* Derivation's AncillaryDataSet is gone in 1.3.

76. .. _v1213-104:

    **1213-104** ``.../Derivation/ArgumentInstanceRefOperand`` (in
    ``ArgumentMathOperationType``); 1.3 line 5305.

    1.3 adds ArgumentInstanceRefOperand to Derivation; an older document cannot
    use it.

77. .. _v1213-106:

    **1213-106** ``.../TransmissionConstraintList/TransmissionConstraint`` (in
    ``TransmissionConstraintType``); 1.2 line 2323, 1.3 line 2397.

    1.3 adds a description of TransmissionConstraint; no change in meaning.

78. .. _v1213-107:

    **1213-107** ``.../TransmissionConstraintList/TransmissionConstraint`` (in
    ``TransmissionConstraintType``); 1.2 line 2323, 1.3 line 2397.

    TransmissionConstraint gains an optional ArgumentRestrictionList in 1.3;
    without one the constraint applies whatever the arguments, as in 1.2.

79. .. _v1213-108:

    **1213-108** ``.../TransmissionConstraint/ArgumentRestrictionList`` (in
    ``TransmissionConstraintType``); 1.3 line 2372.

    ArgumentRestrictionList added to TransmissionConstraint; its absence means
    no restriction.

80. .. _v1213-109:

    **1213-109** ``.../MetaCommand/VerifierSet`` (in ``VerifierSetType``); 1.2
    line 2342, 1.3 line 2420.

    Spelling fix in the verifier set description.

81. .. _v1213-110:

    **1213-110** ``.../VerifierSet/AcceptedVerifier`` (in
    ``AcceptedVerifierType``); 1.2 line 2350, 1.3 line 2440.

    The accepting party is now called the destination rather than the
    SpaceSystem; same meaning.

82. .. _v1213-112:

    **1213-112** ``.../VerifierSet/AcceptedVerifier`` (in
    ``AcceptedVerifierType``), and 4 other places; 1.2 line 2350, 1.3 line
    2440.

    AcceptedVerifier's content gains an optional ArgumentRestrictionList in
    1.3; without it the verifier applies for all argument values, as in 1.2.

83. .. _v1213-113:

    **1213-113** ``.../AcceptedVerifier/ArgumentRestrictionList`` (in
    ``AcceptedVerifierType``); 1.3 line 1941.

    ArgumentRestrictionList added to AcceptedVerifier; its absence means the
    verifier is not restricted, as in 1.2.

84. .. _v1213-115:

    **1213-115** ``.../VerifierSet/CompleteVerifier`` (in
    ``CompleteVerifierType``); 1.2 line 2353, 1.3 line 2455.

    1.3 adds a note that some verifiers may not take part because of an
    argument restriction; no change in meaning.

85. .. _v1213-117:

    **1213-117** ``.../VerifierSet/CompleteVerifier`` (in
    ``CompleteVerifierType``), and 1 other places; 1.2 line 2353, 1.3 line
    2455.

    CompleteVerifier's content gains an optional ArgumentRestrictionList in
    1.3; without it the verifier applies for all argument values, as in 1.2.

86. .. _v1213-118:

    **1213-118** ``.../CompleteVerifier/ArgumentRestrictionList`` (in
    ``CompleteVerifierType``); 1.3 line 1941.

    ArgumentRestrictionList added to CompleteVerifier; its absence means the
    verifier is not restricted, as in 1.2.

87. .. _v1213-119:

    **1213-119** ``.../VerifierSet/ExecutionVerifier`` (in
    ``ExecutionVerifierType``); 1.2 line 2352, 1.3 line 2450.

    1.3 adds a description of the execution verifier and its progress element;
    no change in meaning.

88. .. _v1213-120:

    **1213-120** ``.../VerifierSet/ExecutionVerifier`` (in
    ``ExecutionVerifierType``); 1.2 line 2352, 1.3 line 2450.

    ExecutionVerifier's content gains an optional ArgumentRestrictionList in
    1.3; without it the verifier applies for all argument values, as in 1.2.

89. .. _v1213-121:

    **1213-121** ``.../ExecutionVerifier/ArgumentRestrictionList`` (in
    ``ExecutionVerifierType``); 1.3 line 1941.

    ArgumentRestrictionList added to ExecutionVerifier; its absence means the
    verifier is not restricted, as in 1.2.

90. .. _v1213-122:

    **1213-122** ``.../VerifierSet/FailedVerifier`` (in
    ``FailedVerifierType``); 1.2 line 2354, 1.3 line 2460.

    1.3 adds a description of FailedVerifier and timeToWait; no change in
    meaning.

91. .. _v1213-123:

    **1213-123** ``.../FailedVerifier/ArgumentRestrictionList`` (in
    ``FailedVerifierType``); 1.3 line 1941.

    ArgumentRestrictionList added to FailedVerifier; its absence means the
    verifier is not restricted, as in 1.2.

92. .. _v1213-124:

    **1213-124** ``.../VerifierSet/QueuedVerifier`` (in
    ``QueuedVerifierType``); 1.2 line 2351, 1.3 line 2445.

    The scheduling party is now called the destination rather than the
    SpaceSystem; same meaning.

93. .. _v1213-126:

    **1213-126** ``.../QueuedVerifier/ArgumentRestrictionList`` (in
    ``QueuedVerifierType``); 1.3 line 1941.

    ArgumentRestrictionList added to QueuedVerifier; its absence means the
    verifier is not restricted, as in 1.2.

94. .. _v1213-127:

    **1213-127** ``.../VerifierSet/ReceivedVerifier`` (in
    ``ReceivedVerifierType``); 1.2 line 2349, 1.3 line 2435.

    The receiving party is now called the destination rather than the
    SpaceSystem; same meaning.

95. .. _v1213-129:

    **1213-129** ``.../ReceivedVerifier/ArgumentRestrictionList`` (in
    ``ReceivedVerifierType``); 1.3 line 1941.

    ArgumentRestrictionList added to ReceivedVerifier; its absence means the
    verifier is not restricted, as in 1.2.

96. .. _v1213-130:

    **1213-130** ``.../VerifierSet/SentFromRangeVerifier`` (in
    ``SentFromRangeVerifierType``); 1.2 line 2348, 1.3 line 2430.

    The note that this verifier comes from outside the spacecraft is softened
    from 'obviously' to 'typically'; no change in decoding or verification.

97. .. _v1213-132:

    **1213-132** ``.../SentFromRangeVerifier/ArgumentRestrictionList`` (in
    ``SentFromRangeVerifierType``); 1.3 line 1941.

    ArgumentRestrictionList added to SentFromRangeVerifier; its absence means
    the verifier is not restricted, as in 1.2.

98. .. _v1213-133:

    **1213-133** ``.../VerifierSet/TransferredToRangeVerifier`` (in
    ``TransferredToRangeVerifierType``); 1.2 line 2347, 1.3 line 2425.

    The note that this verifier comes from outside the spacecraft is softened
    from 'obviously' to 'typically'; no change in decoding or verification.

99. .. _v1213-135:

    **1213-135** ``.../TransferredToRangeVerifier/ArgumentRestrictionList`` (in
    ``TransferredToRangeVerifierType``); 1.3 line 1941.

    ArgumentRestrictionList added to TransferredToRangeVerifier; its absence
    means the verifier is not restricted, as in 1.2.

100. .. _v1213-136:

     **1213-136** ``.../MetaCommandSet/MetaCommandRef``; 1.2 line 1940, 1.3
     line 2004.

     The reference pattern changes form and shuts out spaces and tabs (which no
     1.2 name could hold); every reference that could resolve in 1.2 is still
     accepted and means the same.

101. .. _v1213-138:

     **1213-138** ``.../Parameter/@parameterTypeRef`` (in ``ParameterType``);
     1.2 line 1062, 1.3 line 1099.

     The reference pattern changes form and shuts out spaces and tabs (which no
     1.2 name could hold); every reference that could resolve in 1.2 is still
     accepted and means the same.

102. .. _v1213-139:

     **1213-139** ``.../ParameterTypeSet/BinaryParameterType`` (in
     ``BinaryParameterType``); 1.2 line 1096, 1.3 line 1133.

     BinaryParameterType's BinaryContextAlarmList child is called
     ContextAlarmList in 1.3 (see 1213-140).

103. .. _v1213-140:

     **1213-140** ``.../BinaryParameterType/BinaryContextAlarmList`` (in
     ``BinaryParameterType``); 1.2 line 1096, 1.3 line 1133.

     BinaryContextAlarmList is renamed ContextAlarmList for binary parameter
     types; same content.

104. .. _v1213-142:

     **1213-142** ``.../ContextAlarm/@disabled`` (in
     ``BinaryContextAlarmType``), and 11 other places; 1.3 line 5827.

     1.3 adds disabled to alarms with default false, which leaves an older
     alarm enabled as it was.

     Related issue: `ambiguous 14 <xtce-issues.html#ambiguous-14>`__ (related,
     1.3 only).

105. .. _v1213-144:

     **1213-144** ``.../ContextAlarmList/ContextAlarm`` (in
     ``BinaryContextAlarmType``), and 1 other places; 1.2 line 5498, 1.3 line
     5881.

     A one-time sequence around the optional AlarmConditions/CustomAlarm choice
     is removed; the content accepted and its meaning are the same.

106. .. _v1213-145:

     **1213-145** ``.../BinaryParameterType/DefaultAlarm`` (in
     ``BinaryAlarmType``), and 1 other places; 1.2 line 869, 1.3 line 906.

     A one-time sequence around the optional AlarmConditions/CustomAlarm choice
     is removed; the content accepted and its meaning are the same.

107. .. _v1213-147:

     **1213-147** ``.../BooleanParameterType/ContextAlarmList`` (in
     ``BooleanContextAlarmListType``); 1.2 line 5519, 1.3 line 5906.

     1.3 adds a description of the boolean context alarm list; no change in
     meaning.

108. .. _v1213-149:

     **1213-149** ``.../ContextAlarm/@defaultAlarmLevel=critical`` (in
     ``EnumerationContextAlarmType``), and 6 other places; 1.2 line 5673, 1.3
     line 6091.

     1.3 adds a description of the critical alarm level; no change in meaning.

     Related issue: `contradictory 63 <xtce-issues.html#contradictory-63>`__.

109. .. _v1213-150:

     **1213-150** ``.../ContextAlarm/@defaultAlarmLevel=distress`` (in
     ``EnumerationContextAlarmType``), and 6 other places; 1.2 line 5673, 1.3
     line 6091.

     1.3 adds a description of the distress alarm level; no change in meaning.

     Related issue: `contradictory 63 <xtce-issues.html#contradictory-63>`__.

110. .. _v1213-151:

     **1213-151** ``.../ContextAlarm/@defaultAlarmLevel=normal`` (in
     ``EnumerationContextAlarmType``), and 6 other places; 1.2 line 5673, 1.3
     line 6091.

     1.3 adds a description of the normal alarm level; no change in meaning.

111. .. _v1213-152:

     **1213-152** ``.../ContextAlarm/@defaultAlarmLevel=severe`` (in
     ``EnumerationContextAlarmType``), and 6 other places; 1.2 line 5673, 1.3
     line 6091.

     1.3 marks the severe alarm level deprecated but keeps it; an older
     document means the same.

112. .. _v1213-153:

     **1213-153** ``.../ContextAlarm/@defaultAlarmLevel=warning`` (in
     ``EnumerationContextAlarmType``), and 6 other places; 1.2 line 5673, 1.3
     line 6091.

     1.3 adds a description of the warning alarm level; no change in meaning.

113. .. _v1213-154:

     **1213-154** ``.../ContextAlarm/@defaultAlarmLevel=watch`` (in
     ``EnumerationContextAlarmType``), and 6 other places; 1.2 line 5673, 1.3
     line 6091.

     1.3 marks the watch alarm level deprecated but keeps it; an older document
     means the same.

114. .. _v1213-155:

     **1213-155** ``.../ContextAlarmList/ContextAlarm`` (in
     ``EnumerationContextAlarmType``); 1.2 line 930, 1.3 line 967.

     A one-time sequence around the optional AlarmConditions/CustomAlarm choice
     is removed; the content accepted and its meaning are the same.

115. .. _v1213-156:

     **1213-156** ``.../EnumeratedParameterType/DefaultAlarm`` (in
     ``EnumerationAlarmType``); 1.2 line 911, 1.3 line 948.

     A one-time sequence around the optional AlarmConditions/CustomAlarm choice
     is removed; the content accepted and its meaning are the same.

116. .. _v1213-158:

     **1213-158** ``.../ContextAlarmList/ContextAlarm`` (in
     ``NumericContextAlarmType``); 1.2 line 989, 1.3 line 1026.

     A one-time sequence around the optional AlarmConditions/CustomAlarm choice
     is removed; the content accepted and its meaning are the same.

117. .. _v1213-159:

     **1213-159** ``.../ContextAlarm/AlarmMultiRanges`` (in
     ``AlarmMultiRangesType``); 1.2 line 5452, 1.3 line 5835.

     1.3 spells out the inside and outside forms in interval notation and fixes
     a spelling; the inclusive-bound question it raises is the same open point
     in both versions.

     Related issue: `ambiguous 13 <xtce-issues.html#ambiguous-13>`__.

118. .. _v1213-160:

     **1213-160** ``.../AlarmMultiRanges/Range`` (in ``MultiRangeType``); 1.2
     line 5459, 1.3 line 5842.

     Same rewording as for AlarmMultiRanges, on its Range; no change in
     meaning.

     Related issue: `ambiguous 13 <xtce-issues.html#ambiguous-13>`__.

119. .. _v1213-161:

     **1213-161** ``.../Range/@rangeForm`` (in ``MultiRangeType``), and 3 other
     places; 1.2 line 5742, 1.3 line 6160.

     1.3 explains rangeForm with interval notation and renames green to normal
     in the inverted band list; outside stays the default, so the meaning is
     unchanged.

     Related issue: `ambiguous 13 <xtce-issues.html#ambiguous-13>`__.

120. .. _v1213-162:

     **1213-162** ``.../FloatParameterType/DefaultAlarm`` (in
     ``NumericAlarmType``); 1.2 line 944, 1.3 line 981.

     A one-time sequence around the optional AlarmConditions/CustomAlarm choice
     is removed; the content accepted and its meaning are the same.

121. .. _v1213-163:

     **1213-163** ``.../FloatParameterType/ValidRange``; 1.2 line 3409, 1.3
     line 3562.

     1.3 expands the float ValidRange description with an example and says the
     effect of an unreasonable value is implementation dependent; 1.2 already
     called such values unreasonable and not alarms.

     Related issue: `contradictory 34 <xtce-issues.html#contradictory-34>`__.

122. .. _v1213-164:

     **1213-164** ``.../IntegerParameterType/ValidRange``; 1.2 line 3482, 1.3
     line 3635.

     1.3 expands the integer ValidRange description in the same way; same
     meaning.

     Related issue: `contradictory 34 <xtce-issues.html#contradictory-34>`__.

123. .. _v1213-165:

     **1213-165** ``.../RelativeTimeParameterType/ContextAlarmList`` (in
     ``TimeContextAlarmListType``); 1.2 line 5873, 1.3 line 6299.

     1.3 adds a description of the relative time context alarm list; no change
     in meaning.

124. .. _v1213-166:

     **1213-166** ``.../ContextAlarmList/ContextAlarm`` (in
     ``TimeContextAlarmType``); 1.2 line 5875, 1.3 line 6304.

     A one-time sequence around the optional AlarmConditions/CustomAlarm choice
     is removed; the content accepted and its meaning are the same.

125. .. _v1213-168:

     **1213-168** ``.../ChangePerSecondAlarmRanges/@timeUnits`` (in
     ``TimeAlarmRangesType``); 1.2 line 5869, 1.3 line 6291.

     1.3 documents timeUnits' default of seconds, which 1.2's schema already
     had.

126. .. _v1213-169:

     **1213-169** ``.../RelativeTimeParameterType/DefaultAlarm`` (in
     ``TimeAlarmType``); 1.2 line 1210, 1.3 line 1247.

     A one-time sequence around the optional AlarmConditions/CustomAlarm choice
     is removed; the content accepted and its meaning are the same.

127. .. _v1213-170:

     **1213-170** ``.../StringParameterType/ContextAlarmList`` (in
     ``StringContextAlarmListType``); 1.2 line 5837, 1.3 line 6255.

     1.3 corrects the string context alarm list's description, which 1.2 copied
     from the numeric one; no change in meaning.

128. .. _v1213-171:

     **1213-171** ``.../ContextAlarmList/ContextAlarm`` (in
     ``StringContextAlarmType``); 1.2 line 5842, 1.3 line 6260.

     A one-time sequence around the optional AlarmConditions/CustomAlarm choice
     is removed; the content accepted and its meaning are the same.

129. .. _v1213-172:

     **1213-172** ``.../StringParameterType/DefaultAlarm`` (in
     ``StringAlarmType``); 1.2 line 1189, 1.3 line 1226.

     A one-time sequence around the optional AlarmConditions/CustomAlarm choice
     is removed; the content accepted and its meaning are the same.

130. .. _v1213-173:

     **1213-173** ``.../CustomStream/@decodedStreamRef`` (in
     ``CustomStreamType``); 1.2 line 2814, 1.3 line 2957.

     The reference pattern changes form and shuts out spaces and tabs (which no
     1.2 name could hold); every reference that could resolve in 1.2 is still
     accepted and means the same.

131. .. _v1213-174:

     **1213-174** ``.../CustomStream/@encodedStreamRef`` (in
     ``CustomStreamType``); 1.2 line 2813, 1.3 line 2956.

     The reference pattern changes form and shuts out spaces and tabs (which no
     1.2 name could hold); every reference that could resolve in 1.2 is still
     accepted and means the same.

132. .. _v1213-176:

     **1213-176** ``.../ServiceRef/@serviceRef`` (in ``ServiceRefType``); 1.2
     line 5226, 1.3 line 5583.

     The reference pattern changes form and shuts out spaces and tabs (which no
     1.2 name could hold); every reference that could resolve in 1.2 is still
     accepted and means the same.

133. .. _v1213-177:

     **1213-177** ``.../MessageRef/@messageRef`` (in ``MessageRefType``); 1.2
     line 576, 1.3 line 613.

     The reference pattern changes form and shuts out spaces and tabs (which no
     1.2 name could hold); every reference that could resolve in 1.2 is still
     accepted and means the same.


.. _undefined 97:

Undefined 97: A value given for an entry left out
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

When a packet or command is encoded, the program may give a value for an
entry whose ``IncludeCondition`` doesn't hold. The entry is then left out
of the packet, "as if the entry does not exist", and so the value given
for it is not written anywhere. Nothing says whether an encoder refuses
such a value or drops it without a word. Only a value a program gives
relies on the point, never the document.

Two other constructs leave out a value given in the same way. An
``IndirectParameterRefEntry`` holds the one parameter its selecting value
names, and a value given for another parameter it could hold is not
written. A ``ContainerRefEntry`` to an abstract container holds the
containers derived from it whose restriction criteria hold (see
`contradictory 22`_), and a value given for an entry of one that isn't
chosen is not written. Neither says what becomes of such a value.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``SequenceEntryType``'s ``IncludeCondition`` (line 687),
  its annotation (line 689): "When the include condition evaluates to
  false, it is as if the entry does not exist"; the same for commands
  (lines 724 and 726). Nothing on a value given for such an entry.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``IncludeCondition`` (lines 650 and 652, 687
  and 689).
* XTCE 1.1 specification: not addressed; Annex A.2, "Schema Text", p. 27,
  says only that a parameter not included is treated as if it were not
  in the sequence.
* XTCE 1.1 schema: ``IncludeCondition`` (lines 390 and 392).
* 660.1-G-2: not addressed; 4.3.4.8.10.4, "IncludeCondition Element",
  p. 4-149, and 5.3.4, "IncludeCondition", p. 5-8, say only that the entry
  is included when the condition holds; 4.3.4.8.8, on the
  ``IndirectParameterRefEntry``, and 5.5, p. 5-15, on including an
  abstract container, say only what is included.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 97 in the manual
<tcs-xtce.html#reading-undefined-97>`__.

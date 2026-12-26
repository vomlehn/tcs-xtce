.. _contradictory 45:

Contradictory 45: "Otherwise it is always included"
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

XTCE 1.2 and 1.3 say an entry "will only be included in the sequence when
this condition is true, otherwise it is always included". Read as
written, the second clause undoes the first: an entry whose condition is
false is included anyway, which the same annotation's next sentence
contradicts ("When the include condition evaluates to false, it is as if
the entry does not exist"). XTCE 1.1's annotation has, in the place of
that clause, "If no IncludeCondition is given, then it is will be
included", which is presumably what "otherwise" was meant to say. The
Element Description has only the first reading: the entry is included
when its condition holds.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``SequenceEntryType``'s ``IncludeCondition`` (line
  687), its annotation (line 689): "This entry will only be included in
  the sequence when this condition is true, otherwise it is always
  included.  When the include condition evaluates to false, it is as if
  the entry does not exist"; the same annotation on
  ``ArgumentSequenceEntryType``'s ``IncludeCondition`` (lines 724 and
  726).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotation, ``SequenceEntryType``'s
  ``IncludeCondition`` (lines 650 and 652) and
  ``ArgumentSequenceEntryType``'s (lines 687 and 689).
* XTCE 1.1 specification: Annex A.2, Schema Text, p. 27,
  ``IncludeCondition``: "This entry will only be included in the sequence
  when this condition is true. If no IncludeCondition is given, then it
  is will be included."
* XTCE 1.1 schema: ``SequenceEntryType``'s ``IncludeCondition`` (line
  390), its annotation (line 392): "If no IncludeCondition is given, then
  it is will be included."
* 660.1-G-2: 4.3.4.8.2, EntryList Entry Pattern, p. 4-141:
  "IncludeCondition allows for the optional inclusion of an item in the
  EntryList given some condition"; 4.3.4.8.10.4, IncludeCondition
  Element, p. 4-149: "The IncludeCondition conditionally includes the
  entry."; 5.3.4, IncludeCondition, p. 5-8: "the parameter CheckSum is
  included if the parameter instance of CSFlag (instance 0) is set to
  '1'."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 45 in the manual
<tcs-xtce.html#reading-contradictory-45>`__.

Why no option: read literally, the clause would make an ``IncludeCondition`` do
nothing, which the schema's next sentence (XTCE 1.3 schema, line 689), XTCE
1.1's annotation (XTCE 1.1 schema, line 392) and the Element Description
(4.3.4.8.10.4, p. 4-149; 5.3.4, p. 5-8) all deny.

Differences between XTCE versions that bear on it: `1112-405
<xtce-version-differences.html#v1112-405>`__.

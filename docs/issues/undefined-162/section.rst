.. _undefined 162:

Undefined 162: A path to an argument in XTCE 1.2
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

In XTCE 1.2 an ``ArgumentAssignment``'s ``argumentName`` and the
``argumentRef`` of an ``ArgumentRefEntry`` or ``ArrayArgumentRefEntry``
are each a ``NameReferenceType``, whose annotation says a reference may
carry a path of SpaceSystem names. An argument, though, belongs to a
``MetaCommand``'s ``ArgumentList``, not to a SpaceSystem, and nothing
says what a path to one names. XTCE 1.2's ``ArgumentInstanceRefType``
says of its own reference "There is no path, this is a local
reference". XTCE 1.3 allows no path in any of them. (XTCE 1.1, which
tcs-xtce doesn't read, has the same ``NameReferenceType`` on
``argumentName`` and on ``ArgumentRefEntry``'s ``argumentRef``.)

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``argumentRef`` (lines 265 and 285) and
  ``argumentName`` (line 1357) are ``ExpandedNameReferenceNoPathType``
  (line 5350), whose annotation says "path is not a possibility".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``ArgumentArgumentRefEntryType`` (line 222) and
  ``ArgumentArrayArgumentRefEntryType`` (line 232), their ``argumentRef``
  (lines 228 and 248); ``ArgumentAssignmentType`` (line 1316), its
  ``argumentName`` (line 1320); ``NameReferenceType`` (line 5011);
  ``ArgumentInstanceRefType`` (line 1500), its ``argumentRef`` (line
  1504).
* XTCE 1.1 specification: not addressed; its "Note – on Names", p. 5,
  reserves '/' to separate SpaceSystem names.
* XTCE 1.1 schema: ``ArgumentAssignment``'s ``argumentName`` (line 964)
  and ``ArgumentRefEntry``'s ``argumentRef`` (line 1257) are
  ``NameReferenceType`` (line 2759); ``ArrayArgumentRefEntry`` (line
  1262) is an ``ArrayParameterRefEntryType`` and has no ``argumentRef``.
* 660.1-G-2: 3.3, "NAME REFERENCES", pp. 3-1 and 3-2, describes paths of
  SpaceSystem names without mentioning arguments; 4.4.5.2.4.4,
  "ArgumentRefEntry Element", p. 4-166, calls ``argumentRef`` "the
  NameReference to an Argument"; 4.4.5.2.3.3, "ArgumentAssignmentList
  Element", p. 4-163, uses plain names.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 162 in the manual
<tcs-xtce.html#reading-undefined-162>`__.

Differences between XTCE versions that bear on it: `1213-091
<xtce-version-differences.html#v1213-091>`__, `1213-094
<xtce-version-differences.html#v1213-094>`__.

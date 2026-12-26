.. _contradictory 92:

Contradictory 92: A one-character name before an index or a member in a reference
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The XTCE 1.3 schema's ``ExpandedNameReferenceWithPathType``, the type of
``parameterRef`` wherever a reference may reach into an array or an
aggregate, describes its values as references to a named object, with
the name of the schema's ``NameType``, which may be a single character,
and an array's index or an aggregate's member after it. The pattern
that restricts the type says otherwise. Read as XML Schema's regular
expressions are defined (a whole-value match), its last part requires
the name before the first ``[`` or ``.`` to be at least two characters
long: it matches ``TT[2]``, ``TT.m`` and ``TT[2].m``, and refuses
``T[2]``, ``T.m``, ``T[2].m`` and ``T[2][3]``. Nothing in the
description, or anywhere else in the specification, gives a one-character
name a meaning of its own there, so the description and the pattern
contradict one another.

libxml2's XML Schema validator (version 2.15.2 was checked) accepts all
four references, so a document using them is valid as libxml2 reads it.

Locations:

* XTCE 1.3 schema: ``ExpandedNameReferenceWithPathType`` (line 5366),
  its documentation (line 5368) and its pattern (line 5371); ``NameType``
  (line 5325).
* XTCE 1.2 schema: no such type; ``parameterRef`` is a
  ``NameReferenceType`` there, whose pattern has no indexes or members.

tcs-xtce's reading: `contradictory 92 in the manual
<tcs-xtce.html#reading-contradictory-92>`__.

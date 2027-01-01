.. _contradictory 77:

Contradictory 77: An aggregate member that is an array
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema lets a ``Member``'s ``typeRef`` name any type, an array type
included, but its annotation of ``MemberType`` says "References to an array
data type is currently not supported". The Element Description says the
opposite: "Further members can now point to ArrayParamaterTypes".

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``MemberType`` (line 3670), its annotation (line 3672):
  "References to an array data type is currently not supported", and its
  ``typeRef``, a ``NameReferenceType`` that may name any type.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``MemberType`` (lines 3517 and 3519).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: no contradiction; ``Member`` (line 1893): "The other
  DataType may be any other DataType".
* 660.1-G-2: 4.3.2.4.11.2, "MemberList/Member Elements", p. 4-110:
  "Further members can now point to ArrayParamaterTypes"; 5.9, "Array
  Parameters", p. 5-30: "a member of an Aggregate can refer to an
  ArrayParameterType in XTCE 1.2 now".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 77 in the manual
<tcs-xtce.html#reading-contradictory-77>`__.

Why no option: the schema's type allows the member, so the document is
valid and a compliant tool interprets it (XTCE 1.3, 2, p. 1); the Element
Description sides with that against ``MemberType``'s annotation.

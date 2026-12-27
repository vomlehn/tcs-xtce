.. _undefined 181:

Undefined 181: The initialValue of a member of an XTCE 1.2 argument's aggregate type
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

XTCE 1.2 gives a parameter's aggregate type and an argument's aggregate
type members of one type, ``MemberType``, whose ``initialValue`` its
schema says sets the initial values of parameters, overriding the one
their type gives. Nothing says what a member's ``initialValue`` does in
an argument's aggregate type: whether it is the initial value of the
argument's member, as for a parameter, or means nothing. XTCE 1.3 extends
the annotation to arguments, which settles the point for XTCE 1.3
documents only, as a later version's annotation doesn't say what an
earlier version's document meant.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``MemberType`` (line 3670), its ``initialValue``
  (line 3678), annotated as setting the initial values of parameters and
  of arguments.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``MemberType`` (line 3517), whose annotation says a
  member's ``typeRef`` names an argument type in an argument's aggregate;
  its ``initialValue`` (line 3525), annotated as setting the initial
  values of parameters alone; ``AggregateArgumentType`` (line 1296) has
  such members through ``MemberListType`` (line 3534).
* 660.1-G-2: 4.3.2.4.11.2, "MemberList/Member Elements", p. 4-110,
  describes a parameter's aggregate type alone; nothing on an argument's.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 181 in the manual
<tcs-xtce.html#reading-undefined-181>`__.

Differences between XTCE versions that bear on it: `1213-055
<xtce-version-differences.html#v1213-055>`__.

.. _contradictory 19:

Contradictory 19: ``IndirectParameterRefEntry``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

In an entry list, the schema describes an ``IndirectParameterRefEntry``
as an earlier value of a parameter, other than the one reported most
recently. Its type's
annotation, and the Element Description, make it an entry whose
parameter is named by the value of a ``ParameterInstance``, for dwell
telemetry.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``EntryListType``'s ``IndirectParameterRefEntry``
  (lines 560 and 562), and ``CommandContainerEntryListType``'s (lines 1834
  and 1836): "Specify a previous (not last reported) value of a Parmeter
  to be a part of this container layout definition."; but
  ``IndirectParameterRefEntryType`` (lines 572 and 574): "An entry whose
  name is given by the value of a ParamameterInstance.  This entry may be
  used to implement dwell telemetry streams."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``EntryListType`` (lines 523 and 525),
  ``CommandContainerEntryListType`` (lines 1775 and 1777) and
  ``IndirectParameterRefEntryType`` (lines 535 and 537).
* XTCE 1.1 specification: not addressed in its text; A.2 "Schema Text",
  p. 29, reprints ``IndirectParameterRefEntryType``.
* XTCE 1.1 schema: no contradiction; ``EntryListType``'s
  ``IndirectParameterRefEntry`` (line 464) has no annotation, and
  ``IndirectParameterRefEntryType`` (lines 524 and 526) has the dwell
  annotation.
* 660.1-G-2: 4.3.4.8.8, "IndirectParameterRefEntry", pp. 4-144 and 4-145:
  it "reads a parameter instance that contains the name of the parameter
  to include in the container" and "may be used to implement telemetry
  streams".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 19 in the manual
<tcs-xtce.html#reading-contradictory-19>`__.

Why no option: the type's own annotation (XTCE 1.3 schema, line 574), its
``aliasNameSpace`` attribute (line 581), which has a use only when the
instance's value names a parameter, and the Element Description (4.3.4.8.8,
pp. 4-144 and 4-145) all make it a dwell entry; only the element's
one-line annotation (lines 562 and 1836) differs, and a previous value has no
meaning as bits being decoded.

Differences between XTCE versions that bear on it: `1112-422
<xtce-version-differences.html#v1112-422>`__, `1112-501
<xtce-version-differences.html#v1112-501>`__.

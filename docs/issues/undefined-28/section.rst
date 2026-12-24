.. _undefined 28:

Undefined 28: ``containerEnd`` in a container whose size varies
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

``containerEnd`` is an offset from the end of the container, and the
Element Description makes its use rest on the container's size being
fixed, or known within a range,
but nothing says where the end of a packet whose size varies is. The 1.2
and 1.3 schemas also propose ``nextEntry`` for deprecation, without saying
what a reader is to do with a document that uses it.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``LocationInContainerInBitsType`` (line 585), its
  annotation (line 587): ""containerEnd" is given as a positive offset from
  the end of the container" and "The "nextEntry" attribute value is proposed
  for deprecation and should be avoided"; ``ReferenceLocationType`` (lines
  828 and 830): "If going backwards (containerEnd and nextEntry) then, the
  location refers to the end of the entry".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotations, ``LocationInContainerInBitsType``
  (lines 548 and 550) and ``ReferenceLocationType`` (lines 791 and 793).
* XTCE 1.1 specification: Annex A.2, "Schema Text", p. 26: "relative to the
  end of the container (containerEnd)"; ``nextEntry`` is not deprecated.
* XTCE 1.1 schema: ``SequenceEntryType``'s ``LocationInContainerInBits``
  (line 361), its ``referenceLocation`` (lines 368 and 370), with only the
  text of ``ReferenceLocationType``; ``nextEntry`` is not deprecated.
* 660.1-G-2: 4.3.4.8.10.2.2, "referenceLocation Attribute", p. 4-148: "The
  use of both containerEnd and nextEntry depends on a known fixed size or
  range"; 5.3.2.2.4, "Example #3--ContainerEnd", p. 5-5, Table 5-3, uses a
  container whose ``SizeInBits`` is fixed at 100.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 28 in the manual
<tcs-xtce.html#reading-undefined-28>`__.

Differences between XTCE versions that bear on it: `1112-408
<xtce-version-differences.html#v1112-408>`__, `1112-481
<xtce-version-differences.html#v1112-481>`__.

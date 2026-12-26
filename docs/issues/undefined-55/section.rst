.. _undefined 55:

Undefined 55: ``nextEntry`` before an entry whose size varies
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``nextEntry`` location places the end of an entry, so its start is that
end less its size. The Element Description makes its use depend on "a
known fixed size or range", which allows a size that varies within a
range, such as one a value decoded earlier gives, but nothing says where
an entry starts whose size only decoding it tells, such as a terminated
string. See also `undefined 28`_, on ``containerEnd``, which the same
sentence covers, and which also has the deprecation of ``nextEntry``.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ReferenceLocationType`` (lines 828 and 830): "If
  going backwards (containerEnd and nextEntry) then, the location refers
  to the end of the entry"; ``LocationInContainerInBitsType`` (line 585),
  its annotation (line 587): "The "nextEntry" attribute value is proposed
  for deprecation and should be avoided".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotations, ``ReferenceLocationType`` (lines
  791 and 793) and ``LocationInContainerInBitsType`` (lines 548 and 550).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: not addressed; ``SequenceEntryType``'s
  ``LocationInContainerInBits`` (line 361) and its ``referenceLocation``
  (lines 368 and 370).
* 660.1-G-2: 4.3.4.8.10.2.2, "referenceLocation Attribute", p. 4-148: "The
  use of both containerEnd and nextEntry depends on a known fixed size or
  range".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 55 in the manual
<tcs-xtce.html#reading-undefined-55>`__.

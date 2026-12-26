.. _undefined 167:

Undefined 167: An XTCE 1.2 service reference that names two services
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

In XTCE 1.2, as in XTCE 1.1, a ``FixedFrameStream``'s ``ServiceRef`` names
a service twice: in its text, a name reference, and in its required
``serviceRef`` attribute. Nothing says which one counts when they name
different services. In XTCE 1.2 the text cannot be empty, since the
pattern of its name-reference type needs at least one character (XTCE
1.1's type was any string). The Element
Description's example gives the service in the attribute only, with no
text, and so is invalid against the XTCE 1.2 schema. XTCE 1.3 keeps only
the attribute.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ServiceRefType`` (line 5579), an empty element with a
  required ``serviceRef`` (line 5583); ``FixedFrameStream``'s
  ``ServiceRef`` (line 2987).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``ServiceRefType`` (line 5220), "A reference to a
  Service": text of ``NameReferenceType`` (line 5011), whose pattern (line
  5016) needs a name, with a required ``serviceRef`` attribute (line
  5226), also a ``NameReferenceType``; ``FixedFrameStream``'s
  ``ServiceRef`` (line 2844).
* XTCE 1.1 specification: not addressed in its text; A.2, "Schema Text",
  reprints ``ServiceRefType``, p. 24, and its use, p. 51.
* XTCE 1.1 schema: ``ServiceRefType`` (line 260), the same text and
  attribute (line 266), its ``NameReferenceType`` (line 2759) any string;
  ``FixedFrameStream``'s ``ServiceRef`` (line 1677).
* 660.1-G-2: 4.3.6, "StreamSet", p. 4-156: a stream's ``ServiceRef``
  refers to a service that holds a set of containers; its example has
  ``<xtce:ServiceRef serviceRef="CCSDSServices"/>``, with no text.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 167 in the manual
<tcs-xtce.html#reading-undefined-167>`__.

Differences between XTCE versions that bear on it: `1213-175
<xtce-version-differences.html#v1213-175>`__.

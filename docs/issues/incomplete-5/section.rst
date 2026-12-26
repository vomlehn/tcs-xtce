.. _incomplete 5:

Incomplete 5: XInclude
~~~~~~~~~~~~~~~~~~~~~~

The Element Description says XTCE 1.2 added XInclude: "Xinclude is
supported", the schema imports ``xml.xsd`` "for supporting xinclude",
and SpaceSystem has the ``xml:base`` attribute, also "for xinclude
support". The XTCE 1.3 schema says "The XInclude facility is also
available at the SpaceSystem element for managing the size of XTCE
documents". Neither says which of XInclude 1.0's features apply: an
include of XML only (``parse="xml"``) or of text too; an ``xpointer``
that picks out a part of a document; a ``fallback`` for a resource that
can't be had; URLs as well as files. Nor do the schema's content models
admit an ``xi:include`` anywhere, so a document that has one is not
schema-valid as written; it is valid only once its includes are put in
place, and ``xml:base``, which XInclude puts on what it includes, is
allowed only on a SpaceSystem.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: the import of ``xml.xsd`` (line 30); SpaceSystem's
  ``xml:base`` (line 151); ``SystemTypeType``'s ``assetComponent``
  annotation (line 172): "The XInclude facility is also available at
  the SpaceSystem element for managing the size of XTCE documents, in
  addition to the internal organization."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the import of ``xml.xsd`` (line 30); SpaceSystem's
  ``xml:base`` (line 141).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: not addressed.
* 660.1-G-2: 2.3.2, "Changes from XTCE 1.1 to XTCE 1.2", p. 2-3:
  "Xinclude is supported."; 4.2.4, "Import XML.XSD", p. 4-3: "the
  next element after schema is an import element for the XML.XSD that
  is used for supporting xinclude"; 4.2.5, "XML:BASE Attribute", p.
  4-3: "XML:BASE ATTRIBUTE is also used for xinclude support."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.
* XML Inclusions (XInclude) Version 1.0 (Second Edition), W3C
  Recommendation, 15 November 2006: what an ``xi:include`` is (3.1),
  its fallback (3.2), inclusion loops (4.2.7) and the base URI fixup
  that adds ``xml:base`` (4.5.5).

tcs-xtce's reading: `incomplete 5 in the manual
<tcs-xtce.html#reading-incomplete-5>`__.

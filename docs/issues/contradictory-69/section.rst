.. _contradictory 69:

Contradictory 69: The Header's ``validationStatus``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description says ``validationStatus`` "indicates the XTCE
document validation status (successful, failed, etc.). The content of
the validationStatus attribute is left up to the end user." Every
schema makes it a required enumeration, ``Unknown``, ``Working``,
``Draft``, ``Test``, ``Validated``, ``Released`` or ``Withdrawn``,
"the state of this document in the evolution of the project using it",
so the values the Element Description suggests are invalid, and the
attribute means a stage of the document's life, not a result.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.1, "The Header Record",
  p. 6.
* XTCE 1.3 schema: ``HeaderType`` (line 4853), ``validationStatus``
  (line 4894), ``use="required"``, its annotation (line 4896);
  ``ValidationStatusType`` (line 5668), its values (lines 5670 to 5676).
* XTCE 1.2 specification: not addressed; 6.1.1, p. 6.
* XTCE 1.2 schema: the same, ``HeaderType`` (line 4557),
  ``validationStatus`` (line 4598), ``ValidationStatusType`` (line 5308).
* XTCE 1.1 specification: not addressed; A.2, "Schema Text", p. 67,
  reprints the values.
* XTCE 1.1 schema: ``HeaderType`` (line 2552), ``validationStatus`` (line
  2583), the same seven values (lines 2586 to 2592).
* 660.1-G-2: 4.2.7.6, "validationStatus Attribute", p. 4-6, as quoted.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 69 in the manual
<tcs-xtce.html#reading-contradictory-69>`__.

Why no option: a document must validate with the schema (XTCE 1.3, 6.3, p. 16),
whose enumeration decides the values (XTCE 1.3 schema, ``ValidationStatusType``,
line 5668), and tcs-xtce computes nothing from the ``Header``, so none of its
output depends on the meaning.

.. _contradictory 59:

Contradictory 59: The form of a CRC's polynomial
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description says the CRC gives "the polynomial itself (see
4.3.2.2.6.3, which reuses the same schema types)", a
``PolynomialCalibrator``'s list of ``Term`` elements of a
``coefficient`` and an ``exponent``. In XTCE 1.2 and 1.3 a CRC's
``Polynomial`` is ``hexBinary``: "The polynomial coefficients for the
CRC are defined as a truncated hex value". A CRC written with terms is
invalid; the Element Description describes XTCE 1.1, whose CRC
``Polynomial`` was a ``PolynomialType``.

Locations:

* XTCE 1.3 specification: not addressed; 6.2.2, "Polynomial", p. 16, is
  about the calibrator.
* XTCE 1.3 schema: ``CRCType`` (line 3919), its annotation (line 3921),
  ``Polynomial`` (line 3924), ``hexBinary``.
* XTCE 1.2 specification: as XTCE 1.3, 6.2.2, p. 16.
* XTCE 1.2 schema: ``CRCType`` (line 3730), its annotation (lines 3732
  to 3739), ``Polynomial`` (line 3742).
* XTCE 1.1 specification: A.2, "Schema Text", p. 66: "Legal values for
  coefficient's are 0 or 1."
* XTCE 1.1 schema: no contradiction; ``CRC`` (line 2525), ``Polynomial``
  of ``xtce:PolynomialType`` (line 2531).
* 660.1-G-2: 4.3.2.2.5.3, "ErrorDetectCorrect Element", p. 4-25, as
  quoted.
* 660.0-B-2: as XTCE 1.2, p. 26, and through Annex A, the XTCE 1.2
  schema.

tcs-xtce's reading: `contradictory 59 in the manual
<tcs-xtce.html#reading-contradictory-59>`__.

Why no option: a document must validate with the schema (XTCE 1.3, 6.3, p. 16),
and the XTCE 1.3 schema's CRC ``Polynomial`` is ``hexBinary`` (line 3924); the
Element Description describes XTCE 1.1's form, which matters only for XTCE 1.1
documents.

Differences between XTCE versions that bear on it: `1112-094
<xtce-version-differences.html#v1112-094>`__, `1112-099
<xtce-version-differences.html#v1112-099>`__, `1112-103
<xtce-version-differences.html#v1112-103>`__, `1213-029
<xtce-version-differences.html#v1213-029>`__, `1213-033
<xtce-version-differences.html#v1213-033>`__.

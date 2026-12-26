.. _contradictory 52:

Contradictory 52: Calibrators as named and aliased items
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description says the calibrators "are NameDescription types.
They can be optionally named, have aliases, or have AncillaryData." In
XTCE 1.2 and 1.3 each calibrator is a ``BaseCalibratorType``, which
"Supplies an optional non-reference-able name and short description":
it has a ``name``, a ``shortDescription`` and an ``AncillaryDataSet``,
but no ``AliasSet`` or ``LongDescription``, so a calibrator with
aliases is invalid. The Element Description describes XTCE 1.1, whose
``CalibratorType`` extends ``OptionalNameDescriptionType``.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``BaseCalibratorType`` (line 2791), its annotation
  (line 2793), its ``name`` (line 2802).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``BaseCalibratorType`` (line 2648), its annotation
  (line 2650), its ``name`` (line 2659).
* XTCE 1.1 specification: A.2, "Schema Text", p. 50, ``CalibratorType``.
* XTCE 1.1 schema: no contradiction; ``CalibratorType`` (line 1574)
  extends ``OptionalNameDescriptionType`` (line 2819), which has an
  ``AliasSet``.
* 660.1-G-2: 4.3.2.2.6.1, "General" (of the numeric calibrators), p.
  4-39, its note, as quoted.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 52 in the manual
<tcs-xtce.html#reading-contradictory-52>`__.

Why no option: a document must validate with the schema (XTCE 1.3, 6.3, p. 16),
and the XTCE 1.3 schema's ``BaseCalibratorType`` (line 2791) has no
``AliasSet``; the Element Description describes XTCE 1.1's ``CalibratorType``,
which matters only for XTCE 1.1 documents.

Differences between XTCE versions that bear on it: `1112-160
<xtce-version-differences.html#v1112-160>`__, `1112-161
<xtce-version-differences.html#v1112-161>`__, `1112-163
<xtce-version-differences.html#v1112-163>`__.

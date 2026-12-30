.. _incomplete 35:

Incomplete 35: The raw value of a value no packet gave
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A reference to a parameter with ``useCalibratedValue`` false reads the
parameter's raw value: the value as its data encoding holds it, before
any calibrator. A value that a packet gave has one. A value that no
packet gave has none until something encodes it: the parameter's
``initialValue``, which the schema says is calibrated, or a value the
program, a ``ParameterToSet`` or an algorithm set. Where such a
reference reads a parameter's last recorded value, as one reads a
parameter the packet doesn't carry from the conceptual value table
(`undefined 168`_), the value it finds may be one of these. XTCE says
which value the reference uses, the raw or the calibrated, but not what
it reads where the raw value doesn't exist: one worked out from the
value by the inverse of the calibrator and the encoding, or no value.
It matters only for a type whose raw value differs from its value, one
with a calibrator or a time; a type without a data encoding has no raw
value at all, which is `incomplete 31`_.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ParameterInstanceRefType`` (line 1033), its
  ``useCalibratedValue`` (line 1040), which says only which value is
  read; ``initialValue`` of a ``Parameter`` (line 1104), annotation
  (line 1106): "Values are calibrated unless there is an option to
  override it."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``ParameterInstanceRefType`` (line 996),
  ``useCalibratedValue`` (line 1003), ``initialValue`` (line 1067).
* XTCE 1.1 specification: not addressed; its reprint of the schema,
  p. 33, gives the attribute and nothing more.
* XTCE 1.1 schema: ``ParameterInstanceRefType`` (line 674),
  ``useCalibratedValue`` (line 681).
* 660.1-G-2: 3.4.3.2.4, "useCalibratedValue Attribute", p. 3-8, and
  3.4.4, p. 3-18: the attribute chooses the raw or the calibrated value,
  and 3.4.4 reads a value from the conceptual value table; nothing on a
  value with no raw value.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

Other implementations: Yamcs 5.14.2's
``MatchCriteriaEvaluatorFactory.resolveParameter`` takes the raw value
for such a reference, and where the value has none the comparison is
undefined (``AbstractComparisonEvaluator.evaluate``), which comes out as
no value.

tcs-xtce's reading: `incomplete 35 in the manual
<tcs-xtce.html#reading-incomplete-35>`__, ``--resolve-open
raw-of-unencoded``, with the resolutions ``reject``, the default,
``no-value`` and ``encode``.

.. _undefined 79:

Undefined 79: Comparing values of different kinds
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``Condition`` may compare two parameter instances, and the schema
assumes the second "of the same type as the comparison Parameter", but
nothing says what a comparison of values of different kinds gives, such
as an integer with a string, or a boolean's raw text with its value.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ComparisonCheckType`` (line 4626), its right hand
  side ``ParameterInstanceRef`` (line 4646): "Parameter is assumed to be of
  the same type as the comparison Parameter"; the same for arguments
  (line 1423).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``ComparisonCheckType`` (lines 4352 and
  4372), and for arguments (line 1386).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``ComparisonCheckType`` (line 2376), its
  ``ParameterInstanceRef``: "Parameter is assumed to be of the same type as
  the comparison Parameter".
* 660.1-G-2: 3.4.3.4.1, "General", pp. 3-10 to 3-12: "Values or other
  parameters may be used on both sides of the comparison operator", and
  3.4.3.4.2, "Condition Element", p. 3-12, nothing on their types.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 79 in the manual
<tcs-xtce.html#reading-undefined-79>`__.

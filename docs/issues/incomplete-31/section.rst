.. _incomplete 31:

Incomplete 31: The raw value of a parameter without a data encoding
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A comparison or a condition may name any parameter with
``useCalibratedValue="false"``, to compare its raw value rather than its
calibrated one. XTCE says what a raw value is only through a data
encoding: the encoding describes "the raw wire encoded form" of a type,
and the Element Description converts a raw comparison's value to "the
ParameterType's DataEncoding data type". A type may have no data
encoding, as a local value or a session variable typically has none
(`incomplete 3`_), and nothing says what the raw value of a parameter of
such a type is: whether it has one at all, whether it is its calibrated
value, or something else. The rule is given for a parameter with an
encoding and not for one without, which makes the point incomplete rather
than undefined: XTCE addresses raw values and raw comparisons, and leaves
this case unsaid.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ParameterInstanceRefType``'s ``useCalibratedValue``
  (line 1040), with no annotation; ``BaseDataType``'s annotation (line
  3205): "The encoding elements are optional because they describe the
  raw wire encoded form of the data type ... Local variables and derived
  typically do not require encoding".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``useCalibratedValue`` (line 1003) and
  ``BaseDataType``'s annotation (line 3052).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``useCalibratedValue`` (line 681); ``BaseDataType``
  (line 1919), whose encodings are optional, with no annotation on them.
* 660.1-G-2: 3.4.3.2.4, "useCalibratedValue Attribute", p. 3-8, which
  chooses between the calibrated and the raw value; 3.4.3.2.6, "value
  Attribute", p. 3-8, which for a telemetry parameter converts the value
  of a raw comparison to "the ParameterType's DataEncoding data type",
  saying nothing of a type without one; 5.10, "Defining Session
  Variables", p. 5-30, on parameters with no DataEncoding element.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `incomplete 31 in the manual
<tcs-xtce.html#reading-incomplete-31>`__.

Readings: refused by default (``--resolve-open raw-no-encoding:reject``),
or the raw value taken to be the calibrated value
(``raw-no-encoding:calibrated-as-raw``), since with no encoding nothing
converts between them. No XTCE document gives such a parameter a raw
value, so the second reading is tcs-xtce's own.

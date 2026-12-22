.. _contradictory 34:

Contradictory 34: A received value outside its ``ValidRange``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

For a parameter type the schema says a value outside the valid range is
"unreasonable", with the effect implementation dependent; for an argument
type's ``ValidRangeSet`` it calls the range a boundary check that
validates the input or output value. The Element Description calls the
valid range the overall or legal range of values, and says values outside
it are invalid but not alarmed, leaving the rest to the implementation.
None says whether a received value outside it is refused or decoded.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.3.1, "ArgumentTypeSet",
  p. 13, lists "valid range" among an argument type's information.
* XTCE 1.3 schema: ``FloatDataType``'s ``ValidRange`` (line 3562) and
  ``IntegerDataType``'s (line 3635), their annotations (lines 3564 and
  3637): "violations of the valid range make a parameter value
  "unreasonable", as opposed to reasonable to be reported. The exact
  effect of this state which should be of concern is implementation
  dependent"; ``ValidFloatRangeSetType`` (line 3785) and
  ``ValidIntegerRangeSetType`` (line 3802), the argument types'
  ``ValidRangeSet``, their ``ValidRange`` annotations (lines 3792 and
  3809): "This should be treated as a boundary check in an
  implementation to validate the input or output value."
* XTCE 1.2 specification: not addressed; 6.1.3.1, p. 13, as in 1.3.
* XTCE 1.2 schema: ``FloatDataType``'s and ``IntegerDataType``'s
  ``ValidRange`` (lines 3409 and 3482), annotations (lines 3411 and 3484)
  worded differently: "violations of the valid range make a parameter
  value "unreasonable", as opposed to reasonable to be reported, but in
  a state which should be of concern", without "implementation
  dependent"; ``ValidFloatRangeSetType`` and ``ValidIntegerRangeSetType``
  (lines 3624 and 3641), the same boundary-check annotation (lines 3631
  and 3648).
* XTCE 1.1 specification: not addressed; 7.1.3.1, "ArgumentTypeSet",
  p. 14, as in 1.3.
* XTCE 1.1 schema: ``FloatDataType``'s and ``IntegerDataType``'s
  ``ValidRange`` (lines 2042 and 2072): "The Valid Range bounds the
  universe of possible values this Parameter may have" (lines 2044 and
  2074); the argument types' ``ValidRangeSet`` (lines 901 and 923):
  "Numerical ranges that define the universe of valid values for this
  argument" (lines 903 and 925). Neither says what a value outside does.
* 660.1-G-2: 4.3.2.4.4.7, "ValidRange Element", p. 4-86: "For telemetry,
  the valid range supplies an overall possible range of value";
  4.3.2.3.9, "ValidRange and Alarms", p. 4-64: "the legal range of
  values", and p. 4-65: "values outside of this range are marked as
  invalid ... but are not really alarmed either (although this is an
  implementation-specific issue)".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema; as XTCE 1.2, p. 23,
  for 6.1.3.1.

tcs-xtce's reading: `contradictory 34 in the manual
<tcs-xtce.html#reading-contradictory-34>`__.

Differences between XTCE versions that bear on it: `1112-701
<xtce-version-differences.html#v1112-701>`__, `1213-163
<xtce-version-differences.html#v1213-163>`__, `1213-164
<xtce-version-differences.html#v1213-164>`__.

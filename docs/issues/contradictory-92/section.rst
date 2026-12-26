.. _contradictory 92:

Contradictory 92: The slope of a LinearAdjustment that gives none
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``LinearAdjustment`` scales and shifts the value a ``DynamicValue`` takes
from a parameter. With no ``slope``, the slope is 0 in XTCE 1.1, so the
result is the intercept whatever the parameter's value, at odds with the
``DynamicValue``'s own account of a value obtained from the parameter.
XTCE 1.2 gives the slope no default, and XTCE 1.3 gives it 1, which leaves
the value unchanged. One ``LinearAdjustment`` without a slope thus has
three meanings in the three versions. tcs-xtce doesn't read XTCE 1.1, so
for it the point is between XTCE 1.2, which gives no default, and XTCE
1.3; 1.1's default is kept here as history.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``LinearAdjustmentType`` (line 6147), its annotation
  (line 6149): "The default of slope=1 and intercept=0 results in no change
  to the value."; ``slope`` (line 6151), ``default="1"``.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``LinearAdjustmentType`` (line 5729): ``slope`` (line
  5733) with no default, ``intercept`` (line 5734) with ``default="0"``;
  used by ``ArgumentDynamicValueType`` and ``DynamicValueType`` (lines
  1460 and 4534).
* XTCE 1.1 specification: not addressed in its text; A.2, "Schema Text",
  pp. 64 and 67, reprints both of the 1.1 schema's.
* XTCE 1.1 schema: ``DecimalValueType`` (line 2431) and
  ``IntegerValueType`` (line 2605) each have a ``DynamicValue`` (lines 2437
  and 2611), "Uses a parameter instance to obtain the value", whose
  ``LinearAdjustment`` (lines 2444 and 2618) has ``slope`` with
  ``default="0"`` (lines 2449 and 2623).
* 660.1-G-2: 3.4.5.3, "DynamicValue Element", p. 3-19: the value "may be
  adjusted using the slope and intercept of a line"; its example gives
  both, and no default for the slope is stated.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 92 in the manual
<tcs-xtce.html#reading-contradictory-92>`__.

Differences between XTCE versions that bear on it: `1213-049
<xtce-version-differences.html#v1213-049>`__.

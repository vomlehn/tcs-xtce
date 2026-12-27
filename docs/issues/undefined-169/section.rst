.. _undefined 169:

Undefined 169: The slope of a LinearAdjustment that gives none
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``LinearAdjustment`` scales and shifts the value a ``DynamicValue`` takes
from a parameter. XTCE 1.2 gives its ``slope`` no default and doesn't say
what a ``LinearAdjustment`` without one means, while it gives the
``intercept`` a default of 0. XTCE 1.3 gives the slope a default of 1,
which with the intercept's 0 leaves the value unchanged; that settles the
point for XTCE 1.3 documents only, as a later version's default doesn't
say what an earlier version's document meant.

This was contradictory 92 until tcs-xtce stopped reading XTCE 1.1; that
number is withdrawn and points here. XTCE 1.1 gives the slope a default of
0, which makes the result the intercept whatever the parameter's value, so
the three versions gave one ``LinearAdjustment`` without a slope three
meanings, and set side by side they contradicted each other. With XTCE 1.1
no longer read, what is left is a gap in XTCE 1.2. 1.1's default is kept
here as history.

Locations:

* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``LinearAdjustmentType`` (line 5729): ``slope`` (line
  5733) with no default, ``intercept`` (line 5734) with ``default="0"``;
  used by ``ArgumentDynamicValueType`` and ``DynamicValueType`` (lines
  1460 and 4534).
* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``LinearAdjustmentType`` (line 6147), its annotation
  (line 6149): "The default of slope=1 and intercept=0 results in no change
  to the value."; ``slope`` (line 6151), ``default="1"``.
* XTCE 1.1 specification (history only): not addressed in its text; A.2,
  "Schema Text", pp. 64 and 67, reprints both of the 1.1 schema's.
* XTCE 1.1 schema (history only): ``DecimalValueType`` (line 2431) and
  ``IntegerValueType`` (line 2605) each have a ``DynamicValue`` (lines 2437
  and 2611), "Uses a parameter instance to obtain the value", whose
  ``LinearAdjustment`` (lines 2444 and 2618) has ``slope`` with
  ``default="0"`` (lines 2449 and 2623).
* 660.1-G-2: 3.4.5.3, "DynamicValue Element", p. 3-19: the value "may be
  adjusted using the slope and intercept of a line"; its example gives
  both, and no default for the slope is stated.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 169 in the manual
<tcs-xtce.html#reading-undefined-169>`__.

Differences between XTCE versions that bear on it: `1213-049
<xtce-version-differences.html#v1213-049>`__.

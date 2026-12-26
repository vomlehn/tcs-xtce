.. _ambiguous 23:

Ambiguous 23: A calibrator's operand naming the calibrated value of its own parameter
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``MathOperationCalibrator``'s ``ParameterInstanceRefOperand`` may name
the parameter the calibrator calibrates. With ``useCalibratedValue``
false it names the raw value, the value being calibrated, as the schema
says the raw value is to be named. With ``useCalibratedValue`` true, its
default, it names the parameter's calibrated value, and the schema reads
two ways there. Instance 0, the default, is "the current value of the
parameter", which is the value the calibrator is computing: the value
would then depend on itself, a loop. The operand is "the last
received/assigned value of any Parameter", which, while the calibrator
runs, is the value it computed for the packet before, as a filter uses
its own last output.

Both readings are reasonable. The second would need each such
parameter's calibrated value kept from one packet to the next, which
tcs-xtce doesn't do for any value: its cost is too high, so it is
recorded here and not offered.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ParameterInstanceRefType`` (line 1033), its
  annotation (line 1035): "a 0 value for count means use the current
  value of the parameter"; its ``useCalibratedValue`` (line 1040),
  ``default="true"``; ``MathOperationCalibratorType`` (line 2849), its
  ``ThisParameterOperand``'s annotation (line 2866): "If the raw value
  is needed, specify it explicitly using ParameterInstanceRefOperand";
  its ``ParameterInstanceRefOperand`` (line 2874), annotation (line
  2876): "the last received/assigned value of any Parameter".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``ParameterInstanceRefType`` (lines 996
  and 1003), ``ThisParameterOperand``'s annotation (line 2723) and
  ``ParameterInstanceRefOperand`` (lines 2731 and 2733).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``ParameterInstanceRefType`` (lines 674 and 681),
  the same default; ``MathOperationType``'s
  ``ParameterInstanceRefOperand`` (line 2729) is "the value of another
  Parameter" (line 2731), so one naming its own parameter isn't
  foreseen.
* 660.1-G-2: not addressed; 4.3.2.2.6.4, "MathOperationCalibrator", p.
  4-44, refers to ``MathOperationType``; 3.4.4, p. 3-18, reads instance
  zero as "the last decommutated value of the named Parameter".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 23 in the manual
<tcs-xtce.html#reading-ambiguous-23>`__.

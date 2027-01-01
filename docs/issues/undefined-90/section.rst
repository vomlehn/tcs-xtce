.. _undefined 90:

Undefined 90: What a negative ``instance`` refers to
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``ParameterInstanceRef``'s ``instance`` counts from instance 0, which
is itself read two ways (`contradictory 28`_). The schema says only that
"a negative value for count is backward in time", and the Element
Description that negative instances "reference recorded values in the
past". Nothing says what a recorded value is: an earlier value of the
parameter in the same packet, which is all a codec has while it decodes
one, or one received before, in an earlier packet, which needs the
parameter's past values kept. Nor does anything say where the count
starts: -1 may be the value before the latest one decoded, or the value
before instance 0, which differ where instance 0 is the first value in
the packet. Nor does anything say what it is while a
container is being identified, before the packet's values are known. A
positive ``instance``, "forward in time", is a value yet to come; the
Element Description says it "can be specified ... but this is not
recommended". OpenC3 COSMOS 7.6.0 doesn't read ``instance`` at all.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ParameterInstanceRefType`` (line 1033), its
  annotation (line 1035): "A positive value for instance is forward in
  time, a negative value for count is backward in time"; ``instance``
  (line 1039).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotation, ``ParameterInstanceRefType``
  (lines 996 and 998), ``instance`` (line 1002).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: the same annotation, ``ParameterInstanceRefType``
  (lines 674 and 676), ``instance`` (line 680).
* 660.1-G-2: 3.4.4, "ParameterInstanceReferences", p. 3-18: "Negative
  instances reference recorded values in the past (back in time)" and
  "Positive instances can be specified (representing recorded values
  forward in time), but this is not recommended."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 90 in the manual
<tcs-xtce.html#reading-undefined-90>`__.

Why no option for where the count starts: the schema's annotation puts
positive, zero and negative instances on one scale, forward and backward
in time from instance 0, the current value or "the first value in a
container" (``ParameterInstanceRefType``, XTCE 1.3 schema line 1035, 1.2
line 998). So a negative instance counts back from instance 0, wherever it
is; counting back from the latest value would, where instance 0 is the
first of several, give +1 and -1 one value. What a recorded value is, a
value of the same packet or of an earlier one, stays open.

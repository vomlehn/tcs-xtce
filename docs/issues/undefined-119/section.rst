.. _undefined 119:

Undefined 119: What a false ``ValidityCondition`` does
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A parameter's ``ValidityCondition`` must hold for the parameter to be
valid, and while it doesn't, the Element Description calls the values
invalid. Neither says what an invalid value does to anything else: to
its own alarm, which may still be evaluated or may have no level, and
be counted towards ``minViolations`` or not; or to the algorithms and
conditions that read it, which may use it as usual or see it as absent.

Seeing it as absent raises two more open points. One is where: in the
conditions evaluated once the packet is decoded (algorithms, alarm
contexts, other parameters' validity), and perhaps in a context
calibrator's match as well. The other is what an algorithm given an
absent input does: run without it, or not run. A reading that also
withholds the value from what shapes decoding (``IncludeCondition``,
``RestrictionCriteria``, dynamic sizes and repeat counts) is not
reasonable: the layout would then depend on a validity that may be
settled only by values later in the same packet, so the result would
depend on an order of evaluation that XTCE never defines.

A third arises where a value is read from the conceptual value table, as
a condition reads a parameter its own packet doesn't carry (`undefined
168`_): a value withheld "as though the packet didn't hold it" leaves
open what a reader in another packet finds, no value, or the latest
value that was valid.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ParameterPropertiesType`` (line 1044), its
  ``ValidityCondition`` (line 1054), annotation (line 1056): "Optional
  condition that must be true for this Parameter to be valid."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same: ``ParameterPropertiesType`` (line 1007),
  its ``ValidityCondition`` (line 1017).
* XTCE 1.1 specification: not addressed; its schema text, pp. 31 and
  32, reprints the element.
* XTCE 1.1 schema: ``ParameterPropertiesType`` (line 594), its
  ``ValidityCondition`` (line 604), with the same annotation.
* 660.1-G-2: 4.3.3.10, "ValidityCondition Element", p. 4-128: while the
  condition doesn't hold, the second parameter's values "are invalid",
  nothing on what follows.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 119 in the manual
<tcs-xtce.html#reading-undefined-119>`__.

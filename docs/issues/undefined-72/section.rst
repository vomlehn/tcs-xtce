.. _undefined 72:

Undefined 72: A size or count from a value with an ``IncludeCondition``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A size, count or index may come from a value whose entry has an
``IncludeCondition``. When the condition doesn't hold, "it is as if the
entry does not exist", and nothing says what a size from it is then.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``SequenceEntryType``'s ``IncludeCondition`` (line 687),
  its annotation (line 689): "When the include condition evaluates to
  false, it is as if the entry does not exist"; the same for commands (lines
  724 and 726); ``DynamicValueType`` (line 4803).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``IncludeCondition`` (lines 650 and 652, 687
  and 689), ``DynamicValueType`` (line 4524).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``IncludeCondition`` (line 390), and ``IntegerValueType``'s
  ``DynamicValue`` (line 2613).
* 660.1-G-2: not addressed. 3.4.5.3, "DynamicValue Element", p. 3-19,
  says only that it "uses a ParameterInstanceRef to look up the size in
  the named parameter value table"; 5.3.4, "IncludeCondition", p. 5-8,
  that the entry is included "If the conditions are true"; 5.3.5, "In
  Combination", p. 5-9, that the parameter "is only valid if ID (instance
  0) is '1'"; and 5.8.4, "In IncludeCondition", p. 5-29, that its
  instance "cannot refer 'forward'". None says what size a value left
  out gives.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 72 in the manual
<tcs-xtce.html#reading-undefined-72>`__.

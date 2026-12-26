.. _undefined 129:

Undefined 129: A parameter read before any value of it has come
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Several things read a parameter's value at a moment of their own, not
when a packet holding it arrives: an algorithm's inputs, when another
trigger runs it, a periodic trigger above all, which may fire before any
input has come; the condition of a ``TransmissionConstraint`` or of a
``ContextSignificance``, when a command is about to be sent; and the
time a ``TimeAssociation`` names, when a value is to be time-tagged.
Nothing says what they do when the parameter has had no value yet and
has no ``initialValue`` to start with (`undefined 37`_ makes that its
starting value where there is one). An algorithm or a condition may
not be evaluated until a value exists; a condition may be taken as
false or as true; or what reads it may wait for a value, a constraint
holding the command until one comes or its ``timeOut`` ends.
`undefined 34`_ is a different case: a value a packet leaves out.

A value withheld because its ``ValidityCondition`` doesn't hold, as
`undefined 119`_ allows, is a value that isn't there too: another
parameter's ``AlarmConditions`` or ``CustomAlarm``, or a custom
criterion, given one raises the same question.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``InputParameterInstanceRefType`` (line 2637), an
  input with no word on a value not yet received;
  ``TransmissionConstraintType`` (line 2365); ``ContextSignificanceType``
  (line 2175) and its ``ContextMatch`` (line 2180);
  ``TimeAssociationType`` (line 1273).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 2502, 2298, 2111 and 2116, and 1236.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``TimeAssociationType`` (line 654); the same for the
  rest.
* 660.1-G-2: 4.4.5.3.2, "TransmissionConstraintList Element", p.
  4-171: a constraint checks that a command may be sent "in the current
  operating mode", and its ``timeOut`` is how long it is valid;
  4.4.5.3.4, "ContextSignificanceList Element", p. 4-172; 4.3.3.12,
  "TimeAssociation Element", p. 4-130. None says what a value not yet
  received does.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 129 in the manual
<tcs-xtce.html#reading-undefined-129>`__.

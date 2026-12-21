.. _undefined 82:

Undefined 82: An alarm in an array that reads an element of the array
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The alarm of a value in an array, an element or a member of one, is
evaluated for each element. Its ``ContextMatch``, ``AlarmConditions`` or
``CustomAlarm`` input may name an element of that same array by index,
such as ``Recs[1].Id`` for the alarm of ``Recs[].Temp``. Nothing says
whether that means the element at that index in every case, or one taken
relative to the element whose value is judged, nor what it reads when
that element comes after the value in the packet and isn't yet decoded.

Locations:

* XTCE 1.3 specification: 6.1, "The Root Object - The SpaceSystem", p.
  5: "The square brackets are reserved for array indexes", with nothing
  on an index read from inside the array.
* XTCE 1.3 schema: ``ParameterRefType`` (line 1170), its annotation
  (line 1172): "To reference an individual member of an array use the
  zero based bracket notation"; ``ParameterInstanceRefType`` (lines 1033
  and 1035): "a 0 value for count means use the current value of the
  parameter or the first value in a container"; ``AlarmType`` (line
  5799), its ``AlarmConditions`` (line 5806), nothing on alarms of array
  elements.
* XTCE 1.2 specification: the same, 6.1, p. 5.
* XTCE 1.2 schema: the same, ``ParameterRefType`` (lines 1133 and 1135),
  ``ParameterInstanceRefType`` (line 996), ``AlarmType`` (line 5419).
* XTCE 1.1 specification: the same, 7.1, "The Root Object - The
  SpaceSystem", p. 5.
* XTCE 1.1 schema: the same, ``ParameterRefType`` (lines 685 and 687),
  ``ParameterInstanceRefType`` (line 674).
* 660.1-G-2: 3.3.3.2, "ParameterInstanceReference Syntax Rules", p. 3-3:
  "The Array Cell Reference is typical array square bracket ('[ ]')
  notation", with nothing on a reference from inside the array; 3.4.4,
  "ParameterInstanceReferences", p. 3-18: "An instance of zero means the
  last decommutated value of the named Parameter".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 82 in the manual
<tcs-xtce.html#reading-undefined-82>`__.

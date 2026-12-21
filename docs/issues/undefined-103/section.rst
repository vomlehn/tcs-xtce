.. _undefined 103:

Undefined 103: Two inputs of one ``InputSet`` with one name
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An algorithm's ``InputSet`` lists what the algorithm is given:
parameters, each by an ``InputParameterInstanceRef`` with an optional
``inputName``; in a command, arguments, each by an
``InputArgumentInstanceRef``, which has no name of its own; and
``Constant``\ s, each with a ``constantName``. Nothing says that the
names of one ``InputSet``'s inputs must differ, nor what an input
without an ``inputName`` is called. An implementation that hands an
algorithm its inputs by name must call such an input something, and the
name of what it reads, the last part of its reference, is the natural
choice; then ``A/Temp`` and ``B/Temp``, or a parameter and an argument
both called ``Temp``, have one name, as may a ``Constant`` and either.
The schema has no constraint that would refuse two inputs of one name,
and an algorithm given two can't tell which is which.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.6.3, "InputAlgorithm",
  p. 11, says only that the inputs "may be named Parameter Instances or
  constants".
* XTCE 1.3 schema: ``InputSetType`` (line 2647) and
  ``ArgumentInputSetType`` (line 1525), lists of inputs with no
  constraint on their names; ``InputParameterInstanceRefType`` (line
  2637), whose annotation calls ``inputName`` an optional "friendly"
  name; ``ConstantType`` (line 2547), whose ``constantName`` is the name
  the algorithm reads the value by; and ``ArgumentInstanceRefType``
  (line 1547), with no name attribute besides ``argumentRef``.
* XTCE 1.2 specification: the same, 6.1.2.6.3, "InputAlgorithm", p. 11.
* XTCE 1.2 schema: the same: ``InputSetType`` (line 2512),
  ``ArgumentInputSetType`` (line 1483),
  ``InputParameterInstanceRefType`` (line 2502), ``ConstantType`` (line
  2420) and ``ArgumentInstanceRefType`` (line 1500).
* XTCE 1.1 specification: not addressed; 7.1.2.6.3, "InputAlgorithm",
  p. 13, as in 1.3.
* XTCE 1.1 schema: ``InputAlgorithmType``'s ``InputSet`` (line 1491),
  whose ``ParameterInstanceRef`` has an optional ``inputName`` (line
  1501) and whose ``Constant`` has a ``constantName`` (line 1511); there
  are no argument inputs.
* 660.1-G-2: not addressed; 3.4.3.5, "CustomAlgorithm Element", p.
  3-14, says only that the element "includes a list of parameters and
  constants".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 103 in the manual
<tcs-xtce.html#reading-undefined-103>`__.

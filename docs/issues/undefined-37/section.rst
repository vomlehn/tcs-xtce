.. _undefined 37:

Undefined 37: What an initialValue gives
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An argument's or parameter's ``initialValue`` takes precedence over its
type's, and is the value it starts with, but XTCE says no more of what it
gives:

* XTCE never says that an argument's is sent when the operator gives none,
  nor that a command can't be sent without one, nor what an argument with
  none is sent as.
* It doesn't say what a packet gives a parameter with one that the packet
  leaves out, such as an entry whose ``IncludeCondition`` doesn't hold: no
  value, the ``initialValue``, or the value the last packet that held it
  gave.
* It doesn't say which a derived meta-command sends where its
  ``ArgumentAssignment`` gives an argument of its base another value than
  the argument's ``initialValue``: the assigned value, the
  ``initialValue`` being only where the argument starts, or neither, the
  two disagreeing.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.3.2.2, "ArgumentList",
  pp. 14-15: "command arguments are variable inputs to a command either
  supplied by an operator or automation software".
* XTCE 1.3 schema: ``ArgumentType``'s ``initialValue`` (lines 1689 and
  1691): "Takes precedence over an initial value given in the data type".
* XTCE 1.2 specification: not addressed; the same text, 6.1.3.2.2, p. 15.
* XTCE 1.2 schema: the same, ``ArgumentType``'s ``initialValue`` (lines 1630
  and 1632), which adds "Values are calibrated unless there is an option to
  override it".
* XTCE 1.1 specification: not addressed; 7.1.3.2.2, "ArgumentList", p. 16;
  Annex A.2, "Schema Text", p. 39: "Will overwrite an initial value defined
  for the ArgumentType".
* XTCE 1.1 schema: ``MetaCommandType``'s ``ArgumentList/Argument``
  ``initialValue`` (lines 994 and 996): "Used to set the initial calibrated
  values of Arguments. Will overwrite an initial value defined for the
  ArgumentType."
* 660.1-G-2: not addressed for arguments; 4.3.3.4, "initialValue
  Attribute", p. 4-125, for a parameter: "it will override any initialValue
  in the ParameterType".
* 660.0-B-2: as XTCE 1.2, p. 25; otherwise through Annex A, the XTCE 1.2
  schema.

tcs-xtce's reading: `undefined 37 in the manual
<tcs-xtce.html#reading-undefined-37>`__.

Why no option for an assignment against a base's ``initialValue``: the
schema has an ``ArgumentAssignment`` restrict "otherwise general
arguments" to specific values (lines 1343 and 1348), and the Element
Description has the values "set during the inheritance process"
(4.4.5.2.3.3, p. 4-163), so the assignment fixes the value and the
``initialValue`` is only where it starts.

.. _undefined 153:

Undefined 153: When the alarm of a command parameter's value is checked
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``CommandMetaData`` has a ``ParameterTypeSet`` and a ``ParameterSet``
of its own, and the parameter types in it may have alarms, as telemetry
types do. A telemetry parameter's value arrives in a packet, and its
alarm is checked when the packet is decoded. A command parameter's value
usually doesn't arrive that way: a meta-command's ``ParameterToSet``
gives it a new value once the command reaches a stage of verification,
and a ground system sets it itself when it fills a command's
``ParameterRefEntry`` to send. Nothing in XTCE says whether the alarm of
a value set in either of these ways is checked, when, or on which
samples a change range or ``minViolations`` counts.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.3, "CommandMetaData",
  p. 12, lists its ``ParameterTypeSet`` and ``ParameterSet``, and
  6.1.3.2.9, "ParameterToSetList", p. 15, says when a parameter to set is
  given its value but not what follows.
* XTCE 1.3 schema: not addressed; ``CommandMetaDataType`` (line 182),
  ``ParameterToSetType`` (line 2253) and ``ParameterToSetListType`` (line
  2280).
* XTCE 1.2 specification: as XTCE 1.3, 6.1.3, p. 12, and 6.1.3.2.9,
  p. 15.
* XTCE 1.2 schema: not addressed; ``CommandMetaDataType`` (line 145),
  ``ParameterToSetType`` (line 2189), ``ParameterToSetListType`` (line
  2216).
* XTCE 1.1 specification: not addressed; 7.1.3, "CommandMetaData",
  p. 13, and 7.1.3.2.8, "ParameterToSetList", p. 16.
* XTCE 1.1 schema: not addressed; ``CommandMetaDataType`` (line 120),
  ``MetaCommandType``'s ``ParameterToSetList`` (line 1179),
  ``ParameterToSetType`` (line 1381).
* 660.1-G-2: 4.4.2.1, pp. 4-159 and 4-160, says that command parameter
  types may have alarms, and 4.4.2.3, "Alarms", p. 4-160, that the alarm
  elements are those of telemetry; 4.4.5.3.7, "ParameterToSetList
  Element", p. 4-178, says when the value is set. None says when such an
  alarm is checked.
* For a ``CustomAlarm`` alone the schema settles it: it "Will trigger on
  changes to the containing Parameter" (XTCE 1.3 schema, line 5813; 1.2,
  line 5434), and a ``ParameterToSet`` (line 2253) or the program packing
  the value changes it, so its alarm is checked on a value set.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 153 in the manual
<tcs-xtce.html#reading-undefined-153>`__.

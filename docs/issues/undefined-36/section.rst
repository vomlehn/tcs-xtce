.. _undefined 36:

Undefined 36: How a received command is recognised
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

XTCE describes building commands, not telling which ``MetaCommand`` a
received packet is. The commands are an unordered collection, and the
Element Description calls a command's restriction criteria "assertions",
whose values the system works out, rather than tests.

Locations:

* XTCE 1.3 specification: 5, "Symbols (and abbreviated terms)", p. 3: "a
  MetaCommandSet is an unordered collection of command descriptions";
  6.1.3.2, "MetaCommandSet", p. 14: "an unordered collection of
  MetaCommands"; 6.1.3.2.3, "CommandContainer", p. 15: RestrictionCriteria
  "constrain the values of one or more entries from the parent Container".
* XTCE 1.3 schema: ``MetaCommandSetType`` (lines 1990 and 1992): "an
  unordered collection of command definitions"; ``CommandContainerType``'s
  ``BaseContainer`` (line 1881), a ``BaseContainerType`` whose
  ``RestrictionCriteria`` (lines 447 and 449) "must evaluate to true in order
  for this container to be an extension of the parent container".
* XTCE 1.2 specification: the same text, 5, p. 2; 6.1.3.2, p. 14; 6.1.3.2.3,
  p. 15.
* XTCE 1.2 schema: the same, ``MetaCommandSetType`` (lines 1926 and 1928),
  ``CommandContainerType``'s ``BaseContainer`` (line 1822) and
  ``BaseContainerType``'s ``RestrictionCriteria`` (line 410).
* XTCE 1.1 specification: the same text, 5, p. 3; 7.1.3.2, "MetaCommandSet",
  p. 15; 7.1.3.2.3, "CommandContainer", p. 16; Annex A.2, "Schema Text",
  p. 44: ``CommandContainerType``, "The Key = Command Op Code".
* XTCE 1.1 schema: ``MetaCommandSet`` (lines 136 and 138): "A set of
  Command Definitions"; ``CommandContainerType`` (lines 1275 and 1277): "The
  Key = Command Op Code"; its ``BaseContainer/RestrictionCriteria`` (line
  1286).
* 660.1-G-2: 4.4.5.2.4.8, "RestrictionCriteria Element", p. 4-168: "In
  CommandMetaData, RestrictionCriteria are assertions"; 5.4.2.3.2, note 3,
  p. 5-14, for telemetry: "If possible, the expressions only use the
  operator '=='".
* 660.0-B-2: as XTCE 1.2, pp. 12, 24 and 25.

tcs-xtce's reading: `undefined 36 in the manual
<tcs-xtce.html#reading-undefined-36>`__.

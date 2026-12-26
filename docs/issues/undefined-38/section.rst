.. _undefined 38:

Undefined 38: Criteria other than ``==`` on a command
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description has the system work out from a command's
restriction criteria the values that make them true. An ``==`` with a
constant gives one value; for ``<``, ``!=`` or ``ORedConditions`` no one
value does, and nothing says what is sent.

Locations:

* XTCE 1.3 specification: 6.1.3.2.3, "CommandContainer", p. 15: "the
  function of RestrictionCriteria is to constrain the values of one or more
  entries from the parent Container", without saying how a value is chosen.
* XTCE 1.3 schema: ``CommandContainerType``'s ``BaseContainer`` (line 1881):
  "this references the CommandContainer from the BaseMetaCommand"; a
  ``BaseContainerType``, whose ``RestrictionCriteria`` (lines 447 and 449)
  are conditions "that must evaluate to true".
* XTCE 1.2 specification: the same text, 6.1.3.2.3, p. 15.
* XTCE 1.2 schema: the same, ``CommandContainerType``'s ``BaseContainer``
  (line 1822) and ``BaseContainerType``'s ``RestrictionCriteria`` (line
  410).
* XTCE 1.1 specification: the same text, 7.1.3.2.3, "CommandContainer",
  p. 16; Annex A.2, "Schema Text", p. 44: RestrictionCriteria "lists
  conditions that must be true for this Container to be 'this' subContainer
  type".
* XTCE 1.1 schema: ``CommandContainerType``'s
  ``BaseContainer/RestrictionCriteria`` (lines 1286 and 1288), the same.
* 660.1-G-2: 4.4.5.2.4.8, "RestrictionCriteria Element", p. 4-168: "The
  system processes the expressions to determine which values will make the
  expressions true."
* 660.0-B-2: as XTCE 1.2, p. 25.

tcs-xtce's reading: `undefined 38 in the manual
<tcs-xtce.html#reading-undefined-38>`__.

.. _incomplete 27:

Incomplete 27: Whether a base meta-command's significance adds to its own
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The specification says a derived meta-command inherits its base's
significance: "MetaCommands will also inherit any Significance defined in
the Base MetaCommand", the "also" read as besides the other things it
inherits. It doesn't say what becomes of the base's where the derived
meta-command gives its own ``DefaultSignificance`` or
``ContextSignificanceList``: whether its own replaces the base's or both
hold, and in what order the contexts come. The schema says of
``DefaultSignificance`` only that "The level is inherited from the Base
MetaCommand", and nothing of how the list is inherited. The Element
Description's Table 4-20 settles both: a derived meta-command's
``DefaultSignificance`` "will override parent's content if present;
otherwise, child gets parent's content", and its
``ContextSignificanceList`` is "prefixed to parent's content". This point
was `contradictory 74`_, when the "also" was read as meaning that a base's
significance holds in addition to the derived meta-command's own.

Locations:

* XTCE 1.3 specification: 6.1.3.2.5, "DefaultSignificance and
  ContextSignificanceList", p. 15, as quoted.
* XTCE 1.3 schema: ``MetaCommandType``'s ``DefaultSignificance`` (lines
  2069 and 2071), as quoted, and ``ContextSignificanceList`` (lines 2074
  and 2076).
* XTCE 1.2 specification: as XTCE 1.3, 6.1.3.2.5, p. 15.
* XTCE 1.2 schema: the same, lines 2005 and 2007, and 2010 and 2012.
* XTCE 1.1 specification: "DefaultSignificance and
  ContextSignificanceList", p. 16, the same.
* XTCE 1.1 schema: the same, lines 1042 and 1044, and 1047 and 1049.
* 660.1-G-2: 4.4.5.2.3.4, Table 4-20, "MetaCommand Inheritance Rules",
  p. 4-164, as quoted.
* 660.0-B-2: as XTCE 1.2, p. 25.

tcs-xtce's reading: `incomplete 27 in the manual
<tcs-xtce.html#reading-incomplete-27>`__.

Why no option: the specification and the schemas leave the point open, and
the Element Description's Table 4-20 settles it, so tcs-xtce follows it
(`where the Element Description settles a point
<tcs-xtce.html#where-the-element-description-settles-a-point>`__).

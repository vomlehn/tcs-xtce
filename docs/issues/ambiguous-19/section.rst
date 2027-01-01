.. _ambiguous 19:

Ambiguous 19: Whether a block and a meta-command may share a name
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The XTCE 1.2 and 1.3 schemas make the names of a SpaceSystem's
``MetaCommand``\ s unique, and those of its ``BlockMetaCommand``\ s,
with a key each, so a ``MetaCommand`` and a ``BlockMetaCommand`` may
share a name. But the annotation of ``MetaCommandSetType`` says
"Duplicates are invalid based on the name attribute of MetaCommand and
BlockMetaCommand", which may mean one set of names for both, and the
XTCE 1.1 schema's single key covers every element of the
``MetaCommandSet``. A step's ``metaCommandRef`` then may find either.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``metaCommandNameKey`` (line 53) and
  ``blockMetaCommandNameKey`` (line 99); ``MetaCommandSetType`` (lines
  1990 and 1992): "Duplicates are invalid based on the name attribute of
  MetaCommand and BlockMetaCommand."
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 53, 99, 1926 and 1928.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``metaCommandNameKey`` (line 54), whose selector (line
  58) is ``xtce:MetaCommandData/MetaCommandSet/*``.
* 660.1-G-2: not addressed; 3.3.2, "SHARED NameReference NAMESPACES",
  p. 3-2, lists neither.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 19 in the manual
<tcs-xtce.html#reading-ambiguous-19>`__.

Why no option: only schema validation and the appinfo rules make a
document invalid (XTCE 1.3, 6.3, p. 16); the two keys keep the names apart,
and the annotation is documentation, so a shared name is valid.

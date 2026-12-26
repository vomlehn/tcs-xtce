.. _ambiguous 110:

Ambiguous 110: Whether a ``BlockMetaCommand`` is one packet or one per step
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``BlockMetaCommand`` groups meta-commands into an ordered list of
steps, each with its argument values. The schema calls it "an ordered
grouping of MetaCommands" and a command "that includes more than one
atomic MetaCommand definition"; the Element Description says "Often,
block commands are sent as one unit." Neither says whether that unit is
one packet joining every step's packet, or the steps' own packets sent
one after another: a block of two steps is two packets under one
reading and one packet under the other.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``BlockMetaCommandType`` (line 1780), its
  annotation (line 1782); ``MetaCommandSetType``'s ``BlockMetaCommand``
  (line 2009), its annotation (line 2011); ``MetaCommandStepListType``
  (line 2016).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``BlockMetaCommandType`` (line 1721) and
  ``MetaCommandStepListType`` (line 1952).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``BlockMetaCommand`` (line 156): "simply a list of
  individual MetaCommands".
* 660.1-G-2: 4.4.5.4.3, "BlockMetaCommand Element", p. 4-180, as
  quoted, with an example block.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 110 in the manual
<tcs-xtce.html#reading-ambiguous-110>`__.

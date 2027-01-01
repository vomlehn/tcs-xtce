.. _undefined 60:

Undefined 60: What a block's step may name, and the values it needs
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``BlockMetaCommand``'s steps each name a meta-command to send, and the
schema says the block "contains argument values fully specified", but
not where a value may come from: the step only, or also the
meta-command's ``ArgumentAssignment``\ s and its arguments'
``initialValue``\ s. Nor does it say whether a step may give a value
that an ``ArgumentAssignment`` already fixes, or name an abstract
meta-command, which is "not instantiated", or another
``BlockMetaCommand``, though its type is a reference to a meta-command.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``BlockMetaCommandType`` (lines 1780 and 1782):
  "Describe an ordered grouping of MetaCommands into a list, duplicates
  are valid. The block contains argument values fully specified.";
  ``MetaCommandStepListType`` (lines 2016 and 2018): "each step is a
  MetaCommand with associated arguments"; ``MetaCommandStepType`` (line
  2028); ``MetaCommandType``'s ``abstract`` attribute: "Abstract
  MetaCommand definitions that are not instantiated".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 1721, 1952 and 1964.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``BlockMetaCommand`` (line 156): "simply a list of
  individual MetaCommands"; ``MetaCommandStep`` (line 167).
* 660.1-G-2: 4.4.5.4.3, "BlockMetaCommand Element", p. 4-180: "the
  argument list and the necessary argument values may be specified as
  well".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 60 in the manual
<tcs-xtce.html#reading-undefined-60>`__.

Why no option for a step naming an abstract meta-command: abstract
meta-commands "are not instantiated, rather only used as bases to
inherit from" (``MetaCommandType``, line 2102), and a step is a command
to send (line 2023), so the step is an issue in the document.

Differences between XTCE versions that bear on it: `1213-091
<xtce-version-differences.html#v1213-091>`__.

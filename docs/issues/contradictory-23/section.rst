.. _contradictory 23:

Contradictory 23: Referring to a meta-command's ``CommandContainer``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema calls a meta-command's ``CommandContainer`` private: other
containers can't see it and it "cannot be used in an entry list", except
through ``BaseMetaCommand``. The Element Description calls a
``ContainerRefEntry`` to one only "probably bad form", not invalid, and
says it is legal to extend one through a ``NameReference``. So it is open
whether another container may include or extend a meta-command's
container. A telemetry container that does would hold argument entries,
and telemetry has no arguments for them to be the values of; a
meta-command's container that extends another meta-command's without a
``BaseMetaCommand`` is `undefined 73`_.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.3.2.3, "CommandContainer",
  p. 15, says only "Each MetaCommand may have one CommandContainer".
* XTCE 1.3 schema: ``MetaCommandType`` (line 2037), its annotation
  (line 2039): "A MetaCommand's CommandContainer is private except as
  referred to in BaseMetaCommand (they are not visible to other
  containers and cannot be used in an entry list)".
* XTCE 1.2 specification: not addressed; 6.1.3.2.3, "CommandContainer",
  p. 15, as in 1.3.
* XTCE 1.2 schema: the same annotation, ``MetaCommandType`` (lines 1973
  and 1975).
* XTCE 1.1 specification: not addressed; 7.1.3.2.3, "CommandContainer",
  p. 16, as in 1.3.
* XTCE 1.1 schema: not addressed; ``MetaCommandType`` (line 946) and its
  ``CommandContainer`` (line 1006) say only "Tells how to package this
  command" (line 1008).
* 660.1-G-2: 4.4.5.2.4.3, "ContainerRefEntry Element", p. 4-166: "It is
  probably bad form to refer to another MetaCommand/CommandContainer here";
  4.4.6.2, "CommandContainerSet Inheritance Rules", p. 4-181: "It is legal
  to use NameReference to extend either a TelemetryMetaData/ContainerSet
  container or a MetaCommand/CommandContainer Container"; 4.4.1, "General",
  p. 4-159: "MetaCommands have their own local CommandContainer". Also
  4.4.5.2.4.1, p. 4-165: a meta-command's container "is a ContainerRefEntry
  in the EntryList".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 23 in the manual
<tcs-xtce.html#reading-contradictory-23>`__.

Why no option: the schema's annotation makes a meta-command's
``CommandContainer`` private but for a meta-command that names it
through ``BaseMetaCommand`` (XTCE 1.3 schema, line 2039), and the
Element Description's "legal" extension is read as that one use; a
reference from anywhere else names nothing XTCE lets it name, and is
refused, though the document isn't invalid.

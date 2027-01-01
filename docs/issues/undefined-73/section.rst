.. _undefined 73:

Undefined 73: Another meta-command's ``CommandContainer`` extended
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description lets a meta-command's ``CommandContainer``
extend another meta-command's, and requires it when the meta-command
extends that one through ``BaseMetaCommand``. Without a
``BaseMetaCommand``, the extended container's ``ArgumentRefEntry``
elements name arguments of a meta-command that isn't being sent, and
nothing says whether they are the extending meta-command's arguments of
the same names, the other meta-command's, or not allowed.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.3.2.3, "CommandContainer",
  p. 15, says only "Each MetaCommand may have one CommandContainer".
* XTCE 1.3 schema: ``CommandContainerType``'s ``BaseContainer`` (line
  1881), annotation (line 1883): "When a MetaCommand inherits/extends
  another MetaCommand, this references the CommandContainer from the
  BaseMetaCommand", with nothing on a meta-command that doesn't;
  ``ArgumentArgumentRefEntryType``'s ``argumentRef`` (line 265),
  unannotated.
* XTCE 1.2 specification: not addressed, as in 1.3.
* XTCE 1.2 schema: the same, ``CommandContainerType`` (line 1810), its
  ``BaseContainer`` (line 1822).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: not addressed; ``CommandContainerType`` (line 1275),
  its ``BaseContainer`` (line 1283), unannotated but for its
  ``RestrictionCriteria``.
* 660.1-G-2: 4.4.5.2.4.1, "General", p. 4-165: "A
  MetaCommand/CommandContainer can extend another
  MetaCommand/CommandContainer, CommandContainerSet, or ContainerSet
  container. When a MetaCommand extends another MetaCommand, it is
  required by the XTCE syntax to specify
  MetaCommand/CommandContainer/BaseContainer to the other
  MetaCommand/CommandContainer."; 4.4.5.2.3.4, "MetaCommand
  Inheritance", p. 4-164: "Its CommandContainer is only inherited if the
  BaseContainer is explicitly set between the child and parent"; neither
  says whose arguments the other container's entries are when no
  ``BaseMetaCommand`` is set.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 73 in the manual
<tcs-xtce.html#reading-undefined-73>`__.

Why no option: a meta-command's ``CommandContainer`` is private but for
a meta-command that names it through ``BaseMetaCommand`` (XTCE 1.3
schema, line 2039), so no meta-command without one may extend another's
container, and whose arguments it would hold doesn't arise.

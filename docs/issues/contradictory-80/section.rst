.. _contradictory 80:

Contradictory 80: A ``CommandContainer`` extending another than its ``BaseMetaCommand``'s
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A meta-command with a ``BaseMetaCommand`` may have a ``CommandContainer``
whose ``BaseContainer`` names a container other than its
``BaseMetaCommand``'s ``CommandContainer``: another meta-command's, or one
of a ``CommandContainerSet`` or of telemetry. The documents say two
things of it:

* It may: the ``BaseContainer``'s type takes any container's name, and
  the Green Book says a ``CommandContainer`` can extend any of them.
* It may not: the ``BaseContainer``'s annotation, and the Green Book in
  the same paragraph, say that the ``BaseContainer`` of a meta-command
  that extends another names that meta-command's ``CommandContainer``,
  and the Green Book's inheritance rules inherit the
  ``BaseMetaCommand``'s container only through such a ``BaseContainer``.

Where it may, nothing says whether the ``BaseMetaCommand``'s container is
then included too, and where, or only the container named.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.3.2.1, "BaseMetaCommand",
  p. 14: "Arguments of the BaseMetaCommand are inherited by this
  MetaCommand", nothing on its container; 6.1.3.2.3, "CommandContainer",
  p. 15: "CommandContainers may also be constructed using inheritance".
* XTCE 1.3 schema: it may: ``CommandContainerType`` (line 1869), its
  ``BaseContainer`` of ``BaseContainerType`` (line 442), whose
  ``containerRef`` takes any container's name. It may not: that
  ``BaseContainer``'s annotation (line 1883): "When a MetaCommand
  inherits/extends another MetaCommand, this references the
  CommandContainer from the BaseMetaCommand". It may not, for another
  meta-command's container: ``MetaCommandType``'s annotation (line
  2039): "A MetaCommand's CommandContainer is private except as
  referred to in BaseMetaCommand".
* XTCE 1.2 specification: not addressed, as in 1.3.
* XTCE 1.2 schema: the same, ``CommandContainerType`` (line 1810), its
  ``BaseContainer`` of ``BaseContainerType`` (line 405), and the
  annotation (line 1824).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: not addressed; ``CommandContainerType`` (line 1275),
  its ``BaseContainer`` (line 1283), unannotated but for its
  ``RestrictionCriteria``.
* 660.1-G-2: it may: 4.4.5.2.4.1, "General", p. 4-165: "A
  MetaCommand/CommandContainer can extend another
  MetaCommand/CommandContainer, CommandContainerSet, or ContainerSet
  container." It may not: the same paragraph: "When a MetaCommand
  extends another MetaCommand, it is required by the XTCE syntax to
  specify MetaCommand/CommandContainer/BaseContainer to the other
  MetaCommand/CommandContainer"; 4.4.5.2.3.4, "MetaCommand Inheritance",
  p. 4-164, rule c): "Its CommandContainer is only inherited if the
  BaseContainer is explicitly set between the child and parent", and
  its Table 4-20, "MetaCommand Inheritance Rules", for
  ``CommandContainer``: "inherited like other containers if
  CommandContainer/BaseContainer set. Otherwise, it is not inherited".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

Another meta-command's container is settled: the schema makes it private
to the meta-commands that name it as their ``BaseMetaCommand``, and the
schema is XTCE's normative part (XTCE 1.3, clause 2, p. 1, and 6.3, p.
16), so the Element Description's general "can extend another
MetaCommand/CommandContainer" doesn't reach it. A container of a
``CommandContainerSet`` or of telemetry stays open.

tcs-xtce's reading: `contradictory 80 in the manual
<tcs-xtce.html#reading-contradictory-80>`__.

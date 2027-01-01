.. _contradictory 25:

Contradictory 25: Inheriting a ``CommandContainer``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema says a ``CommandContainer``'s ``BaseContainer`` references the
base meta-command's container when one meta-command extends another. The
Element Description says a meta-command inherits its base's
``CommandContainer`` only if that ``BaseContainer`` is set, and otherwise
not at all; yet its own ``PowerON`` example, a meta-command with a
``BaseMetaCommand`` and no ``CommandContainer``, is plainly meant to be the
narrowed ``Power`` command. It is open whether a meta-command without a
``CommandContainer`` has its base's, and whether a ``CommandContainer``
without a ``BaseContainer`` extends the base's.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.3.2.1, "BaseMetaCommand",
  p. 14, says only that arguments are inherited, and 6.1.3.2.3,
  "CommandContainer", p. 15: "CommandContainers may also be constructed
  using inheritance".
* XTCE 1.3 schema: ``CommandContainerType`` (line 1869), its
  ``BaseContainer`` (line 1881), annotation (line 1883): "When a
  MetaCommand inherits/extends another MetaCommand, this references the
  CommandContainer from the BaseMetaCommand."
* XTCE 1.2 specification: not addressed; 6.1.3.2.1 and 6.1.3.2.3, pp. 14
  and 15, as in 1.3.
* XTCE 1.2 schema: the same annotation, ``CommandContainerType``'s
  ``BaseContainer`` (lines 1810, 1822 and 1824).
* XTCE 1.1 specification: not addressed; 7.1.3.2.1 and 7.1.3.2.3, pp. 15
  and 16, as in 1.3.
* XTCE 1.1 schema: not addressed; ``CommandContainerType``'s
  ``BaseContainer`` (lines 1275 and 1283) has no annotation.
* 660.1-G-2: 4.4.5.2.3.4, "MetaCommand Inheritance", p. 4-164: "Its
  CommandContainer is only inherited if the BaseContainer is explicitly set
  between the child and parent"; Table 4-20, "MetaCommand Inheritance
  Rules", p. 4-164, row ``CommandContainer``: "Otherwise, it is not
  inherited"; 5.6.2, "MetaCommand/CommandContainer Inheritance", p. 5-20:
  the ``BaseContainer`` "must be supplied in order for the child command to
  inherit the EntryList of the parent"; against these, the ``PowerON``
  example of 4.4.5.2.3.3, "ArgumentAssignmentList Element", p. 4-163, which
  has no ``CommandContainer``. Also 4.4.5.2.4.1, p. 4-165: "it is required
  by the XTCE syntax to specify MetaCommand/CommandContainer/BaseContainer",
  which the schema gives ``minOccurs="0"`` (XTCE 1.3 line 1881, XTCE 1.2
  line 1822); 4.4.5.2.4.6, p. 4-167: "It should not be included otherwise".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

Settled for a ``CommandContainer`` without a ``BaseContainer``: the
Element Description's rule, that the container is inherited only where
the ``BaseContainer`` is set, holds, and its sentence that the XTCE
syntax requires the ``BaseContainer`` (4.4.5.2.4.1, p. 4-165) conflicts
with the schema's ``minOccurs="0"`` (XTCE 1.3 schema, line 1881), the
schema being XTCE's normative part (XTCE 1.3, clause 2, p. 1, and 6.3,
p. 16).

tcs-xtce's reading: `contradictory 25 in the manual
<tcs-xtce.html#reading-contradictory-25>`__.

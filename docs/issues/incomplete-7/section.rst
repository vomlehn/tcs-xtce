.. _incomplete 7:

Incomplete 7: Encoding a container whose ``RestrictionCriteria`` fixes values
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A derived container's ``RestrictionCriteria``, such as an APID compared
with ``==``, say which packets are that container when decoding. The
Element Description says what they mean when a command is encoded: they
are assertions, and the system finds the values that make them true.
That settles the point for criteria in ``CommandMetaData``. Nothing says
the same of a telemetry container that is encoded, nor whether a value
the program gives that differs from the one fixed is refused or
replaced, nor whether the program must give each such value.

Locations:

* XTCE 1.3 specification: 6.1.2.3.1, "BaseContainer", p. 9: the
  criteria identify a container from its base ("a constraint to identify
  a SequenceContainer subtype"); 6.1.3.2.3, "CommandContainer", p. 15:
  as for sequence containers, they "constrain the values of one or more
  entries from the parent Container". Neither says how a container is
  encoded.
* XTCE 1.3 schema: ``BaseContainerType``'s ``RestrictionCriteria`` (line
  447), its annotation (line 449): "the conditions that must evaluate to
  true in order for this container to be an extension of the parent
  container".
* XTCE 1.2 specification: as XTCE 1.3, 6.1.2.3.1, p. 9, and 6.1.3.2.3,
  p. 15.
* XTCE 1.2 schema: the same, ``BaseContainerType``'s
  ``RestrictionCriteria`` (lines 410 and 412).
* XTCE 1.1 specification: the same, 7.1.2.3.1, "BaseContainer", p. 10,
  and 7.1.3.2.3, "CommandContainer", p. 16.
* XTCE 1.1 schema: the ``RestrictionCriteria`` of a ``BaseContainer``
  (lines 332 and 334, and 1286 and 1288): conditions that "must be true
  for this Container to be 'this' subContainer type".
* 660.1-G-2: 4.4.5.2.4.8, "RestrictionCriteria Element", p. 4-168: "In
  CommandMetaData, RestrictionCriteria are assertions. The system
  processes the expressions to determine which values will make the
  expressions true." Nothing of telemetry, or of a value given.
* 660.0-B-2: as XTCE 1.2, and through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `incomplete 7 in the manual
<tcs-xtce.html#reading-incomplete-7>`__. For a ``RestrictionCriteria`` in
``CommandMetaData`` the encoder sets each fixed value not given, with no
option: the specification and the schemas leave it open, and the Element
Description settles it for commands, as quoted, so tcs-xtce follows it
(`where the Element Description settles a point
<tcs-xtce.html#where-the-element-description-settles-a-point>`__). For a
telemetry container's, ``--resolve-open restriction-encode`` reads it, with
the resolutions ``reject`` (encoding is refused where a value a
``RestrictionCriteria``, its own or a base's, fixes isn't given), the
default, ``fill-missing`` (the encoder sets each fixed value not given, and
refuses one given that differs, as tcs-xtce 0 did) and ``must-give`` (every
fixed value must be given, and one that differs is refused).

38. .. _reading-undefined-38:

    **Criteria other than** ``==`` **on a command** (`undefined 38`_).
    tcs-xtce: an ``==`` comparison with a constant that a
    ``RestrictionCriteria`` in commanding ANDs fixes the value, whether its
    ``BaseContainer`` is a base meta-command's container or a
    ``CommandContainerSet`` or telemetry container that a command extends
    or includes; other criteria leave the value a field, which decoding and
    encoding check, a reading of tcs-xtce's own: the Element Description
    (4.4.5.2.4.8, p. 4-168) has the system work out values that make the
    criteria true, which for anything but an ``==`` with a constant is no
    one value. The readings differ on any other criterion: another
    operator, an ``==`` on a member or element, on a raw value or with
    another value, ``ORedConditions``, a ``BooleanExpression`` or a
    ``CustomAlgorithm``; one on a checksum field is read as
    ``check-criteria`` says.

    By default tcs-xtce refuses a document that relies on this point as
    unsupported (``--resolve-open command-criteria:reject``); the reading
    above is ``command-criteria:checked``, which
    ``command-criteria:tcsxtce-0`` and ``all:tcsxtce-0`` give too.

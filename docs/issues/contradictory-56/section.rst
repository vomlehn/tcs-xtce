.. _contradictory 56:

Contradictory 56: A parameter without a ``dataSource``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description says that without ``dataSource`` "the default
interpretation ... is that the Parameter is telemetered", and that "a
parameter is considered telemetered unless it is a session variable".
The XTCE 1.2 and 1.3 schemas give ``dataSource`` no default, and say
instead that "A parameter may be local, in which case its parameter type
would have no data encodings". The two also define "constant"
differently: the Element Description "an unchanging telemetered value",
the schema a value "used as a constant in the system (e.g. a vehicle
id)", apart from one that "will have values in telemetry".

Locations:

* XTCE 1.3 specification: not addressed; 6.1.2.2, "ParameterSet", p. 8,
  says nothing of data sources.
* XTCE 1.3 schema: ``ParameterType`` (line 1086), its annotation (line
  1088); ``dataSource`` (line 1070), without a default;
  ``TelemetryDataSourceType`` (line 1261), its annotation (line 1263).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``ParameterType`` (lines 1049 and 1051),
  ``dataSource`` (line 1033), ``TelemetryDataSourceType`` (lines 1224
  and 1226).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``dataSource`` (lines 635 and 637), the same
  "constant" and no default; nothing on local parameters, so only the
  meaning of "constant" conflicts.
* 660.1-G-2: 4.3.3.1, "General", p. 4-122, and 4.3.3.6, "dataSource
  Attribute", p. 4-127, as quoted.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 56 in the manual
<tcs-xtce.html#reading-contradictory-56>`__.

Why no option: tcs-xtce follows the Element Description, which defines
both points: a parameter without a ``dataSource`` is telemetered, and a
``constant`` one is an unchanging telemetered value, so a container may
place either, where one whose ``dataSource`` is ``derived``, ``local`` or
``ground`` is `undefined 170`_'s. A parameter in a packet needs an
encoding whatever its source (`incomplete 3`_).

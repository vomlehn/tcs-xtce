.. _contradictory 62:

Contradictory 62: ``SystemName`` on an argument
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description says of ``SystemName`` "Parameters, Arguments,
and MetaCommands all have this element". No schema gives an argument
one: only ``ParameterProperties`` and ``MetaCommand`` have it, so an
argument with a ``SystemName`` is invalid.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``SystemName`` only in ``ParameterPropertiesType``
  (line 1049) and ``MetaCommandType`` (line 2049); ``ArgumentType``
  (line 1678) has none.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 1012 and 1985; ``ArgumentType`` (line
  1619).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: the same, lines 599 and 975; ``Argument`` (line 986).
* 660.1-G-2: 4.3.3.9, "SystemName Element", p. 4-128.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 62 in the manual
<tcs-xtce.html#reading-contradictory-62>`__.

Why no option: a document must validate with the schema (XTCE 1.3, 6.3, p. 16),
which gives ``SystemName`` only to ``ParameterProperties`` and ``MetaCommand``
(XTCE 1.3 schema, lines 1049 and 2049), so an argument with one is invalid, with
nothing to read.

Differences between XTCE versions that bear on it: `1112-534
<xtce-version-differences.html#v1112-534>`__.

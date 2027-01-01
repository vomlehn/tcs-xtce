.. _contradictory 32:

Contradictory 32: What a name may hold
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The specification's text ("Note on Names") allows only digits, the
letters a-z, underscores, hyphens and backslashes in a name, reserving
``/``, ``.``, ``[``, ``]`` and ``:``; the 1.2 and 1.3 schemas' ``NameType``
allows every character but those and whitespace. The XTCE 1.1 schema
allows letters, digits, ``_`` and ``-`` only, and no backslash.

Locations:

* XTCE 1.3 specification: 6.1, "The Root Object - The SpaceSystem", "Note
  on Names", p. 5: names "may only contain numeric, a-z letters,
  underscores, hyphens, or backslashes".
* XTCE 1.3 schema: ``NameType`` (line 5320), its annotation (line 5322):
  "all characters are allowed except '.', '[', ']', ':', '/', and
  whitespace"; its pattern (line 5325), ``[^.\[\]:/ \t]+``.
* XTCE 1.2 specification: the same, 6.1, "Note on Names", p. 5.
* XTCE 1.2 schema: ``NameType`` (line 4989), its annotation (line 4991)
  worded differently, "all characters are allowed except '.', '[', ']',
  ':',  ' ', and '/'", and its pattern (line 4994), ``[^./:\[\] ]+``.
* XTCE 1.1 specification: the same, 7.1, "The Root Object - The
  SpaceSystem", "Note - on Names", p. 5.
* XTCE 1.1 schema: ``NameType`` (line 2741), its annotation (line 2743):
  "Only letters, digits, '_', ' ' and "-" are allowed", and its pattern
  (line 2746), ``[a-zA-Z0-9_\-]*``, which allows neither the space nor a
  backslash.
* 660.1-G-2: 3.3.3.1, "General", p. 3-3: "'NameType' is a restricted
  string with the pattern of '[^./:\[\] ]+'", the 1.2 pattern.
* 660.0-B-2: as XTCE 1.2, p. 15.

* XTCE 1.3 specification: clause 2, "Conformance", p. 1, and 6.3, "The
  Schema", p. 16: the schema is normative, and a document that complies
  with it and its ``appinfo`` rules is compliant.

Why no option: the schema's pattern is the normative rule for names
(XTCE 1.3, clause 2 and 6.3), and the Note on Names is no validity rule,
so a name the pattern allows is compliant.

tcs-xtce's reading: `contradictory 32 in the manual
<tcs-xtce.html#reading-contradictory-32>`__.

Differences between XTCE versions that bear on it: `1213-001
<xtce-version-differences.html#v1213-001>`__.

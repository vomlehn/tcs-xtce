.. _contradictory 91:

Contradictory 91: Whether a significance must be confirmed before sending
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description says a ``DefaultSignificance`` gives a
significance level "that must be confirmed before the command is sent".
The specification says some command and control systems "may require"
a user to confirm, before they send them, commands with certain levels,
and the schemas' annotation of ``DefaultSignificance`` says the same:
confirming is the system's choice, and may depend on the level. Under
the Element Description every command with a default significance must
be confirmed, whatever its ``consequenceLevel``, ``normal`` too; under
the specification none must be unless the system requires it. A
``ContextSignificance`` stands in for the default while its context
holds, and neither says whether the Element Description's rule covers
it.

Locations:

* XTCE 1.3 specification: 6.1.3.2.5, "DefaultSignificance and
  ContextSignificanceList", p. 15, as quoted.
* XTCE 1.3 schema: ``MetaCommandType``'s ``DefaultSignificance`` (line
  2069), its annotation (line 2071), the same "may require";
  ``ContextSignificanceList`` (line 2074); ``SignificanceType`` (line
  2116), which says nothing of confirming.
* XTCE 1.2 specification: the same, 6.1.3.2.5, p. 15.
* XTCE 1.2 schema: the same, lines 2005, 2010 and 2052.
* XTCE 1.1 specification: the same words, under 7.1.3.2.4, p. 16.
* XTCE 1.1 schema: the same annotation, of ``DefaultSignificance``
  (lines 1042 and 1044); ``SignificanceType`` (line 1398).
* 660.1-G-2: 4.4.5.3.1, "General", p. 4-170, and 4.4.5.3.3.1,
  "General", p. 4-171, as quoted; 4.4.5.3.4, "ContextSignificanceList
  Element", p. 4-172, which says nothing of confirming.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 91 in the manual
<tcs-xtce.html#reading-contradictory-91>`__.

Why no option: the specification and the schema's annotations make
confirming the commanding system's choice, for the levels it chooses
(XTCE 1.3 specification, 6.1.3.2.5, p. 15; XTCE 1.3 schema, lines 2071
and 2076); only the informative Element Description makes it a rule,
and where it contradicts the normative text, the normative text is
followed.

.. _undefined 132:

Undefined 132: An enumeration alarm that names a label its type doesn't have
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An ``EnumerationAlarm`` names the ``enumerationValue`` it gives an alarm level
to, and a type's ``Enumeration`` elements give each label its value. Nothing
says what an ``EnumerationAlarm`` does when its label is one the enumerated type
doesn't list. The alarm could be refused as naming something that isn't there,
or accepted and never match, as no value of the type carries the label.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``EnumerationAlarmLevelType`` (line 6037) and its
  ``EnumerationAlarm`` element (line 6054), whose label is a string with no tie
  to the type's labels.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 5619 and 5636.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: the same, the ``EnumerationAlarm`` element (line 3068).
* 660.1-G-2: 4.3.2.3.5, "EnumerationAlarmList--EnumerationAlarm", and
  4.3.2.4.3.11, "EnumerationAlarm Element", p. 4-79, whose examples name labels
  the types have.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: none yet. Planned, and not yet implemented, is
``--resolve-open enum-alarm-label``. See `Not implemented in the manual
<tcs-xtce.html#planned-undefined-132>`__.

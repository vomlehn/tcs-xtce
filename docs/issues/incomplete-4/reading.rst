4. .. _reading-incomplete-4:

   **How long a day, a month and a year are** (`incomplete 4`_). Under
   ``--resolve-open calendar-units:mean``, tcs-xtce 0's reading, a day is
   86,400 seconds, the Gregorian calendar's day, which has no leap
   seconds; a month is the Gregorian calendar's mean month, 2,629,746
   seconds; and a year its mean year, 365.2425 days, 31,556,952 seconds,
   wherever they are: a time type's ``Encoding`` ``units``, the
   ``timeUnits`` of a time type's ``StaticAlarmRanges`` and
   ``ChangePerSecondAlarmRanges``, and the years, months and days of an
   ``xs:duration`` that gives a relative time's value (an
   ``initialValue``, or a value a comparison or an assignment gives).
   Leap seconds and leap days are left out of them.

   By default tcs-xtce refuses as unsupported each of those in days,
   months or years (``--resolve-open calendar-units:reject``), as the
   schema's ``TimeUnitsType`` says "It is best practice to avoid days,
   months, and years due to ambiguity involving leap seconds and leap
   days" (XTCE 1.3 schema, line 5628): a day with a leap second is
   86,401 seconds long. The reading of
   tcs-xtce 0 is ``calendar-units:mean``, which
   ``calendar-units:tcsxtce-0`` and ``all:tcsxtce-0`` give too. A
   ``CheckWindow``'s times, a ``timeOut`` and a ``suspenseTime``, also
   ``xs:duration`` values, are read into their parts and passed on (see
   Durations), with no length where they have years, months or days, so
   tcs-xtce takes years, months and days in them under every reading.

   Two other readings are possible, and may be added if a document needs
   them: calendar arithmetic, which adds a duration to a date as the
   Green Book's pointer to ``javax.xml.datatype`` suggests, and so needs
   the date it starts from, such as an absolute time's epoch; and a
   month of 30 days with a year of 365.

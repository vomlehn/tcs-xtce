* - ``time-zone``
  - ``reject``
  - An ``xs:dateTime`` without a time zone, of a time counted from a ``TAI``,
    ``J2000`` or ``GPS`` epoch, is refused as unsupported (`undefined 17`_).
* -
  - ``utc``
  - It is read as a time of UTC, as one without a zone is for a ``UNIX``
    epoch or an epoch given as a date. Source: tcs-xtce's own; the Element
    Description only recommends a zone (3.4.3.2.6, p. 3-9).

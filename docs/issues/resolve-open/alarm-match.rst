* - ``alarm-match``
  - ``reject``
  - A string alarm's ``matchPattern`` that matches some string in part
    and not as a whole is refused as unsupported, as XTCE doesn't say
    which a pattern must match (`undefined 40`_).
* -
  - ``whole``
  - The whole string must match. It was the default before 1.0;
    ``tcsxtce-0`` takes it. Source: tcs-xtce's own, as XML Schema
    reads a pattern.
* -
  - ``search``
  - A part of the string may match, as Python's ``re.search`` finds
    one. Source: the Green Book's example, 4.3.2.4.2.9.4 (p. 4-74).

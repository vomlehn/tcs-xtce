* - ``alarm-bounds``
  - ``reject``
  - An alarm range of the outside form with a bound is rejected; an inside
    range's bounds are read alike.
* -
  - ``bound-in-alarm``
  - Outside, an alarm range's inclusive bound is in alarm, its exclusive one
    normal, as the Element Description's example has it (`ambiguous 13`_). It
    was the default before 1.0; ``tcsxtce-0`` takes it.
* -
  - ``bound-normal``
  - The bounds are the normal values', as Yamcs reads them: an
    inclusive bound is normal, an exclusive one in alarm.

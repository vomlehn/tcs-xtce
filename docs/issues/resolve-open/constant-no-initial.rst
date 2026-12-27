* - ``constant-no-initial``
  - ``reject``
  - Under ``constant-changed:runtime-error``, a container or meta-command
    that places a parameter whose ``dataSource`` is ``constant`` and
    which has no ``initialValue``, so no current value to compare a
    packet's value with, is rejected (`undefined 176`_).
* -
  - ``unchecked``
  - Each packet's value of such a parameter is delivered unchecked. It
    was the default before 1.0, as tcs-xtce 0 never read
    ``dataSource``; ``tcsxtce-0`` takes it. Source: tcs-xtce's own. A
    ``first-packet`` reading, checking each packet's value against the
    first one's, is planned for once tcs-xtce keeps a table of current
    values (see `reading-undefined-176`_).

* - ``checksum-unix-sum``
  - ``reject``
  - A ``Checksum`` named ``unix_sum`` is refused as unsupported, as
    XTCE doesn't say which Unix ``sum`` it is (`ambiguous 115`_).
* -
  - ``bsd``
  - BSD ``sum``'s 16-bit checksum. It was the default before 1.0;
    ``tcsxtce-0`` takes it. Source: BSD and GNU ``sum -r``.
* -
  - ``sysv``
  - System V ``sum``'s 16-bit checksum. Source: System V and GNU
    ``sum -s``.

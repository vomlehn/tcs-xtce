* - ``string-fixed-padding``
  - ``reject``
  - A fixed-size string with neither a ``TerminationChar`` nor a
    ``LeadingSize`` is refused as unsupported, as XTCE doesn't say
    whether it ends at a NUL character (`contradictory 73`_).
* -
  - ``keep-padding``
  - The string is its whole field, zero bytes too, as the Element
    Description (4.3.2.2.5.5.4) says, and as Yamcs and
    space_packet_parser read it; encoding refuses a string that doesn't
    fill the field with ``OutOfRange``. ``tcsxtce-0`` takes it, though
    tcs-xtce 0 wrote a shorter string followed by zeros.
* -
  - ``strip-nul``
  - It ends at its first NUL character, a zero byte in UTF-8 and the
    single-byte sets and a whole zero code unit in UTF-16 and UTF-32
    (`ambiguous 108`_), or at
    the field's end, as the schema's
    default ``TerminationChar``, ``00``, would make it; a shorter
    string is written followed by a NUL character and zeros to the
    field's end.

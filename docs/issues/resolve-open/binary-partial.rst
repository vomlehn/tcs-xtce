* - ``binary-partial``
  - ``reject``
  - Binary data of a fixed size that isn't whole bytes, a string held
    as such data included, is refused as unsupported, as XTCE doesn't
    say how its bits map to the bytes of its value (`undefined 5`_).
* -
  - ``right-aligned``
  - It is held right-aligned, as a number is: the first byte has zeros
    above the bits that don't make a whole byte. A string held as such
    data is still refused, a limitation of tcs-xtce's own. It was the
    default before 1.0; ``tcsxtce-0`` takes it. Source: tcs-xtce's own,
    agreeing with the schema's rule for a binary ``initialValue``,
    "Extra bits are truncated from the MSB (leftmost)" (XTCE 1.3 schema, line
    3351).

* - ``signed-encoding``
  - ``keep-raw``
  - An uncalibrated integer type's value is its encoding's, whatever its
    ``signed`` says (`contradictory 54`_). The default, though ``reject``
    is offered, as the user approved; it was the default before 1.0, and
    ``tcsxtce-0`` takes it. Source: the XTCE 1.3 schema's annotation of
    ``signed`` (line 3664).
* -
  - ``reject``
  - An uncalibrated integer type whose ``signed`` disagrees with its
    encoding is refused.
* -
  - ``wrap``
  - The encoding's bits are read and written as the type's ``signed``
    says: unsigned for an unsigned type, two's complement for a signed
    one; a signed type on a BCD encoding is refused. Source: the Element
    Description's ``signed`` (660.1-G-2, 4.3.2.4.4.4, p. 4-86).

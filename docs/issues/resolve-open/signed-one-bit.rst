* - ``signed-one-bit``
  - ``reject``
  - A 1-bit signed integer is refused as unsupported (`undefined 21`_).
* -
  - ``twos``
  - A 1-bit two's complement integer holds 0 or -1, as wider ones' sign
    bit would give; 1-bit sign-magnitude and ones' complement integers
    are still refused, as each would hold only 0.
* -
  - ``arithmetic``
  - Each encoding's own arithmetic: two's complement holds 0 or -1, as
    under ``twos``; sign-magnitude and ones' complement read either bit
    as 0 (+0 and -0), and encode 0 as a 0 bit, refusing any other value
    with ``OutOfRange``.

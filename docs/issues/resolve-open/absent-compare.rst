* - ``absent-compare``
  - ``reject``
  - A comparison of a value that may be absent with a constant or
    with another value of the packet is refused as unsupported, as
    XTCE doesn't say what it gives (`undefined 34`_).
* -
  - ``absent-lowest``
  - An absent value is below any value and equal to another absent one,
    as C++'s ``std::optional`` compares. It was the default before 1.0
    for a comparison with a constant; ``tcsxtce-0`` takes it there,
    and refuses a comparison with another value, as tcs-xtce 0 did.
    Source: tcs-xtce's own.
* -
  - ``false``
  - A comparison with an absent value is false, ``!=`` too, as SQL's
    ``NULL`` compares. Source: tcs-xtce's own.

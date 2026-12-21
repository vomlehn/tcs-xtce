* - ``alarm-nesting``
  - ``reject``
  - Static alarm ranges must nest, as the XTCE 1.2 and 1.3 schemas say: with
    ``rangeForm="outside"`` each less severe range within each more severe
    one, with ``inside`` each more severe range within each less severe one.
    Ranges that don't are refused as unsupported.
* -
  - ``most-severe``
  - Static alarm ranges aren't checked, and a value is at the most severe
    level whose range it violates, as XTCE 1.1 says (`undefined 45`_). It was
    the default before 1.0; ``tcsxtce-0`` takes it.

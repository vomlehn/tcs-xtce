* - ``check-span``
  - ``reject``
  - An error check with ``reference="start"`` whose field may have bits
    after it in what the check covers, or with ``reference="end"``
    whose field isn't surely the last ``bitsFromReference`` bits, is
    refused as unsupported (`undefined 25`_). Padding to a packet's
    last byte counts as bits after the field.
* -
  - ``exclude-field``
  - The bits to the end of the container, less the field's own: with
    ``reference="start"`` from ``bitsFromReference`` after the start,
    and with ``reference="end"`` from the start. Source: the Element
    Description's parity (660.1-G-2, 4.3.2.2.5.3, p. 4-25), its
    ``reference="end"`` taken to mean the whole container.
* -
  - ``to-field``
  - With ``reference="start"``, the bits from ``bitsFromReference``
    after the start up to the field; with ``reference="end"``, from the
    start to ``bitsFromReference`` bits before the end. Source:
    tcs-xtce's own. It was the default before 1.0; ``tcsxtce-0`` takes
    it.

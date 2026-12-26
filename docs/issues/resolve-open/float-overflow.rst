* - ``float-overflow``
  - ``reject``
  - A finite value that an IEEE 754 encoding narrower than a double
    would hold as an infinity is refused with ``OutOfRange`` when it
    is encoded (`undefined 98`_). No document is refused, as any such
    encoding may meet such a value.
* -
  - ``ieee-overflow``
  - It is encoded as the infinity of its sign, as IEEE 754 rounds it.
    It was the default before 1.0; ``tcsxtce-0`` takes it. Source:
    IEEE 754.

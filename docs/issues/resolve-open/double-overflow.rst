* - ``double-overflow``
  - ``reject``
  - A finite number written as an ``xs:double`` beyond the largest
    64-bit float (about 1.8E308), such as ``1E400``, is refused
    (`undefined 99`_); ``INF``, ``-INF`` and ``NaN`` are read.
* -
  - ``infinity``
  - It is read as the infinity of its sign. It was the default before
    1.0; ``tcsxtce-0`` takes it. Source: XML Schema 1.1 Part 2, 3.3.5,
    and IEEE 754-2019, 7.4.

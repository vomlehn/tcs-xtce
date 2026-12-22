* - ``algorithm-loop``
  - ``reject``
  - An algorithm whose output triggers, directly or through other
    algorithms, the algorithm itself is refused as unsupported where a
    packet triggers it, naming every link of the loop
    (`undefined 130`_).
* -
  - ``once-per-update``
  - Each algorithm runs at most once for each update from outside the
    algorithms. It was the default before 1.0; ``tcsxtce-0`` takes it.
    Source: tcs-xtce's own.

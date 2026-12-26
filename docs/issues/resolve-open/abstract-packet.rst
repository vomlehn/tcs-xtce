* - ``abstract-packet``
  - ``reject``
  - An abstract container or meta-command is no packet: the generated
    code has none for it, the run-time codec refuses to pack one, and
    decoding a packet whose deepest match is abstract fails with
    ``NoMatch`` (`contradictory 61`_). No document is refused, as the
    readings differ only in what a program asks of it. ``tcsxtce-0``
    takes it.
* -
  - ``pack``
  - An abstract container or meta-command is a packet of its own
    entries, encoded and decoded as a concrete one is. Source: the
    Green Book, 4.3.4.9.5.3, p. 4-154.

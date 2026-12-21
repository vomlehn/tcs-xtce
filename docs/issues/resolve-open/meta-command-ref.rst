* - ``meta-command-ref``
  - ``reject``
  - A ``MetaCommandRef`` whose meta-command makes a reference by path
    that would name something else, or nothing, from the referring
    SpaceSystem than from its own is refused as unsupported
    (`undefined 61`_).
* -
  - ``alias``
  - It gives the meta-command a second name; the meta-command is
    compiled once, where it is defined, its references read from
    there. It was the default before 1.0; ``tcsxtce-0`` takes it.
    Source: tcs-xtce's own, as the Element Description's "acts as if
    the MetaCommand being referenced is in the MetaCommandSet"
    (4.4.5.4.2, p. 4-180) doesn't say whether it is a copy.

* - ``crc-init``
  - ``reject``
  - A CRC whose ``InitRemainder`` isn't zero is refused as unsupported,
    as XTCE doesn't say which register it starts (`ambiguous 21`_);
    from zero the readings agree.
* -
  - ``direct-register``
  - The ``InitRemainder`` is the value the direct register starts
    from, the register in which each data bit is combined with the
    bit shifted out of its top, as table-driven code and the Rocksoft
    model of CRCs have it. It was the default before 1.0;
    ``tcsxtce-0`` takes it. Source: Williams, "A Painless Guide to CRC
    Error Detection Algorithms" (1993).
* -
  - ``augmented-register``
  - The ``InitRemainder`` is the value the augmented register starts
    from, the register of long division, through which the data is
    shifted, followed by ``width`` zero bits. Source: the same.

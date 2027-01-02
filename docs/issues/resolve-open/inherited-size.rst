* - ``inherited-size``
  - ``reject``
  - A derived container without a ``SizeInBits`` of its own, whose base
    has one, is refused as unsupported, as nothing says what the size
    it inherits (Table 4-19) counts (`ambiguous 9`_). So is a
    meta-command's ``CommandContainer`` without a ``BinaryEncoding``
    whose base has one, as ``CommandContainer`` inheritance follows the
    same rules (660.1-G-2, 4.4.5.2.3.4 c) and 4.4.5.2.4.9).
* -
  - ``inherit-literally``
  - The size counts the derived container's own entries, as a size of
    its own would: they are padded to it, and its ``containerEnd`` is
    their start plus the size.
* -
  - ``not-inherited``
  - The derived container has no size.
* -
  - ``whole-packet``
  - The size counts the whole packet, the bases' entries too, padded
    to it from the packet's start. A repeated copy of a container and
    a container a command includes or extends aren't packets, and get
    no inherited size, as tcs-xtce 0.8.1 and earlier read them, so that
    ``tcsxtce-0`` gives what they did (the user's decision Q-dp-25,
    2027-01-01). A meta-command's ``CommandContainer`` gets no inherited
    size either, though a command's own is its packet, as tcs-xtce
    0.8.1 and earlier gave it none: the ``tcsxtce-0`` pin reproduces
    tcs-xtce 0 exactly (the user's decision Q-dp-25, 2027-01-01,
    applied). It was the default before 1.0; ``tcsxtce-0`` takes it.

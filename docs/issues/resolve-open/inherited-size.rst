* - ``inherited-size``
  - ``reject``
  - A derived container without a ``SizeInBits`` of its own, whose base
    has one, is refused as unsupported, as nothing says what the size
    it inherits (Table 4-19) counts (`ambiguous 9`_).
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
    to it from the packet's start. It was the default before 1.0;
    ``tcsxtce-0`` takes it.

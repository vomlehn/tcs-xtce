* - ``check-size``
  - ``reject``
  - A CRC's or checksum's field larger or smaller than its value is
    refused as unsupported (`undefined 26`_).
* -
  - ``low-bits``
  - The field holds the value's low bits: a smaller value with zeros
    above it, which decoding needs to be zero, a larger one cut to the
    field's size, as CRC tools hold a truncated CRC. It was the default before 1.0, for a smaller
    value; ``tcsxtce-0`` takes it for a smaller value, and refuses a
    larger one, as tcs-xtce 0 did. Source: tcs-xtce's own.

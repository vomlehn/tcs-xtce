* - ``check-location``
  - ``reject``
  - A container's ``CRC``, ``Checksum``, ``XOR`` or ``Parity`` with no
    ``parameterRef`` is refused as unsupported, as XTCE doesn't say
    which field holds its value (`undefined 104`_).
* -
  - ``ignore``
  - The packet is read and written without the check, which is
    neither computed nor verified, with a warning. Source: the XTCE 1.3
    schema's note that ``parameterRef`` is optional because some
    implementations don't use XTCE to make or verify such fields. It
    was the default before 1.0, though tcs-xtce 0 gave no warning;
    ``tcsxtce-0`` takes it, with the warning.

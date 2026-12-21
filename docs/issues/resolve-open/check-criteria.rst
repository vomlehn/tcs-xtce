* - ``check-criteria``
  - ``reject``
  - A criterion on a checksum field is refused as unsupported, as XTCE
    doesn't say whether it reads the value received or the one the check
    computes (`undefined 31`_).
* -
  - ``computed``
  - It reads the value the check computes, once the check is verified on
    decoding and written on encoding.

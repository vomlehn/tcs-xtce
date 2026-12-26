* - ``end-unsized-container``
  - ``reject``
  - An entry located from the end of an included container without a
    ``SizeInBits`` whose entries' sizes vary is refused, as that
    container has no end but its entries' (`undefined 28`_).
* -
  - ``packet-end``
  - Its container's end is taken as the end of the packet, which then
    follows the rules for an entry located from a packet's end: the
    entry must be the packet's last.

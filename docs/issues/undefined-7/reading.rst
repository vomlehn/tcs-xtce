7. .. _reading-undefined-7:

   **Containers that don't end on an octet boundary** (`undefined 7`_).
   tcs-xtce pads at the end with zeros, as CCSDS's whole octets need.
   Decoding checks them as ``--resolve-open unused-bits`` says.

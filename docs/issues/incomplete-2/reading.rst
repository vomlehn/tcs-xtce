2. .. _reading-incomplete-2:

   **A binary** ``initialValue`` **shorter than its size**
   (`incomplete 2`_). By default, tcs-xtce refuses one as unsupported.
   ``--resolve-open initial-binary-short:pad`` pads it with zeros at the
   front, as a number is padded and as tcs-xtce did before, so that
   ``0A`` in a 16-bit field is ``00 0A``.

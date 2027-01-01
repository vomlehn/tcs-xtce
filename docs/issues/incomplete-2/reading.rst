2. .. _reading-incomplete-2:

   **A binary** ``initialValue`` **shorter than its size**
   (`incomplete 2`_). tcs-xtce pads it with zeros at the front, as a
   number is padded, so that ``0A`` in a 16-bit field is ``00 0A``.

   Why no option: the binary types' ``initialValue`` annotation says
   extra bits are "truncated from the MSB (leftmost)" (XTCE 1.3 schema,
   lines 3351 and 3365; XTCE 1.2 schema, lines 3198 and 3212), which
   takes the value as a number whose leftmost bit is the most
   significant, aligned at its right end; only zeros at the front leave
   such a number unchanged, where zeros at the end would give one
   ``hexBinary`` two numbers in fields of two widths. Nor is refusing it
   a reading: the schema's limit on an ``initialValue`` (line 1106) is on
   values that exceed the type, not on shorter ones. Earlier versions
   had an option, ``--resolve-open initial-binary-short``, whose default
   refused such a value; it is gone, and giving it is an error.

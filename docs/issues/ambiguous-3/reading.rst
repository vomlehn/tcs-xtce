3. .. _reading-ambiguous-3:

   ``FixedValueEntry`` **values** (`ambiguous 3`_). tcs-xtce reads the
   value as a big-endian number and keeps its low ``sizeInBits`` bits, so
   ``A5`` in 4 bits is ``5``. A value with fewer bits than its size gets
   leading zeros, with a warning; ``--match-implementation
   fixed-value-short:yamcs`` refuses it, as Yamcs does.

   Why no option for a short value: the schema settles it. Its rule that
   "the most significant unnecessary bits are dropped" from a longer value
   in "network byte order" (``ArgumentFixedValueEntryType``'s
   ``binaryValue``, XTCE 1.3 schema, line 346; XTCE 1.2, line 309) puts the
   value at the least significant end of its field, as a big-endian
   number, so a shorter one can only have zeros above it. Padding after
   the written bytes instead would make the same ``binaryValue`` a
   different number in each size. The schema also says the value "should
   have sufficient bit length", a recommendation, which the warning
   reports. Earlier versions had a ``--resolve-open`` option for the
   point, ``fixed-value-short``, which refused such a value by default,
   as Yamcs does; its reading ``zero-extend``, tcs-xtce 0's, is what
   tcs-xtce now always does, and the refusal is now
   ``--match-implementation fixed-value-short:yamcs``.

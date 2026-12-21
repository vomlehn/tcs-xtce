1. .. _reading-incomplete-1:

   **A binary** ``initialValue`` **whose size another value gives**
   (`incomplete 1`_). By default, tcs-xtce refuses one as unsupported.
   ``--resolve-open initial-binary-size:current`` reads it as XTCE's
   rule for a fixed size applied to the size that other value has when
   the value is first made: every initial value is set then, so the
   other value has its own ``initialValue`` (a parameter's or
   argument's, else its type's), through the ``DynamicValue``'s
   ``LinearAdjustment``. A member's size never comes from another member
   of its aggregate, as XTCE's reference names a parameter or argument;
   only an array's count may, under ``--match-implementation
   member-reference:yamcs``, as `reading-undefined-62`_ says. The value
   keeps its last bytes, its "extra bits ... truncated from the MSB
   (leftmost)";
   one shorter is refused or padded as `reading-incomplete-2`_ says.
   Where encoding computes the other value from the data's length (see
   "Sizes and counts from other fields" under `Supported XTCE`_), the
   value is kept whole and that value follows it, within its largest
   size. Where a ``DiscreteLookupList`` gives the size, its entries'
   comparisons are evaluated on the ``initialValue``\ s of the values
   they read, and the first entry that matches gives it; where none
   matches, the list's ``defaultValue`` does, as the schema says: "In
   the event that no lookup condition evaluates to true, then this value
   will be used" (XTCE 1.3 schema, ``DiscreteLookupListType``'s
   ``defaultValue``, lines 4797 and 4799, and
   ``ArgumentDiscreteLookupListType``'s, lines 1479 and 1481). A value
   whose lookup has a comparison that is a custom algorithm's or reads a
   raw value is refused. It is refused where the other
   value, or a value a lookup reads, has no ``initialValue``, or gives a
   size that is negative, not whole bytes or past its largest; where the
   packet's restriction criteria or argument assignments fix the other
   value at a value other than its ``initialValue``: give it the
   ``initialValue`` the packet fixes; where two packets that share the
   value would fit it differently, as one computes its size from its
   length and the other from another value: give it the ``initialValue``
   both fit it to; and in the cases under Initial values in
   `Limitations`_.

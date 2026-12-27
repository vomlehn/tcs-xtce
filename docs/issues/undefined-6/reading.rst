6. .. _reading-undefined-6:

   **The value of bits no entry occupies** (`undefined 6`_): gaps,
   padding to a container's ``SizeInBits``, the bits that round a
   packet up to whole octets, and the space left after a string within
   the size another value gives it (``Variable`` with a ``DynamicValue``
   or ``DiscreteLookupList``), beyond its characters and the
   ``TerminationChar`` or ``LeadingSize`` that ends them. tcs-xtce writes
   zeros, as CCSDS requires and Yamcs does, and doesn't check them when
   decoding; ``--resolve-open unused-bits:must-be-zero`` checks that they
   are zero. A bit is unused only if no entry of the packet occupies it,
   whatever the order and locations of the entries: a location may skip
   bits that a later entry, placed back over them, occupies, and
   ``unused-bits:reject`` doesn't refuse a packet whose entries, at
   locations that don't depend on the data, occupy every bit. Where
   entries have an ``IncludeCondition``, they must do so whichever of the
   conditions hold, each taken as one that may hold or fail, whatever
   the others do; an entry whose location places it at the bit after the
   entry before it, with nothing after it, leaves no bit unoccupied
   either way. A string
   whose size can never be more than its terminator or size tag leaves
   no such space, and is not refused. Decoding checks the bits skipped
   over once the packet is read; it keeps up to eight such gaps waiting
   without allocating, and checks one skipped over while eight wait at
   once (see `Limitations`_).

   By default tcs-xtce refuses a document that relies on this point as
   unsupported (``--resolve-open unused-bits:reject``); the reading above is
   ``unused-bits:unchecked``, which ``unused-bits:tcsxtce-0`` and
   ``all:tcsxtce-0`` give too.

3. .. _reading-incomplete-3:

   **A value of a type without a data encoding in a packet**
   (`incomplete 3`_). tcs-xtce takes such a type where no packet lays
   it out, as for a local or derived value, and refuses as unsupported,
   naming the issue, a container or command that lays one out
   (``--resolve-open no-encoding:reject``, its only resolution): give the
   type a data encoding. No reasonable reading exists, as any size or
   layout given to such a value would be invented. A value no packet
   lays out may still be set or read: a meta-command's ParameterToSet
   may set a parameter whose type has no encoding, and a condition or
   verifier may compare its value, which holds what the type's own
   attributes allow: an integer type's ``sizeInBits`` and ``signed``, a
   float type's ``sizeInBits``, an enumeration's labels, a boolean's two
   values and a time's seconds; an array's or an aggregate's are its
   elements' and members'. A binary or string type has no attribute that
   bounds its size (a string type's ``SizeRangeInCharacters`` restricts
   its characters' code points, not their number: see `contradictory
   8`_), so either without an encoding is refused there too, the message
   saying what to give it: tcs-xtce gives every value its room before it
   runs, and the run-time codec takes a session variable's room from the
   room stated for it, or from dynamic allocations. A comparison of the
   raw value (``useCalibratedValue="false"``) of such a value is refused
   as `incomplete 31`_ says.

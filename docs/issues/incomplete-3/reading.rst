3. .. _reading-incomplete-3:

   **A value of a type without a data encoding in a packet**
   (`incomplete 3`_). tcs-xtce takes such a type where no packet lays
   it out, as for a local or derived value, and refuses as unsupported,
   naming the issue, a container or command that lays one out
   (``--resolve-open no-encoding:reject``, its only resolution): give the
   type a data encoding. No reasonable reading exists, as any size or
   layout given to such a value would be invented. A value no packet
   lays out may still be set or read: a meta-command's ParameterToSet
   may set a parameter of an integer, float, enumerated or boolean type
   without an encoding, and a condition or verifier may compare its
   value, which holds what the type's own attributes allow (an integer
   type's ``sizeInBits`` and ``signed``, a float type's ``sizeInBits``,
   an enumeration's labels). A comparison of its raw value
   (``useCalibratedValue="false"``), which only an encoding gives, is
   refused under the same issue.

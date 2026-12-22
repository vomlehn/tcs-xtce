3. .. _reading-incomplete-3:

   **A value of a type without a data encoding in a packet**
   (`incomplete 3`_). tcs-xtce takes such a type where no packet lays
   it out, as for a local or derived value, and refuses as unsupported,
   naming the issue, a container or command that lays one out
   (``--resolve-open no-encoding:reject``, its only resolution): give the
   type a data encoding. No reasonable reading exists, as any size or
   layout given to such a value would be invented.

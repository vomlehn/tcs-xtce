142. .. _reading-undefined-142:

     **A last partial octet of a checksum's bits** (`undefined 142`_).
     The named checksums take the bits they cover in octets, or in
     16-bit words of octets, which RFC 1071 and RFC 1146 fill out with a
     zero octet, and tcs-xtce does so. Nothing that defines one of them
     says what is done with a last partial octet, so tcs-xtce refuses
     one (``--resolve-open checksum-partial-word:reject``, its only
     resolution): as unsupported where it works out from the sizes of
     the entries covered that they aren't whole octets, and otherwise in
     the runtimes, where decoding and encoding fail with ``BadSize``,
     naming the checksum field. tcs-xtce 0 filled the octet out with zero
     bits; ``checksum-partial-word:tcsxtce-0`` and ``all:tcsxtce-0``
     refuse it too, as nothing defines that.

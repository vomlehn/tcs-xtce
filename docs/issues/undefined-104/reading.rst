104. .. _reading-undefined-104:

     **An error check that names no field for its value**
     (`undefined 104`_). A container's ``CRC``, ``Checksum``, ``XOR`` or
     ``Parity`` with no ``parameterRef`` says how a check is computed and
     over which bits, but not which field holds its value. By default
     tcs-xtce refuses the container as unsupported (``--resolve-open
     check-location:reject``), naming the check, the container and the
     issue, in telemetry packets, base and included containers, command
     containers and a command's base containers alike. Under
     ``check-location:ignore`` the packet is read and written without the
     check: decoding verifies nothing and encoding computes nothing for
     it, alike in the generated Rust, C and Python and in the run-time
     codec, and tcs-xtce warns of each such check, naming it and its
     container, when it reads the document; the generated code, which
     can't warn, is the code of the container without the check. The
     XTCE 1.3 schema's note on ``parameterRef``, that it is optional
     because some implementations make and verify these fields by other
     means than their XTCE definition, is the source of that reading.
     tcs-xtce 0 left such a check out too, but with no warning, which
     lost the check unnoticed; ``check-location:tcsxtce-0`` and
     ``all:tcsxtce-0`` take ``ignore``, with the warning. Placing the
     value by a guess, such as in the bits the check covers or the
     container's last bits, isn't offered: no document gives a placement,
     and a wrong one would make wrong packets without a word.

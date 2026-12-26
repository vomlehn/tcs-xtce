140. .. _reading-undefined-140:

     **The order of several checks** (`undefined 140`_). Where one of a
     container's checks has bits that hold another check's field, the
     value of the first depends on whether the second was computed
     first. By default tcs-xtce refuses such a container as unsupported
     (``--resolve-open check-order:reject``), naming the checks, unless
     the check whose field is held comes before the other both in the
     ``ErrorDetectCorrect`` and in the packet, where every reading gives
     the same values; checks in included containers count as the
     container's. Under ``check-order:field-order``, tcs-xtce 0's
     reading, the checks are computed in the order of their fields in
     the packet, each over the fields of those before it as they will be
     sent; ``check-order:tcsxtce-0`` and ``all:tcsxtce-0`` give it too.
     Under ``check-order:document-order`` they are computed in the order
     the ``ErrorDetectCorrect`` lists them, and under
     ``check-order:as-received`` each over the data as it is sent, the
     checks whose fields others hold computed first. Each reading has
     the limits `Limitations`_ gives, and every document a reading
     accepts gives the same bytes under each reading that accepts it.
     The readings are tcs-xtce's own, applied alike in the generated
     Rust, C and Python and in the run-time codec.

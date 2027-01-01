90. .. _reading-undefined-90:

    **What a negative** ``instance`` **refers to** (`undefined 90`_).
    tcs-xtce reads a negative ``instance`` as an earlier value of the
    parameter in the same packet, wherever a ``ParameterInstanceRef`` is
    read in a packet (a criterion, a size, a count, a location, a
    calibrator's context), counted back from instance 0, wherever
    ``--resolve-open instance-zero`` puts it (`reading-contradictory-28`_):
    -1 is the value decoded before instance 0, -2 the one before that, and
    so on. Under ``instance-zero:last`` that is the value decoded before
    the latest one; under ``instance-zero:first-in-packet`` nothing in the
    packet comes before instance 0, and the reference is refused as
    unsupported; and under ``instance-zero:reject``, the default, a packet
    that holds the value more than once before the reference is refused,
    as instance 0 is.

    Why no option for where the count starts: the schema puts positive,
    zero and negative instances on one scale, in one sentence: positive is
    "forward in time", negative "backward in time", and 0 is the current
    value or "the first value in a container" (XTCE 1.3 schema,
    ``ParameterInstanceRefType``, line 1035; 1.2, line 998). Forward can
    only be measured from instance 0, so backward is measured from it too.
    Counting back from the latest value instead, where instance 0 is the
    first of three values A, B and C, would make both +1 and -1 name B,
    and -2 name A, instance 0's own value. The Element Description's
    counting back from the last value (3.4.4, p. 3-18) puts instance 0 at
    that value, where the two agree. Earlier versions had a
    ``--resolve-open`` option for the point, ``instance-past``, which
    refused such a reference by default where the two differ; its reading
    ``from-instance-zero`` is what tcs-xtce now always does, and its
    reading ``from-latest``, tcs-xtce 0's, is gone. ``all:tcsxtce-0``
    still counts back from the latest value, as its ``instance-zero:last``
    puts instance 0 there.

    Wherever instance 0 is, a reference to an ``instance`` further back
    than the packet's layout holds the value before it, such as
    -9223372036854775808, is refused as unsupported when the document is
    read, not when a packet is encoded or decoded: the document's entries
    before the reference set the most values of it a packet can hold
    there, so no packet could hold that many (with
    ``--skip-unsupported``, the packet is marked unsupported as it is
    read).

    A ``ParameterInstanceRef`` that a meta-command's verifiers,
    significances, constraints or conditions hold, outside any packet, is
    reported with its ``instance`` as written, as tcs-xtce 0 reported it,
    for the system that runs them, under ``instance-zero:last``, which
    puts instance 0 at the latest value. Otherwise a negative
    ``instance`` there is refused as unsupported, as outside a packet
    there is no first value in a container to put instance 0 at.

    The Element Description's "recorded values in the past" (3.4.4, p.
    3-18) may also be values received in earlier packets. Outside the
    container, where the run-time codec reads a parameter the packet
    doesn't hold from its current value table, that is how a negative
    ``instance`` is read, with no option, as the user ruled on 2026-12-22:
    the table keeps the earlier values (`reading-undefined-168`_). Inside
    the container, reading them so, counting back from instance 0 into
    earlier packets, is not implemented (see `Not implemented`_). A
    positive ``instance``, a value yet to come, is refused as unsupported
    wherever instance 0 is, the only choice: no reading is reasonable for a codec, as decoding a
    packet can't wait for a value that a later packet brings, and the
    Element Description says such an instance "is not recommended".

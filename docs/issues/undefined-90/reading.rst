90. .. _reading-undefined-90:

    **What a negative** ``instance`` **refers to** (`undefined 90`_).
    tcs-xtce reads a negative ``instance`` as an earlier value of the
    parameter in the same packet, wherever a ``ParameterInstanceRef`` is
    read in a packet (a criterion, a size, a count, a location, a
    calibrator's context). Where the count starts is read two ways:

    * ``--resolve-open instance-past:from-latest``, tcs-xtce 0's reading:
      -1 is the value decoded before the latest one, -2 the one before
      that, and so on, wherever ``instance-zero`` puts instance 0
      (`reading-contradictory-28`_). ``instance-past:tcsxtce-0`` and
      ``all:tcsxtce-0`` give this reading too.
    * ``--resolve-open instance-past:from-instance-zero``: -1 is the value
      decoded before instance 0, wherever ``instance-zero`` puts it, -2
      the one before that, and so on. Under ``instance-zero:last`` this is
      ``from-latest``'s value; under ``instance-zero:first-in-packet``
      nothing in the packet comes before instance 0; and under
      ``instance-zero:reject``, a packet that holds the value more than
      once before the reference is refused, as instance 0 is.

    Under either, a reference to an ``instance`` further back than the
    packet's layout holds the value before it, such as
    -9223372036854775808, is refused as unsupported when the document is
    read, not when a packet is encoded or decoded: the document's entries
    before the reference set the most values of it a packet can hold
    there, so no packet could hold that many (with
    ``--skip-unsupported``, the packet is marked unsupported as it is
    read).

    By default (``--resolve-open instance-past:reject``) tcs-xtce refuses
    a negative ``instance`` as unsupported where the two readings pick
    different values: where ``instance-zero`` doesn't put instance 0 at
    the latest value and the packet holds an earlier one. Where they
    always agree, under ``instance-zero:last``, it is read as both read
    it.

    A ``ParameterInstanceRef`` that a meta-command's verifiers,
    significances, constraints or conditions hold, outside any packet, is
    reported with its ``instance`` as written, as tcs-xtce 0 reported it,
    for the system that runs them: under ``from-latest``, or under
    ``instance-zero:last``, where the readings agree. Otherwise a
    negative ``instance`` there is refused as unsupported, as nothing
    says where instance 0 is outside a packet.

    The Element Description's "recorded values in the past" (3.4.4, p.
    3-18) may also be values received in earlier packets. Outside the
    container, where the run-time codec reads a parameter the packet
    doesn't hold from its current value table, that is how a negative
    ``instance`` is read, with no option, as the user ruled on 2026-12-22:
    the table keeps the earlier values (`reading-undefined-168`_). Inside
    the container, reading them so, ``instance-past:history``, is not
    implemented (see `Not implemented`_). A positive ``instance``, a
    value yet to come, is refused as unsupported under every reading,
    the only choice: no reading is reasonable for a codec, as decoding a
    packet can't wait for a value that a later packet brings, and the
    Element Description says such an instance "is not recommended".

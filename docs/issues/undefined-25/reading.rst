25. .. _reading-undefined-25:

    **What an error check covers** (`undefined 25`_). Under
    ``--resolve-open check-span:to-field``, tcs-xtce 0's reading: with
    ``reference="start"``, from ``bitsFromReference`` bits after the
    container's start to the field, or to the container's end if the
    field comes before them; with ``reference="end"``, from the
    container's start to ``bitsFromReference`` bits before its end (see
    Error detection under `Supported XTCE`_). With ``reference="end"``,
    those bits take in the field itself wherever the field, with what may
    follow it, may be more than the container's last
    ``bitsFromReference`` bits. Encoding would then compute the check with
    the field still zero, and decoding with its value in place, so that
    tcs-xtce couldn't read the packets it writes; ``to-field`` refuses
    such a check as unsupported, naming ``exclude-field``, which leaves
    the field out. tcs-xtce 0 took it, and its packets failed their own
    check.

    Under ``check-span:exclude-field``, the bits run to the container's
    end and leave out the field's own: with ``reference="start"``, from
    ``bitsFromReference`` bits after the container's start; with
    ``reference="end"``, from the container's start. The bits after the
    field follow those before it as though it weren't there. Its source
    is the Element Description's rule for a parity in an encoding
    (660.1-G-2, 4.3.2.2.5.3, p. 4-25), which "calculates from the location
    (reference, bitsFromReference) to the last bit of the item, not
    including the parity bit itself", and makes a CRC's reference
    "similar". Read literally with ``reference="end"``, it would count
    back ``bitsFromReference`` bits from the end and run from there to the
    end: a CRC in a container's last 16 bits, with a
    ``bitsFromReference`` of 16, would cover only its own bits, and so,
    leaving them out, nothing. That literal reading isn't taken, as it
    would usually cover nothing; with ``reference="end"`` the bits are the whole
    container, less the field. A check this reading gives bits on both
    sides of its field is refused as unsupported where tcs-xtce can't
    take them (see `Limitations`_): a custom checksum, a field split into
    segments or in transformed data, and a check whose bits hold another
    check's field after its own. Where the two readings give the same
    bits, a check is taken as under ``to-field``.

    By default tcs-xtce refuses as unsupported a check the readings may
    give different bits (``--resolve-open check-span:reject``): with
    ``reference="start"``, one whose field may have bits after it in the
    container the check covers, which ``to-field`` leaves out and
    ``exclude-field`` takes in; with ``reference="end"``, one whose field
    isn't surely the container's last ``bitsFromReference`` bits, where
    the bits up to ``bitsFromReference`` bits before the end and those to
    the end less the field part. A packet ends with its last byte, so
    padding to it, after a packet whose bits may not fill its last byte,
    counts as bits after the field. A field last in its container, with
    ``reference="end"`` a ``bitsFromReference`` of its size, is taken. The
    reading of tcs-xtce 0 is ``check-span:to-field``, which
    ``check-span:tcsxtce-0`` and ``all:tcsxtce-0`` give too.

    Counting the field's bits as zeros, as the IPv4, UDP and TCP
    checksums do (RFC 791, RFC 768, RFC 793), isn't offered yet: no XTCE
    document mentions it (see `Not implemented`_).

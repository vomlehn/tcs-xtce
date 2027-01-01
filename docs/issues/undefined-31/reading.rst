31. .. _reading-undefined-31:

    **Checksums repeated, compared or assigned** (`undefined 31`_).
    tcs-xtce rejects a ``RepeatEntry`` on a checksum field
    (``--resolve-open repeated-check-field:reject``, its only
    resolution): no reasonable reading exists, as a check gives one value
    and nothing says which copy holds it or what the others hold. A check
    in a repeated container is checked in each copy on its own, as a
    transformed repeated container is transformed copy by copy: the
    container's own checks and its bases' cover the copy, and an included
    container's that container, each copy's field holding its own value.
    There is no option for this: in XTCE 1.3 a check's field holds the
    value "based on this container" (the ``parameterRef`` annotations of
    the check types, XTCE 1.3 schema, lines 2543, 3972, 4218 and 5720),
    and the Element Description treats a repeat of a
    ``ContainerRefEntry`` "against the entire container being inserted"
    (4.3.4.8.5.1, p. 4-143), so each copy is a whole instance of the
    container with its own field, and one check over all the copies
    would leave the other copies' fields undefined. XTCE 1.2's check
    types have no ``parameterRef``, so there the reading rests on that
    structure alone. Earlier versions had a ``--resolve-open`` option,
    ``repeated-check``, which refused such a check by default; its
    reading ``each-copy`` is what tcs-xtce now always does. tcs-xtce
    refuses a criterion on a checksum
    field by default (``--resolve-open check-criteria:reject``), naming
    the issue. ``check-criteria:computed`` reads it on the value the check
    computes: decoding checks it once the check is verified, so a packet
    whose check fails gives ``BadChecksum``, not ``Mismatch`` or
    ``NoMatch``; encoding computes the check, writes it, and then checks
    the criterion, failing with ``Mismatch`` if it doesn't hold. That
    covers a derived container's ``RestrictionCriteria`` when no entry
    follows it, as the demo's ``ChkFive`` is a ``ChkBase`` whose checksum
    is 5, and the ``RestrictionCriteria`` of an included container, as
    ``ChkQ``'s ``ChkTail`` requires its ``ChkSum2`` to be 5. A criterion
    that decides which entries the packet holds, an ``IncludeCondition``
    or a derived container's ``RestrictionCriteria`` with entries after
    it, is refused under both readings (see Limitations). An argument
    assignment can't name a checksum field, which is always a parameter.

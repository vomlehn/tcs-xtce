56. .. _reading-contradictory-56:

    **A parameter without a** ``dataSource`` (`contradictory 56`_). No reading
    needed: tcs-xtce ignores ``dataSource`` (see `Not implemented`_), and a
    parameter in a packet must have an encoding, whatever its data source
    (`incomplete 3`_).

    Why no option: tcs-xtce ignores ``dataSource``, and a parameter in a packet
    needs an encoding whatever its source, so none of its output depends on the
    reading.

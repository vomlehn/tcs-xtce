170. .. _reading-undefined-170:

     **A container entry that places a parameter not telemetered**
     (`undefined 170`_). A ``ParameterRefEntry``, an
     ``ArrayParameterRefEntry`` or a ``ParameterSegmentRefEntry`` that
     places a parameter whose ``ParameterProperties`` give
     ``dataSource="derived"``, ``"local"`` or ``"ground"``, in a telemetry
     or a command container, or in a container another includes, is
     refused as unsupported by default (``--resolve-open
     packet-data-source:reject``), the refusal naming the entry, the
     parameter and its ``dataSource``. ``decode-as-telemetered`` reads
     the parameter from the packet, and writes it there, as a telemetered
     one; it was the default before 1.0, as tcs-xtce 0 never read
     ``dataSource``, and ``packet-data-source:tcsxtce-0`` and
     ``all:tcsxtce-0`` take it. A ``constant`` parameter, which the Green
     Book calls an unchanging telemetered value, and one with no
     ``dataSource`` are read from the packet as before; a constant's
     value is checked as `reading-undefined-176`_ says.

     ``--match-implementation packet-data-source:yamcs`` reads a
     ``ground`` parameter as a telemetered one, as Yamcs 5.14.2 does,
     whose ``DataSource`` says a ground parameter is, from its point of
     view, the same as a telemetered one; a ``derived`` or ``local``
     parameter still follows ``--resolve-open packet-data-source``.

     An ``IndirectParameterRefEntry`` follows the same readings when the
     packet is decoded or encoded, as which parameter it places is known
     only then. Under ``reject`` the document is read, and a selector
     value that chooses a ``derived``, ``local`` or ``ground`` parameter
     makes decoding or encoding that packet fail, the error naming the
     selector, the parameter, its ``dataSource``, the point and the
     reading that relaxes it, in the run-time codec and in the generated
     Rust, C and Python alike; the generated codecs give no field for a
     parameter that can't be chosen. ``decode-as-telemetered`` reads the
     chosen parameter from the packet, and ``--match-implementation
     packet-data-source:yamcs`` a chosen ``ground`` one, as for any other
     entry.

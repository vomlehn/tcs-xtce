12. .. _reading-contradictory-12:

    **Whether a time type needs an encoding** (`contradictory 12`_).
    By default tcs-xtce takes a time type without an ``Encoding`` where
    no packet lays it out, as for a local value, as the Element
    Description's ``MissionTimeType`` (9.2.1.3, p. 9-3) has none, and
    refuses as unsupported a packet that lays one out (``--resolve-open
    time-no-encoding:reject``), as tcs-xtce 0 did, which
    ``time-no-encoding:tcsxtce-0`` and ``all:tcsxtce-0`` give too.
    Under ``time-no-encoding:invalid`` every time type without an
    ``Encoding`` is an issue in the document, used or not, local or laid
    out, as the schema's annotation of ``BaseTimeDataType`` says: "if the
    time data type is not telemetered, it still must have a data encoding
    set". tcs-xtce supports all four encodings.

    No reading lays such a type out in a packet: one would have to invent
    its bits, such as 8 of them, which nothing in XTCE gives, or read it
    as `incomplete 3`_ leaves any type without an encoding, which has no
    reading either.

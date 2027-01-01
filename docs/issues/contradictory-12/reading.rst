12. .. _reading-contradictory-12:

    **Whether a time type needs an encoding** (`contradictory 12`_).
    tcs-xtce takes a time type without an ``Encoding`` where no packet
    lays it out, as for a local value, and refuses as unsupported a packet
    that lays one out (``--resolve-open time-no-encoding:reject``, the
    only resolution), as tcs-xtce 0 did. tcs-xtce supports all four
    encodings.

    Why such a type is valid: the annotation of ``BaseTimeDataType`` says
    that "if the time data type is not telemetered, it still must have a
    data encoding set" (XTCE 1.3 schema, line 3319; XTCE 1.2 schema, line
    3166), but its ``Encoding`` has ``minOccurs="0"`` (line 3324), no
    appinfo rule requires one, and only the schema and its appinfo rules
    make a document invalid (XTCE 1.3, 6.3, p. 16). The Element
    Description's ``MissionTimeType`` (9.2.1.3, p. 9-3) has none too.
    Earlier versions also offered the reading ``invalid``, which made every
    such type an issue in the document on the strength of the annotation
    alone; it is gone.

    Why only a refusal where a packet lays it out: no reading lays such a
    type out in a packet: one would have to invent its bits, such as 8 of
    them, which nothing in XTCE gives, or read it as `incomplete 3`_
    leaves any type without an encoding, which has no reading either.

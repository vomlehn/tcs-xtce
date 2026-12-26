51. .. _reading-contradictory-51:

    **Which types may have a** ``baseType`` (`contradictory 51`_). tcs-xtce
    follows the schema: a time type may have a ``baseType`` of its own kind.

    Why no option: the XTCE 1.2 and 1.3 schemas give the time types a
    ``baseType`` on purpose, with an annotation saying what it is for (XTCE 1.3
    schema, ``BaseTimeDataType``, line 3337), so tcs-xtce accepts one in an XTCE
    1.3 document; XTCE 1.1's rule matters only for XTCE 1.1 documents, which
    tcs-xtce doesn't read.

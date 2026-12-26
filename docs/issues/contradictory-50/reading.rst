50. .. _reading-contradictory-50:

    **The order of an array's elements** (`contradictory 50`_). Under
    ``--resolve-open array-order:row-major``, tcs-xtce 0's reading,
    tcs-xtce follows the schema's ``DimensionListType`` (XTCE 1.3 schema,
    line 3449): the last dimension changes fastest. Under
    ``array-order:column-major`` it lays out every array of more than one
    dimension as the Element Description allows by agreement (4.3.4.8.9.1,
    p. 4-146: "It is up to the implementations that exchange the data to
    designate whether the definitions refer to row major order or column
    major order"): the first dimension changes fastest. The reading holds
    for the whole mission, in generated code and the run-time codec alike:
    where the elements lie in a packet, which element an index in a
    criterion, a ``DimensionList`` subset or a ``DynamicValue`` names, how a
    nested JSON ``initialValue`` is laid out, and the indices that name an
    element in the run-time codec's slots and in alarm entries, which stay
    in the document's order. A generated array's elements stay a flat list
    in the order the packet holds them.

    By default tcs-xtce refuses an array of more than one dimension as
    unsupported (``--resolve-open array-order:reject``), the case the
    readings differ on; the reading of tcs-xtce 0 is
    ``array-order:row-major``, which ``array-order:tcsxtce-0`` and
    ``all:tcsxtce-0`` give too.

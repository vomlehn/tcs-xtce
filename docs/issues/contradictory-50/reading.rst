50. .. _reading-contradictory-50:

    **The order of an array's elements** (`contradictory 50`_). tcs-xtce
    follows the schema's ``DimensionListType`` (XTCE 1.3 schema, line
    3449; XTCE 1.2 schema, line 3296): the last dimension changes
    fastest, row-major order, the default (``--resolve-open
    array-order:row-major``).

    Why row-major is the default: the schema, which is normative, says
    what the definitions mean: "The last dimension is assumed to be the
    least significant". The Element Description's "It is up to the
    implementations that exchange the data to designate whether the
    definitions refer to row major order or column major order"
    (4.3.4.8.9.1, p. 4-146) would make their meaning depend on something
    outside the document, which contradicts the schema, and the Element
    Description, being informative, gives way to it.

    Two other settings stay, for data exchanged under an agreement made
    outside the document, which the document can't record.
    ``array-order:column-major`` lays out every array of more than one
    dimension column by column: the first dimension changes fastest. It
    is not a reading of the document, and departs from it. The setting
    holds for the whole mission, in generated code and the run-time codec
    alike: where the elements lie in a packet, which element an index in
    a criterion, a ``DimensionList`` subset or a ``DynamicValue`` names,
    how a nested JSON ``initialValue`` is laid out, and the indices that
    name an element in the run-time codec's slots and in alarm entries,
    which stay in the document's order. A generated array's elements stay
    a flat list in the order the packet holds them.
    ``array-order:reject`` refuses an array of more than one dimension as
    unsupported, for a user who wants to be told where such an agreement
    might apply. ``array-order:tcsxtce-0`` and ``all:tcsxtce-0`` give
    ``row-major`` too, tcs-xtce 0's reading.

72. .. _reading-contradictory-72:

    **Argument types and command parameter types of one name** (`contradictory
    72`_). tcs-xtce follows the XTCE 1.3 schema: an argument type and a
    parameter type may share a name.

    Why no option: the XTCE 1.3 schema's ``argumentTypeNameKey`` selects only
    argument types (lines 92 and 96), so an argument type and a parameter type
    may share a name, and a reference names which of the two it means
    (``argumentTypeRef`` or ``parameterTypeRef``), so no lookup is ambiguous;
    XTCE 1.2's key belongs to the reading of XTCE 1.1 and 1.2 documents.

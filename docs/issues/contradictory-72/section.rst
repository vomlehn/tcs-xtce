.. _contradictory 72:

Contradictory 72: Argument types and command parameter types of one name
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description's Annex B gives ``argumentTypeNameKey`` with the
selector ``xtce:CommandMetaData/xtce:ArgumentTypeSet/*|
xtce:CommandMetaData/xtce:ParameterTypeSet/*``, keys it says "properly
enforce" XTCE 1.2's uniqueness of names, so an argument type may not
share a name with a command parameter type. XTCE 1.2's key is the same,
but XTCE 1.3's selects only ``xtce:CommandMetaData/xtce:ArgumentTypeSet/*``,
so an XTCE 1.3 document may give the two one name.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``argumentTypeNameKey`` (lines 92 and 96).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: no contradiction; ``argumentTypeNameKey`` (lines 92
  and 96), as the Element Description gives it.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: not addressed; there is no such key.
* 660.1-G-2: Annex B, "Keys", pp. B-1 and B-2.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema (no contradiction).

tcs-xtce's reading: `contradictory 72 in the manual
<tcs-xtce.html#reading-contradictory-72>`__.

Why no option: the XTCE 1.3 schema's ``argumentTypeNameKey`` selects only
argument types (lines 92 and 96), so an argument type and a parameter type may
share a name, and a reference names which of the two it means
(``argumentTypeRef`` or ``parameterTypeRef``), so no lookup is ambiguous; XTCE
1.2's key belongs to the reading of XTCE 1.1 and 1.2 documents.

9. .. _reading-contradictory-9:

   **Inheriting a type through** ``baseType`` (`contradictory 9`_).
   A derived type's XML attributes, such as ``sizeInBits``, ``signed``,
   ``characterWidth``, ``oneStringValue`` and ``zeroStringValue``, are
   its own where it gives them and its base type's where it doesn't. Its
   child elements are inherited as the Element Description's Tables 4-1
   and 4-2 say: what it leaves out, or gives empty, is its base type's;
   an element it gives replaces its base type's whole, with the
   attributes on it, such as a ``ValidRangeSet``'s
   ``validRangeAppliesToCalibrated``; its enumerations, context alarms,
   context calibrators and ancillary data come before its base type's;
   and its data encoding, apart from its calibrators and transform
   algorithms, is its base type's (see Parameter and argument types
   under `Supported XTCE`_).

   Why no option: the one normative statement on the point is the
   schema's annotation of ``baseType``, which says a derived type "will
   inherit all the attributes from the baseType any of which may be
   redefined in this type definition" (XTCE 1.3 schema, lines 3241 and
   3285; XTCE 1.2 schema, lines 3088 and 3132). Read with the XSD's own
   word, attributes are XML attributes, so a type may redefine every one
   of them, and the Element Description's Table 4-2 (660.1-G-2, p. 4-19),
   which says a type keeps its base type's ``sizeInBits``, ``signed``,
   ``oneStringValue``, ``zeroStringValue`` and ``characterWidth`` even
   where it gives another, gives way to it. The annotation says nothing
   of child elements, and the Element Description's Tables 4-1 and 4-2
   (pp. 4-18 and 4-19) say how each is inherited, so tcs-xtce follows
   them there. Earlier versions offered the ``--resolve-open`` issue
   ``base-type-merge``, with the readings ``table-rules``, the Element
   Description's tables for attributes and elements alike, and
   ``replace-or-merge``, Yamcs's; each contradicted one of the two
   sources, and both are gone. ``--match-implementation
   base-type-merge:yamcs`` reads types as Yamcs does: what a type gives
   replaces its base type's, elements too, but for a data encoding of
   the same kind, merged part by part, and an empty enumeration list.

   A derived type's data encoding that differs from its base type's,
   apart from its calibrators and transform algorithms, or that it gives
   where its base type has none, is refused as unsupported by default
   (``--resolve-open derived-encoding:reject``), as the schema lets a
   type give one and the Element Description's Table 4-1 doesn't. ``derived-encoding:keep-base``
   ignores it, with a warning, but for its calibrators and transform
   algorithms: its base type's is used, and where its base type has none
   the type has none either. tcs-xtce 0 ignored one that differs, as
   ``keep-base`` does, and refused one where the base type has none;
   ``derived-encoding:tcsxtce-0`` and ``all:tcsxtce-0`` read them so.
   The generated Rust, C and Python and the run-time codec lay the type
   out alike under each.

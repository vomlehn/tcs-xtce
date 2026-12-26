9. .. _reading-contradictory-9:

   **Inheriting a type through** ``baseType`` (`contradictory 9`_).
   tcs-xtce follows the Element Description, which alone says what
   happens to elements, and warns of what a type gives that it can't
   change (see Parameter and argument types under `Supported XTCE`_);
   ``--resolve-open base-type-merge:replace-or-merge`` reads types as Yamcs
   does, and as the schema's "any of which may be redefined" has it for
   attributes. A derived type's ``validRangeAppliesToCalibrated``, for
   one, is its base type's under the Element Description's rules, with a
   warning where it gives another, and its own under
   ``replace-or-merge``, with the ``ValidRange`` or ``ValidRangeSet`` it
   is on.

   By default tcs-xtce refuses a document that relies on this point as
   unsupported (``--resolve-open base-type-merge:reject``); the reading above is
   ``base-type-merge:table-rules``, which ``base-type-merge:tcsxtce-0`` and
   ``all:tcsxtce-0`` give too.

   Under ``table-rules``, a derived type's data encoding that differs
   from its base type's, apart from its calibrators and transform
   algorithms, or that it gives where its base type has none, is refused
   as unsupported by default (``--resolve-open
   derived-encoding:reject``), as the schema lets a type give one and the
   Element Description's Table 4-1 doesn't. ``derived-encoding:keep-base``
   ignores it, with a warning, but for its calibrators and transform
   algorithms: its base type's is used, and where its base type has none
   the type has none either. tcs-xtce 0 ignored one that differs, as
   ``keep-base`` does, and refused one where the base type has none;
   ``derived-encoding:tcsxtce-0`` and ``all:tcsxtce-0`` read them so.
   The generated Rust, C and Python and the run-time codec lay the type
   out alike under each.

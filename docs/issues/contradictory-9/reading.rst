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

   Under ``table-rules``, a choice of readings for a derived type's data
   encoding, ``--resolve-open derived-encoding``, is planned though not
   yet implemented (see `Not implemented`_).

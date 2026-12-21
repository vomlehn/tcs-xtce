8. .. _reading-ambiguous-8:

   **Boolean values written in a document** (`ambiguous 8`_). The
   schema writes a comparison's, an assignment's and a ``NewValue``'s
   value as "boolean=xs:boolean" (XTCE 1.3 schema, ``ComparisonType``,
   line 4697), ``true``, ``false``, ``1`` or ``0``, as the Element
   Description does (660.1-G-2, 3.4.3.2.6, p. 3-9); but a boolean type
   names its values with ``oneStringValue`` and ``zeroStringValue``, and
   its ``initialValue`` "must match either the oneStringValue or the
   zeroStringValue" (XTCE 1.3 schema, ``BooleanDataType``, line 3404).
   The two forms agree on a value that is one of the type's strings and
   the same value as an ``xs:boolean``, as ``true`` is where the type's
   strings are ``true`` and ``false``. Under ``--resolve-open
   boolean-values:either``, tcs-xtce 0's reading, tcs-xtce's own, every
   value written in a document, an ``initialValue`` among them, may take
   either form: the type's ``oneStringValue`` or an ``xs:boolean`` true
   value is true, and otherwise its ``zeroStringValue`` or an
   ``xs:boolean`` false value is false.

   By default tcs-xtce refuses a value that is in one form and not the
   other, or that the two forms give different values, as unsupported
   (``--resolve-open boolean-values:reject``): with the schema's default
   strings, ``True`` and ``False``, that is every value. The reading of
   tcs-xtce 0 is ``boolean-values:either``, which
   ``boolean-values:tcsxtce-0`` and ``all:tcsxtce-0`` give too. A value
   in neither form is an issue under both.

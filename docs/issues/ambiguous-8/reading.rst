8. .. _reading-ambiguous-8:

   **Boolean values written in a document** (`ambiguous 8`_). A
   boolean value takes the form the XTCE schema gives where it is
   written. A comparison's, an assignment's and a ``NewValue``'s value,
   and a Parameter's or Argument's ``initialValue``, is an
   ``xs:boolean``: ``true`` or ``1``, ``false`` or ``0`` (XTCE 1.3
   schema, ``ComparisonType``, line 4697: "boolean=xs:boolean", and lines
   1106, 1364, 1391, 1434, 1691, 2268 and 4651), as the Element
   Description writes it (660.1-G-2, 3.4.3.2.6, p. 3-9). Anything else
   there, one of the type's strings among them, is refused as
   unsupported, naming the form. A boolean type's own ``initialValue``
   is one of its strings, ``oneStringValue`` or ``zeroStringValue``,
   which it "must match" (XTCE 1.3 schema, ``BooleanDataType``, line
   3404), a rule of the schema's appinfo, so anything else is an issue
   in the document; ``True`` and ``False``, where the type gives no
   string, are `reading-contradictory-39`_'s. A value tcs-xtce writes
   itself, as the run-time codec's text of a value, is one of the
   type's strings, read back the same way.

   Why no option there: each of those places says which form the value
   takes, so the two forms never compete. tcs-xtce 0 took either form
   everywhere, the type's strings first (the reading ``either`` of
   ``boolean-values``); where a type's strings are ``xs:boolean``
   literals of the other value, as ``oneStringValue="false"``, that gave
   a result against the text, so it is gone there, and ``all:tcsxtce-0``
   reads those places as above too.

   Only a Member's ``initialValue`` (``MemberType``, line 3680) gives no
   form. There, by default, tcs-xtce refuses a value that is in one form
   and not the other, or that the two forms give different values, as
   unsupported (``--resolve-open boolean-values:reject``): with the
   schema's default strings, ``True`` and ``False``, that is every
   value. Under ``boolean-values:either``, which
   ``boolean-values:tcsxtce-0`` and ``all:tcsxtce-0`` give too, either
   form is taken, the type's strings first. A value in neither form is
   an issue under both.

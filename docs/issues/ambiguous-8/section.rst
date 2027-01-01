.. _ambiguous 8:

Ambiguous 8: Boolean values written in a document
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A comparison's or assignment's value is written "compliant with the XML
schema (xs) type specified for each XTCE type", "boolean=xs:boolean", that
is ``true``, ``false``, ``1`` or ``0``. But a boolean type names its values
with ``oneStringValue`` and ``zeroStringValue``, ``True`` and ``False`` by
default, which ``xs:boolean`` doesn't allow, and its initial value "must
match either the oneStringValue or the zeroStringValue". Which form a
value written in a document takes is left open.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: "boolean=xs:boolean" in the annotations of
  ``ComparisonType``'s ``value`` (lines 4695 and 4697),
  ``ArgumentAssignmentType``'s ``argumentValue`` (lines 1362 and 1364) and
  ``ParameterToSetType``'s ``NewValue`` (lines 2266 and 2268);
  ``BooleanDataType`` (line 3396): ``oneStringValue`` (line 3408) and
  ``zeroStringValue`` (line 3413), defaults ``True`` and ``False``, and
  ``initialValue``'s appinfo (line 3404): "Initial value must match either
  the oneStringValue or the zeroStringValue"; the same in
  ``ArgumentBooleanDataType`` (lines 3371, 3379, 3383 and 3388).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``ComparisonType`` (lines 4421 and 4423),
  ``ArgumentAssignmentType`` (lines 1325 and 1327), ``ParameterToSetType``
  (lines 2202 and 2204), ``BooleanDataType`` (lines 3243, 3251, 3255 and
  3260).
* XTCE 1.1 specification: 7.1.2.1, "ParameterTypeSet", Figure 7.3, p. 8:
  "-oneStringValue=True"; A.2, "Schema Text", p. 58, reprints the 1.1
  schema's attributes.
* XTCE 1.1 schema: ``BooleanDataType`` (line 1995): the initial-value
  appinfo (line 2004), ``oneStringValue`` (line 2007) and
  ``zeroStringValue`` (line 2008); ``ComparisonType`` (lines 2397 and 2399)
  says the value "needs to be converted to a type matching the Parameter",
  with no rule for booleans.
* 660.1-G-2: 3.4.3.2.6, "value Attribute", p. 3-9: "For Boolean,
  xsd:boolean is used"; 4.3.2.4.7.2, "oneStringValue Attribute", p. 4-98:
  "default is 'true'", where the schema's default is ``True``.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 8 in the manual
<tcs-xtce.html#reading-ambiguous-8>`__.

Where the value is written settles its form: the XTCE 1.3 schema writes a
comparison's, an assignment's, a ``NewValue``'s and a Parameter's or
Argument's ``initialValue`` as an ``xs:boolean`` (lines 1106, 1364, 1391,
1434, 1691, 2268, 4651 and 4697), as the Element Description does
(3.4.3.2.6, p. 3-9), and a boolean type's own ``initialValue`` as one of
its strings, by the rule its appinfo gives (line 3404). Only a Member's
``initialValue`` (``MemberType``, line 3680) gives no form, and stays
open.

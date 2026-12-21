.. _undefined 53:

Undefined 53: How an array's or an aggregate's JSON ``initialValue`` is read
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

XTCE 1.3 gives an array's or an aggregate's ``initialValue`` in "JSON
syntax" or "JSON style notation", with two examples, ``[1, 3, 4]`` and
``{"member1": 1, "member2": "foo"}``, and says how the levels take
precedence: a ``Member``'s own ``initialValue`` over its aggregate
type's, an array type's over its element type's, and a parameter's or
argument's over its type's. It leaves open:

* how each element or member is written inside the JSON: whether as the
  JSON value of its kind (a number, ``true`` or ``false``, a string) or
  as a string in the form XTCE gives a single value of the type, and so
  how an enumeration, binary data and a time are written;
* whether the JSON must give exactly as many elements as the array has;
* what a member the JSON leaves out starts with, and whether a name the
  aggregate doesn't have, or one given twice, is allowed;
* how a parameter's or argument's own JSON, which "takes precedence over
  an initial value given in the data type", combines with a ``Member``'s
  own ``initialValue``, which takes precedence over the aggregate type's;
* which JSON: "JSON style notation" may mean something looser than RFC
  8259, such as single quotes or trailing commas.

The 1.2 schema has no ``initialValue`` on an array or an aggregate type,
and its parameter's and argument's annotations don't mention arrays or
aggregates.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ParameterType``'s ``initialValue`` (lines 1104 and
  1106) and ``ArgumentType``'s (lines 1689 and 1691): "arrays using JSON
  syntax (e.g. '[1, 3, 4]', and aggregates using JSON syntax
  '{"member1": 1, "member2": "foo"}' ). Values must not exceed the
  characteristics for the data type or this is a validation error.
  Takes precedence over an initial value given in the data type";
  ``AggregateDataType``'s (lines 3176 and 3178): "using JSON style
  notation ... When Member elements provide initialValue attributes,
  they take precedence over these"; ``ArrayDataTypeType``'s (lines 3195
  and 3197): "using JSON style array notation (e.g. [1, 2, 3]) ... When
  provided here, the initialValue attributes in the type definition
  specified in attribute arrayTypeRef are ignored"; ``MemberType``'s
  (lines 3678 and 3680): "Will overwrite an initial value defined for the
  ParameterType or ArgumentType".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: no JSON; ``ParameterType``'s ``initialValue`` (lines
  1067 and 1069) and ``ArgumentType``'s (line 1630) list scalar forms
  only.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: not addressed.
* 660.1-G-2: 4.3.3.4, "initialValue Attribute", p. 4-125: "Any supplied
  initialValue should be interpreted as a format compatible with the
  referenced ParameterType"; 4.3.2.4.11.1, "General", p. 4-110: the
  aggregate "has a number of new elements related to documentation and
  initial value", and no more.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 53 in the manual
<tcs-xtce.html#reading-undefined-53>`__.

Differences between XTCE versions that bear on it: `1213-093
<xtce-version-differences.html#v1213-093>`__.

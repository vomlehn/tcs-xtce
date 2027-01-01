.. _contradictory 9:

Contradictory 9: Inheriting a type through ``baseType``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema says a derived type inherits "all the attributes" of its
``baseType``, "any of which may be redefined", and says nothing of child
elements. The Element Description says that a child may inherit or redefine
some elements and attributes and not others; that a ``DataEncoding``, apart
from its calibrators, can't be changed; that a ``ContextAlarmList`` and an
``AncillaryDataSet`` are prefixed to the parent's; that enumerations may
only be added; and that a child given its own ``sizeInBits``, ``signed``,
``validRangeAppliesToCalibrated``, ``oneStringValue`` or
``zeroStringValue`` still gets the parent's. Under the schema the child's
attribute wins; under the Element Description the parent's does.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``BaseDataType`` (line 3203), its ``baseType``
  attribute (line 3238), annotation (line 3241): "will inherit all the
  attributes from the baseType any of which may be redefined in this type
  definition"; the same in ``ArgumentBaseDataType`` (lines 3247, 3282 and
  3285).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotation, ``BaseDataType`` (lines 3050, 3085
  and 3088) and ``ArgumentBaseDataType`` (lines 3094, 3129 and 3132).
* XTCE 1.1 specification: not addressed in its text; A.2 "Schema Text",
  p. 56, reprints the schema's annotation.
* XTCE 1.1 schema: the same annotation, ``BaseDataType`` (line 1919), its
  ``baseType`` attribute (lines 1940 and 1942); there is no
  ``ArgumentBaseDataType``.
* 660.1-G-2: 4.3.2.2.3.1, "General" (of "baseType Attribute"), pp. 4-17
  and 4-18: "Only certain elements and attributes may be overridden or
  inherited by the child" and "Empty or unspecified content does not
  override explicit content"; 4.3.2.2.3.2, "Common ParameterType
  Inheritance Rules", Table 4-1, p. 4-18: ``DataEncodings`` "cannot be
  overridden or changed by the child. The calibrator elements can be set
  or overridden by the child", and "If the parent has no DataEncoding,
  the child cannot specify a DataEncoding", ``AncillaryDataSet`` "Child's
  content prefixed to parent's content", ``ContextAlarmList`` "The
  child's content is prefixed to the parent's content"; 4.3.2.2.3.3.1,
  "General", Table
  4-2, p. 4-19: ``EnumerationList`` "The child may add enumerations that
  are prefixed to the parent's", and for ``sizeInBits``, ``signed``,
  ``validRangeAppliesToCalibrated``, ``oneStringValue`` and
  ``zeroStringValue`` "The child gets the parent's value even if it
  specifies a different value."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 9 in the manual
<tcs-xtce.html#reading-contradictory-9>`__.

Why no option: the schema's annotation, the one normative statement on
the point, speaks of attributes, the XSD's word for XML attributes, and
lets a derived type redefine any of them; so a derived type's own
attributes win, and the rows of the Element Description's Table 4-2 that
say otherwise for ``sizeInBits``, ``signed``, ``oneStringValue``,
``zeroStringValue`` and ``characterWidth`` give way to it. The
annotation says nothing of child elements, which the Element
Description's Tables 4-1 and 4-2 settle, and tcs-xtce inherits them as
the tables say. ``--match-implementation base-type-merge:yamcs`` reads
types as Yamcs does instead.

Beside it is ``--resolve-open derived-encoding``, for a data encoding
the Element Description's Table 4-1 doesn't let a derived type give,
with the resolutions ``reject`` (a
derived type whose data encoding differs from its base type's, apart
from its calibrators and transform algorithms, or that gives one where
its base type has none, is refused), the default, and ``keep-base``
(the derived type's data encoding is ignored but for its calibrators and
transform algorithms: its base type's is used, and where the base type
has none, the derived type has none either).

.. _contradictory 75:

Contradictory 75: Where a base meta-command's parameters to set go
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The specification and the schemas say a derived meta-command's
parameters to set are "appended to the Base Command list", after the
base's, and say nothing of two for the same parameter. The Element
Description says they are "prefixed to" the base's, and that the derived
command's for the same parameter "overrides the parent's". The two give
a different order, and a different list where both set one parameter.

Locations:

* XTCE 1.3 specification: 6.1.3.2.9, "ParameterToSetList", p. 15: "New
  Parameters to Set are appended to the Base Command list."
* XTCE 1.3 schema: ``ParameterToSetListType`` (lines 2280 and 2282):
  "Appended to the Base Command list".
* XTCE 1.2 specification: the same, 6.1.3.2.9, p. 15.
* XTCE 1.2 schema: the same, lines 2216 and 2218.
* XTCE 1.1 specification: the same, 7.1.3.2.8, p. 17.
* XTCE 1.1 schema: the same, lines 1179 and 1181.
* 660.1-G-2: 4.4.5.2.3.4, Table 4-20, "MetaCommand Inheritance Rules",
  p. 4-165: ``ParameterToSetList``, "Child's content prefixed to parent's
  content if present. If the @parameterRef is the same, the child's
  overrides the parent's."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 75 in the manual
<tcs-xtce.html#reading-contradictory-75>`__.

Why no option: the specification and the schema agree on appending; the
Element Description settles the override, of which they say nothing.

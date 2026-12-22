.. _contradictory 37:

Contradictory 37: Table 4-1's ``@initialValue`` row
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The Element Description's Table 4-1, of what a type derived through
``baseType`` inherits, gives the row for ``@initialValue`` the rule "The
child overrides parent's shortDescription if supplied", where the row
above says ``@shortDescription`` is "Not inherited by child". Read as
being about ``initialValue``, the row agrees with the schema, under which
a type inherits all its base type's attributes and may redefine any of
them; read as written, it contradicts the row above and says nothing of
``initialValue``. See also `contradictory 9`_.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``BaseDataType``'s ``baseType`` (line 3238), its
  annotation (line 3241): "will inherit all the attributes from the
  baseType any of which may be redefined in this type definition"; the
  same for ``ArgumentBaseDataType`` (line 3282).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same annotation, ``BaseDataType``'s ``baseType``
  (line 3085) and ``ArgumentBaseDataType``'s (line 3129).
* XTCE 1.1 specification: Annex A.2, Schema Text, p. 56, ``baseType``:
  "will inherit all the attributes from the baseType any of which may be
  redefined in this type definition."
* XTCE 1.1 schema: the same annotation, ``BaseDataType``'s ``baseType``
  (lines 1940 and 1942).
* 660.1-G-2: 4.3.2.2.3.2, Common ParameterType Inheritance Rules, p.
  4-18, Table 4-1: "@shortDescription Not inherited by child." and
  "@initialValue The child overrides parent's shortDescription if
  supplied; otherwise, the child gets the parent's content if it is
  present."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 37 in the manual
<tcs-xtce.html#reading-contradictory-37>`__.

Why no option: the row's rule is a copy of the row above it; read as being about
``initialValue``, it agrees with the schema, under which a derived type inherits
every attribute of its base type and may redefine any of them (XTCE 1.3 schema,
line 3241).

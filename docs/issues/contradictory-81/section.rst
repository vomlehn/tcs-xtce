.. _contradictory 81:

Contradictory 81: How an argument type's ``ValidRangeSet`` inherits
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An ``IntegerArgumentType`` or ``FloatArgumentType`` with a ``baseType``
may give a ``ValidRangeSet`` where its base type has one too. The Green
Book says two things of it, in one paragraph:

* Its ranges replace the base type's: argument types inherit as
  parameter types do, and Table 4-2 has a parameter type's
  ``ValidRange`` override its base type's, unless it is empty.
* Its ranges come before the base type's: the same paragraph names the
  ``ValidRangeSet`` as a difference, "Child items are to be prefixed to
  any parent content".

The XTCE 1.1 schema suggests a third: an argument type's
``ValidRangeSet`` is "Used to further bound argument values inside the
ValidRange for the overall Data Type", so that its ranges are bounded by
the base type's, a value being valid only where it lies in both.

The three differ wherever both types have ranges: replaced, a value in
the base type's ranges and not in the derived type's is invalid;
prefixed, it is valid; bounded, a value in the derived type's ranges and
not in the base type's is invalid too.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: not addressed; ``IntegerArgumentType`` (line 1974)
  and ``FloatArgumentType`` (line 1958) have a ``ValidRangeSet``, and
  ``ArgumentBaseDataType``'s ``baseType`` (line 3282) says only, of every
  type, that it "will inherit all the attributes from the baseType any of
  which may be redefined in this type definition".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: not addressed; the same, ``FloatArgumentType`` (line
  1894) and ``IntegerArgumentType`` (line 1910), and ``baseType`` (line
  1940).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: bounded, though not said for a ``baseType``:
  ``IntegerArgumentType`` (line 896) and ``FloatArgumentType`` (line
  918) have a ``ValidRangeSet`` whose annotation (lines 903 and 925)
  says it is "Used to further bound argument values inside the
  ValidRange for the overall Data Type".
* 660.1-G-2: replaced: 4.4.4.2, "ArgumentType Inheritance", p. 4-161:
  "ArgumentType inheritance behaves in a similar way to ParameterType
  inheritance (see 4.3.2.2.3)", whose Table 4-2, "Specific ParameterType
  Inheritance Rules", p. 4-19, for ``IntegerParameterType/ValidRange``
  and ``FloatParameterType/ValidRange``: "The child overrides the
  parent's if supplied; otherwise, ... An empty ValidRange cannot
  override one with content". Prefixed: the same 4.4.4.2, its second
  difference: "FloatArgumentType and IntegerArgument have a ValidRangeSet
  element. Child items are to be prefixed to any parent content, or the
  child gets the parent's content if it is not specified."
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

Partly settled: the XTCE 1.1 reading, that an argument type's ranges
further bound its base type's, is none in 1.2 and 1.3, whose argument
ranges "define the universe of valid values" (XTCE 1.3 schema, line
3804). Whether they replace the base type's ranges or come before them
stays open.

tcs-xtce's reading: `contradictory 81 in the manual
<tcs-xtce.html#reading-contradictory-81>`__.

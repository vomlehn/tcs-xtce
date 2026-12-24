.. _incomplete 32:

Incomplete 32: A string type's width without characterWidth
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A string type's ``characterWidth`` says how many bits each of its
characters takes in the engineering value: 8, 16 or 32. The schemas make
the attribute optional and give it no default, and the specification
doesn't mention it, so neither says what width a string type without one
has. The XTCE 1.2 and 1.3 schemas' annotation calls the attribute an
optional hint, and says that a tolerant implementation makes its data
types big enough for every character. The Element Description settles
the point: where the attribute is left out, the type is taken to hold
the whole of Unicode.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ArgumentStringDataType`` and ``StringDataType``,
  their ``characterWidth`` (lines 3734 and 3765), with no default, and
  their annotation; ``CharacterWidthType`` (line 3885): 8, 16 or 32.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same attributes (lines 3581 and 3608), without
  an annotation; ``CharacterWidthType`` (line 3724).
* XTCE 1.1 specification: not addressed beyond its class diagram, which
  names the attribute, and A.2, "Schema Text", which reprints the 1.1
  schema.
* XTCE 1.1 schema: ``StringDataType``'s ``characterWidth`` (line 2136),
  8 or 16, with no default.
* 660.1-G-2: 4.3.2.4.2.5, "CharacterWidth Attribute", p. 4-69: where it
  is unspecified, the type is assumed to hold the entire Unicode set.

tcs-xtce's reading: `incomplete 32 in the manual
<tcs-xtce.html#reading-incomplete-32>`__.

Why no option: the specification and the schemas leave the point open,
and the Element Description settles it, so tcs-xtce follows it (`where
the Element Description settles a point
<tcs-xtce.html#where-the-element-description-settles-a-point>`__). A
proposal that the schema state the default is to go to the XTCE
committee.

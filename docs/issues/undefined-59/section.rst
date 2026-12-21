.. _undefined 59:

Undefined 59: What it is to interpret an element
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The specification's conformance clause asks compliant software to
"interpret and/or generate" the elements the schema requires, and fully
compliant software any compliant database, but doesn't say what
interpreting is. For an element that tells a ground system what to do,
such as a transmission constraint or an interlock, it may mean acting on
it, or only reading and understanding it, leaving the acting to other
software.

Locations:

* XTCE 1.3 specification: clause 2, "Conformance", p. 1: "Fully compliant
  implementing software will interpret and/or generate any databases
  compliant with this specification. Compliant implementing software will
  interpret and/or generate all database elements required by the
  schema."
* XTCE 1.3 schema: not addressed.
* XTCE 1.2 specification: the same, clause 2, p. 1.
* XTCE 1.2 schema: not addressed.
* XTCE 1.1 specification: clause 2, "Conformance", p. 1.
* XTCE 1.1 schema: not addressed.
* 660.1-G-2: not addressed.
* 660.0-B-2: not addressed.

tcs-xtce's reading: `undefined 59 in the manual
<tcs-xtce.html#reading-undefined-59>`__.

Why no option: nothing tcs-xtce encodes, decodes or refuses depends on what
interpreting means, as it acts on no element that tells a ground system what to
do; an option would select nothing it does.

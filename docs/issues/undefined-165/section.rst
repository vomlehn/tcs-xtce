.. _undefined 165:

Undefined 165: An XTCE 1.2 discrete lookup that no condition matches
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``DiscreteLookupList`` gives the value of the first ``DiscreteLookup``
whose condition is true. XTCE 1.2 doesn't say what it gives when none is
true, so a size, a location or a count taken from it is then unknown.
XTCE 1.3 adds a required ``defaultValue`` for that case. (XTCE 1.1's
lookup list, too, had no default and said nothing of the case.)

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``DiscreteLookupListType`` (line 4786), its annotation
  (line 4788): "the first condition to be true returns the value
  associated with it"; ``defaultValue`` (lines 4797 and 4799), required:
  "In the event that no lookup condition evaluates to true, then this
  value will be used." ``ArgumentDiscreteLookupListType`` (line 1468), the
  same (``defaultValue``, lines 1479 and 1481).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: ``DiscreteLookupListType`` (line 4512), the same
  annotation (line 4514), with no ``defaultValue``;
  ``ArgumentDiscreteLookupListType`` (line 1431), the same.
* XTCE 1.1 specification: not addressed in its text; A.2, "Schema Text",
  p. 67, reprints the 1.1 lookup list.
* XTCE 1.1 schema: ``IntegerValueType``'s ``DiscreteLookupList`` (line
  2630): "Use the first match found", with no default.
* 660.1-G-2: 3.4.5.4, "DiscreteLookupList Element", p. 3-20: "The value
  from the first true condition is returned"; nothing on a list where no
  condition is true.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

Partly settled: no text supplies a value where no condition is true, so
every reading that supplies one (0, or the first or last lookup's value)
has no source; what follows from having no value stays open.

tcs-xtce's reading: `undefined 165 in the manual
<tcs-xtce.html#reading-undefined-165>`__.

Differences between XTCE versions that bear on it: `1213-047
<xtce-version-differences.html#v1213-047>`__.

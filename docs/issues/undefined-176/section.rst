.. _undefined 176:

Undefined 176: A packet that holds another value of a constant parameter
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A parameter whose ``ParameterProperties`` give ``dataSource="constant"``
may be placed by a container entry, and its value then read from each
packet of that container (`undefined 170`_ explains why such a parameter
is no part of that point). Its ``initialValue`` gives the value it has
before any packet. Nothing says what a packet means whose bits give the
parameter a value other than the one it has: whether that value is wrong
and the packet to be refused, whether it replaces the current value, as
a telemetered parameter's value would, or whether it is delivered for
that packet alone while the current value stays as it was.

The schema's annotation of ``TelemetryDataSourceType`` says a constant
parameter is one used as a constant in the system, giving a vehicle's
identifier as an example. The annotation of ``readOnly`` says a constant
parameter should be read-only, and that an implementation may enforce
that; read-only there is about users and applications that set values,
not about the packets that carry it. The Green Book's description of the
attribute calls a constant "an unchanging telemetered value". Neither
says what happens when a packet does change it. The specification says
nothing of ``dataSource``.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ParameterPropertiesType``'s ``dataSource`` (line
  1070) and ``readOnly`` (line 1075), whose annotations name the constant
  source; ``TelemetryDataSourceType`` (lines 1261-1271), whose annotation
  defines it; ``Parameter``'s ``initialValue`` (line 1104).
* XTCE 1.2 specification and schema: the same (``dataSource``, line 1033;
  ``readOnly``, line 1038; ``TelemetryDataSourceType``, line 1224;
  ``initialValue``, line 1067).
* 660.1-G-2: 4.3.3.6, "dataSource Attribute", p. 4-127: ``constant`` as
  "an unchanging telemetered value".
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 176 in the manual
<tcs-xtce.html#reading-undefined-176>`__.

The point is open, with ``--resolve-open constant-changed``:
``runtime-error`` (the default) fails the decoding of such a packet,
naming the parameter, the packet's value and the current value;
``update`` takes the packet's value, as tcs-xtce 0 did, which never read
``dataSource``. Yamcs delivers the packet's value and keeps the first
value as the current one (``--match-implementation
constant-changed:yamcs``). Until tcs-xtce keeps a table of current values,
which is designed but not yet built, a constant's current value is its
``initialValue``; a constant with none has no current value, and
``--resolve-open constant-no-initial`` says whether it is refused
(``reject``, the default) or delivered unchecked (``unchecked``).

Text to add, for a committee proposal: the annotation of
``TelemetryDataSourceType`` should say whether a packet may give a
constant parameter a value other than its current one, and if it may,
whether that value replaces the current one; the Green Book's 4.3.3.6
should say the same.

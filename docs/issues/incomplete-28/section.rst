.. _incomplete 28:

Incomplete 28: A ``readOnly`` parameter in a ``ParameterToSet``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A parameter whose ``readOnly`` is true may be set only by its data
source, the XTCE 1.2 and 1.3 schemas say, and the Element Description
says that nothing may override its value once its values have started
to come. Neither says whether a meta-command's ``ParameterToSet``, which
sets a parameter when the command reaches a stage, or the commanding
system that carries it out, counts as the parameter's data source; nor
whether such a set may come before the parameter's first value, which
the schema refuses to all but the data source at every time and the
Element Description speaks of only after that value. Both address who
may set such a parameter, and leave these cases unsaid.

A tool may refuse a document whose ``ParameterToSet`` names a parameter
whose ``readOnly`` is true, accept the document and refuse each such set
when it is to be made, or allow such a set until the parameter's first
value has come.

Locations:

* XTCE 1.3 specification: not addressed; 6.1.3.2.9,
  "ParameterToSetList", p. 15, says nothing of ``readOnly``.
* XTCE 1.3 schema: ``ParameterPropertiesType``'s ``readOnly`` (line
  1075), whose annotation (line 1077) says such a parameter is not
  settable "by users and applications/services that do not represent
  the data source itself"; ``ParameterToSetListType`` (line 2280), which
  says nothing of it.
* XTCE 1.2 specification: not addressed; the same section, p. 15.
* XTCE 1.2 schema: the same annotation, of ``readOnly`` (line 1038);
  ``ParameterToSetListType`` (line 2216).
* XTCE 1.1 specification: not addressed; 7.1.3.2.8, p. 17.
* XTCE 1.1 schema: ``readOnly`` (line 648), whose annotation calls such
  a parameter "constant and non-settable"; ``ParameterToSetList`` (line
  1179).
* 660.1-G-2: 4.3.3.7, "readOnly Attribute", p. 4-127: no user or system
  process may override the value "once the item has started to be
  received"; 4.4.5.3.7, "ParameterToSetList Element", p. 4-178, which
  says nothing of it.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `incomplete 28 in the manual
<tcs-xtce.html#reading-incomplete-28>`__, ``--resolve-open
read-only-set``, whose only resolution is ``reject``: a document whose
``ParameterToSet`` names a parameter whose ``readOnly`` is true is
refused when it is read. The other two readings above are not offered,
as the user decided (2026-12-25) that neither is reasonable: the XTCE
1.3 schema's annotation of ``readOnly`` (line 1077) makes such a
parameter non-settable by anything that does not represent its data
source, and a command's ``ParameterToSet`` does not.

Differences between XTCE versions that bear on it: `1112-593
<xtce-version-differences.html#v1112-593>`__.

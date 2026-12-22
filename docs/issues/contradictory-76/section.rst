.. _contradictory 76:

Contradictory 76: How a block's step gives argument values
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schemas give a ``MetaCommandStep`` its values in an
``ArgumentAssignmentList`` of ``ArgumentAssignment`` elements, each with
``argumentName`` and ``argumentValue``. The Element Description's
example gives them in an ``ArgumentList`` of ``Argument`` elements, each
with ``name`` and ``value``: XTCE 1.1's form, which the XTCE 1.2 and 1.3
schemas don't allow.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``MetaCommandStepType`` (line 2028), whose only
  element is ``ArgumentAssignmentList``.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, line 1964.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``MetaCommandStep`` (line 167), whose only element is
  an ``ArgumentList`` (line 170) of ``Argument`` elements (line 173), each
  with a ``name`` and a ``value``: the Element Description's form.
* 660.1-G-2: 4.4.5.4.3, "BlockMetaCommand Element", pp. 4-180 and 4-181:
  ``<xtce:ArgumentList><xtce:Argument value="ON" name="ValveState"/>``.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `contradictory 76 in the manual
<tcs-xtce.html#reading-contradictory-76>`__.

Why no option: a document must validate with the schema (XTCE 1.3, 6.3, p. 16),
which has only the ``ArgumentAssignmentList`` (XTCE 1.3 schema,
``MetaCommandStepType``, line 2033), so the example's form is invalid, with
nothing to read; tcs-xtce's refusal already says what to write.

Differences between XTCE versions that bear on it: `1112-447
<xtce-version-differences.html#v1112-447>`__, `1112-448
<xtce-version-differences.html#v1112-448>`__, `1112-449
<xtce-version-differences.html#v1112-449>`__, `1112-450
<xtce-version-differences.html#v1112-450>`__, `1112-451
<xtce-version-differences.html#v1112-451>`__, `1112-452
<xtce-version-differences.html#v1112-452>`__.

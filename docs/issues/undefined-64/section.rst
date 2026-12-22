.. _undefined 64:

Undefined 64: The ``initialValue`` of a repeated parameter or argument
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An entry with a ``RepeatEntry`` reports the same parameter or argument
more than once, and a parameter or argument may have an
``initialValue``, its own or its type's. Nothing says what the copies
start with: each the ``initialValue``; only the first, the others
nothing; or whether the ``initialValue`` is allowed at all on a repeated
entry. Nor, where another value gives the ``Count``, how many copies
there are before that value is decoded. The ``RepeatEntry`` annotation
says the copies have "the same physical meaning" but are not to be
"construed to be equivalent to arrays", while the ``initialValue`` is
given for one value of the type.

The same holds of a ``ContainerRefEntry`` with a ``RepeatEntry``: the
container it names is included several times, and the parameters or
arguments of its entries may have ``initialValue`` attributes. Nothing
says whether every copy of the container starts with them, only the
first, or none, so a command that includes such a container repeatedly
has no stated starting value for the copies its program leaves unset.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``SequenceEntryType``'s ``RepeatEntry`` (lines 682 and
  684): "When an entry repeats, it effectively specifies that the same
  entry is reported more than once in the container and has the same
  physical meaning. This should not be construed to be equivalent to
  arrays"; ``ArgumentSequenceEntryType``'s (lines 719 and 721), the
  same; ``RepeatType`` (lines 5549 and 5551): "how an Entry is
  identically repeated", and its ``Count`` (lines 5554 and 5556), "either
  fixed or dynamic"; ``ArgumentRepeatType`` (line 5566).
  ``ParameterType``'s ``initialValue`` (lines 1104 and 1106) and
  ``ArgumentType``'s (lines 1689 and 1691), which give one value of the
  type and say nothing of repeats. ``ContainerRefEntryType`` (line 496)
  extends ``SequenceEntryType``, and ``ArgumentContainerRefEntryType``
  (line 311), a command container's ``ContainerRefEntry`` (line 1819),
  extends ``ArgumentSequenceEntryType``: both take the same
  ``RepeatEntry``, and say nothing of the included entries' initial
  values.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same ``RepeatEntry`` annotations (lines 645 and
  647, 682 and 684); ``RepeatType`` (lines 5194 and 5196);
  ``ParameterType``'s ``initialValue`` (lines 1067 and 1069) and
  ``ArgumentType``'s (line 1630).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``SequenceEntryType``'s ``RepeatEntry`` (lines 385 and
  387): "May be used when this entry repeats itself in the sequence
  container"; ``RepeatType`` (lines 2913 and 2915); an ``initialValue``
  only on types, such as ``IntegerDataType``'s (lines 2078 and 2080), and
  on a ``MetaCommand``'s ``Argument`` (lines 994 and 996).
* 660.1-G-2: not addressed; 4.3.3.4, "initialValue Attribute", p. 4-125,
  and 4.3.4.8.10.3.1, "General" (of "RepeatEntry"), p. 4-148, each speak
  of its own element only.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `undefined 64 in the manual
<tcs-xtce.html#reading-undefined-64>`__.

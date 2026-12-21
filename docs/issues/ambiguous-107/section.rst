.. _ambiguous 107:

Ambiguous 107: Values for the copies of a repeated entry
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An entry with a ``RepeatEntry`` appears in the packet as many times as
its ``Count`` says, whether that is fixed or another value gives it, in
telemetry and in commands alike. Whoever encodes such a packet has to
give the copies their values, and the documents can be read two ways:
the copies are values of their own, one for each copy, or they are one
value repeated, the same in every copy. The schema says the same entry
is "reported more than once" and that the ``RepeatType`` describes how
an entry is "identically repeated", which reads as one value written
again as readily as one layout used again; it also says the copies are
not to be taken as an array. The Green Book calls them super-sampled
values, samples taken over time, which suggests a value for each copy,
but it is not normative. Decoding gives each copy the bits it holds
under either reading; only encoding differs.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``SequenceEntryType``'s ``RepeatEntry`` (lines 682 and
  684): "the same entry is reported more than once in the container and
  has the same physical meaning. This should not be construed to be
  equivalent to arrays"; ``ArgumentSequenceEntryType``'s (lines 719 and
  721), the same; ``RepeatType`` (lines 5549 and 5551): "how an Entry is
  identically repeated"; ``ArgumentRepeatType`` (line 5566).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same ``RepeatEntry`` annotations (lines 645 and
  647, 682 and 684); ``RepeatType`` (lines 5194 and 5196), which gives
  only a count of repeated structures.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``SequenceEntryType``'s ``RepeatEntry`` (lines 385 and
  387), which says only that the entry repeats itself; ``RepeatType``
  (lines 2913 and 2915).
* 660.1-G-2: 4.3.4.8.10, "EntryList", p. 4-140, and 4.3.4.8.10.3.1,
  "General" (of "RepeatEntry"), p. 4-148, describe a repeated entry as a
  super-sampled or super-commutated parameter, its copies "samples of
  the same memory location over time"; 5.3.3, "RepeatEntry", p. 5-7,
  says the same of a parameter or container. None says what an encoder
  is given for the copies.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `ambiguous 107 in the manual
<tcs-xtce.html#reading-ambiguous-107>`__.

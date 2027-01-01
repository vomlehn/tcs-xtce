.. _contradictory 60:

Contradictory 60: A message's container and its ``BaseContainer``
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema says a message's ``ContainerRef`` "should point to ROOT
container that will describe an entire packet/minor frame". The Element
Description lets it name any container: "It does not matter if the
container is abstract or has a BaseContainer; those items should be
ignored for Message." A message that names a derived container has its
base's entries under the schema's reading, as every derived container
does, and not under the Element Description's.

Locations:

* XTCE 1.3 specification: 6.1.2.4, "MessageSet", p. 10: "Messages are
  an alternative method of uniquely identifying containers within a
  Service".
* XTCE 1.3 schema: ``MessageType`` (line 766), its ``ContainerRef``
  (line 771) and annotation (line 773).
* XTCE 1.2 specification: as XTCE 1.3, 6.1.2.4, p. 10.
* XTCE 1.2 schema: the same, ``MessageType`` (line 729), ``ContainerRef``
  (lines 734 and 736).
* XTCE 1.1 specification: 7.1.2.4, "MessageSet", p. 11, the same.
* XTCE 1.1 schema: ``Message`` (line 236), ``ContainRef`` (lines 242 and
  244), the same annotation.
* 660.1-G-2: 4.3.5, "MessageSet", p. 4-155, as quoted.
* 660.0-B-2: as XTCE 1.2, p. 20, and through Annex A, the XTCE 1.2
  schema.

tcs-xtce's reading: `contradictory 60 in the manual
<tcs-xtce.html#reading-contradictory-60>`__.

Why no option: the specification and schema give any derived container
its bases' entries and criteria (XTCE 1.3 specification, 6.1.2.3.1, p.
14; schema, ``BaseContainerType``, line 444), and nothing normative makes
a message an exception, so tcs-xtce takes a message's container with its
bases. The Element Description's "should be ignored for Message" (4.3.5,
p. 4-155; 4.5.1, p. 4-182) conflicts with that, and the normative text
wins.

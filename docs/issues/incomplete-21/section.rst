.. _incomplete 21:

Incomplete 21: Where a message's ``MatchCriteria`` find their values
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``Message`` picks out its container by its ``MatchCriteria``, which
XTCE 1.3 says compare "elements in a container", and the Element
Description says identify "the items of interest in a BaseContainer",
while a message's container's base "should be ignored". Where messages
told apart by one parameter have different containers, each laying the
parameter out itself, nothing says where the criteria find it: in each
message's own container, decoding the packet by each in turn, or at one
place in a base container all their containers share.

Locations:

* XTCE 1.3 specification: 6.1.2.4, "MessageSet", p. 10: messages are
  "an alternative method of uniquely identifying containers within a
  Service", their criteria comparing "elements in a container".
* XTCE 1.3 schema: ``MessageType`` (line 766), its ``MatchCriteria``
  (line 770) and ``ContainerRef`` (line 771).
* XTCE 1.2 specification: as XTCE 1.3, 6.1.2.4, p. 10.
* XTCE 1.2 schema: ``MessageType`` (line 729), the same.
* XTCE 1.1 specification: 7.1.2.4, "MessageSet", p. 11, the same.
* XTCE 1.1 schema: ``Message`` (line 236), the same.
* 660.1-G-2: 4.3.5, "MessageSet", p. 4-155, as quoted.
* 660.0-B-2: as XTCE 1.2, p. 20, and through Annex A, the XTCE 1.2
  schema.

Related: `contradictory 60`_, whether a message's container keeps its
base's entries, and `undefined 24`_, which of several matches wins.

tcs-xtce's reading: `incomplete 21 in the manual
<tcs-xtce.html#reading-incomplete-21>`__.

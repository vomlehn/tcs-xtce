.. _contradictory 61:

Contradictory 61: The inheritance example's abstract packet
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema says an abstract container is "not instantiated" and that "an
instance of it cannot itself be created", and the Element Description's
own rule is "Abstract containers do not create concrete instances"; yet
its inheritance example marks ``MyPacket1`` ``abstract="true"`` and says
the construction "constructs a packet with the three entries: ID,
Length, and Volt", and its Figure 4-91 draws ``MyPacket1`` as a plain
container. Read by the schema, the example makes no packet.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``SequenceContainerType`` (line 641), its annotation
  (line 643); ``abstract`` (lines 659 and 661).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 604 and 606, and 622 and 624.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: ``SequenceContainerType``'s annotation (line 323),
  ``abstract`` (line 351).
* 660.1-G-2: 4.3.4.9.5.2, "Inheritance Rules", p. 4-152, rule e);
  4.3.4.9.5.3, "Inheritance Example", pp. 4-153 and 4-154, and Figure
  4-91.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

Why no option: the schema, XTCE's normative part (XTCE 1.3, clause 2, p.
1, and 6.3, p. 16), says an abstract container or meta-command is not
instantiated (XTCE 1.3 schema, lines 661 and 2102), as the Element
Description's inheritance rules do; only its inheritance example makes
one a packet.

tcs-xtce's reading: `contradictory 61 in the manual
<tcs-xtce.html#reading-contradictory-61>`__.

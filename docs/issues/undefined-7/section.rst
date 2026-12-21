.. _undefined 7:

Undefined 7: Containers that don't end on an octet boundary
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A container's size is the sum of its entries' sizes in bits, or its
``BinaryEncoding``'s ``SizeInBits``, and need not be whole octets. XTCE
doesn't say whether such a container is padded to an octet boundary, or
with what.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: not addressed; ``ContainerType``'s ``BinaryEncoding``
  (lines 472 and 474): "provide the size (when it can't be derived)".
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: not addressed; ``ContainerType``'s ``BinaryEncoding``
  (lines 435 and 437), the same annotation.
* XTCE 1.1 specification: not addressed; Annex A, p. 25, the same
  annotation.
* XTCE 1.1 schema: not addressed; ``ContainerType``'s ``BinaryEncoding``
  (lines 312 and 314), the same annotation.
* 660.1-G-2: not addressed. 4.3.4.8.1, "General", p. 4-138: "The size of
  a container is calculated by summing the lengths of the DataEncodings
  (or segment sizes) of the parameters"; 4.3.4.8.2, "EntryList Entry
  Pattern", p. 4-141: "Using this information, the size of the container
  can be derived"; 4.3.4.7, "BinaryEncoding Element", p. 4-137: "used to
  explicitly set the size of the container". None mentions octets.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema (not addressed).
* CCSDS 133.0-B-2 (Space Packet Protocol, not an XTCE document): section
  4.1.4.3.3, page not checked: "the User Data Field shall consist of an
  integral number of octets."

tcs-xtce's reading: `undefined 7 in the manual
<tcs-xtce.html#reading-undefined-7>`__.

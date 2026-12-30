3. .. _reading-contradictory-3:

   **The form of a byte order list** (`contradictory 3`_). In an XTCE 1.2
   or 1.3 document tcs-xtce reads the ``byteOrder`` attribute only, as
   those schemas have it, and refuses the ``ByteOrderList`` element the
   Element Description's example and note use, as the schema does.

   Why no option: a document must validate with the schema (XTCE 1.3, 6.3,
   p. 16), and the XTCE 1.3 schema has only the ``byteOrder`` attribute
   (line 3992), into which the Element Description itself says the element was
   reworked (4.3.2.2.5.4, p. 4-25); XTCE 1.1's ``ByteOrderList`` matters only
   for XTCE 1.1 documents, which tcs-xtce doesn't read.

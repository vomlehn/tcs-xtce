.. _contradictory 47:

Contradictory 47: The names of the integer encodings
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The specification's text, in every version, names the integer encodings
``twosCompliment`` and ``onesCompliment``; so does the XTCE 1.1 schema,
but the XTCE 1.2 and 1.3 schemas name them ``twosComplement`` and
``onesComplement``. A document valid under one schema is invalid under
the other, and the XTCE 1.2 and 1.3 text names values its own schema
refuses. The Element Description uses the 1.2 and 1.3 schemas' names,
but its Tables 4-6 and 4-15 give ``signedMagnitude`` where every schema
has ``signMagnitude``, and its list of encodings (4.3.2.2.5.6.2) leaves
``signMagnitude`` out.

Locations:

* XTCE 1.3 specification: 6.1.2.1, ParameterTypeSet, p. 7:
  "IntegerDataEncoding: specifies the bit order, size in bits, the
  encoding (unsigned, signMagnitude, twosCompliment, onesCompliment, BCD,
  or packedBCD)."
* XTCE 1.3 schema: ``IntegerEncodingType`` (line 4175), with
  ``signMagnitude``, ``twosComplement`` and ``onesComplement`` (lines
  4178 to 4180).
* XTCE 1.2 specification: 6.1.2.1, ParameterTypeSet, p. 7: the same
  sentence.
* XTCE 1.2 schema: ``IntegerEncodingType`` (line 3939), with
  ``signMagnitude``, ``twosComplement`` and ``onesComplement`` (lines
  3942 to 3944).
* XTCE 1.1 specification: 7.1.2.1, ParameterTypeSet, p. 8: the same
  sentence; its Annex A.2 reprint of ``IntegerDataEncodingType`` (p. 60)
  is cut off before the ``encoding`` attribute.
* XTCE 1.1 schema: ``IntegerDataEncodingType``'s ``encoding`` (line
  2187), with
  ``signMagnitude``, ``twosCompliment`` and ``onesCompliment`` (lines
  2191 to 2193).
* 660.1-G-2: 4.3.2.2.5.6.2, encoding Attribute, p. 4-33: "unsigned
  (default); twosComplement; onesComplement; Binary Coded Decimal (BCD);
  packedBCD", without ``signMagnitude``; 4.3.2.5.2, Uncalibrated
  ParameterTypes, p. 4-112, Table 4-6: "twosComplement onesComplement
  signedMagnitude"; 4.3.2.5.3, Calibrated ParameterTypes, p. 4-117, Table
  4-15: the same. Also 4.3.2.5.3, Table 4-18, p. 4-120: ``@encoding``
  "signed" in three rows, which no schema has.
* 660.0-B-2: as XTCE 1.2, p. 17 (6.1.2.1, ParameterTypeSet), and through
  Annex A, the XTCE 1.2 schema.

Refusal is the only choice for the spellings no schema has,
``signedMagnitude`` and ``signed``, and for XTCE 1.1's in a document of
a later version: no reading is reasonable, as taking one as a schema's
name would accept a document every schema of its version refuses.

tcs-xtce's reading: `contradictory 47 in the manual
<tcs-xtce.html#reading-contradictory-47>`__.

Why no option: a document must validate with the schema (XTCE 1.3, 6.3, p. 16),
and the XTCE 1.3 schema's enumeration (line 4175) has the names tcs-xtce reads;
the text's ``twosCompliment`` and the Element Description's ``signedMagnitude``
would make a document invalid, and XTCE 1.1's spellings matter only for XTCE 1.1
documents.

Differences between XTCE versions that bear on it: `1112-193
<xtce-version-differences.html#v1112-193>`__.

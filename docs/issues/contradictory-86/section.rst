.. _contradictory 86:

Contradictory 86: A polynomial's terms by place or by exponent
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``PolynomialCalibrator`` lists its ``Term`` elements, each with a
required ``coefficient`` and a required ``exponent``. The schemas'
annotation of the polynomial calibrator, in XTCE 1.1, 1.2 and 1.3, also
says which power each coefficient goes with by its place: the first with x to the
power 0, the second with x to the power 1, and so on. The two disagree
wherever the list isn't complete and in increasing order: a lone term of
exponent 1 is x times its coefficient by its exponent, and a constant by
its place; terms of exponents 0 and 2 give a square by their exponents,
and a line by their places; and terms out of order put their
coefficients on other powers.

Settled (the user, 2026-12-19): a term's power is its ``exponent``. The
annotation's sentence describes how a complete list in increasing order
is usually laid out, not a rule: read as a rule, it would make the
required ``exponent`` meaningless, as every term's power would be known
from its place alone. So no reading by place is offered, and a list with
powers missing, with gaps or out of order is read by exponent.

No source addresses two or more terms of one exponent in one polynomial
directly: the annotation's reading by place has none, as each place has
its own power. Their coefficients might add, as the terms of a written
polynomial do, or the last might replace the earlier ones, as a later
setting replaces an earlier one. Read closely, the sources settle it: each
``Term`` is "A single term in the polynomial function" and ``TermType`` is
"A term in a polynomial expression", the specification calls the
calibrator "simply a polynomial expression", and the Element Description
calls each ``Term`` a term of the equation. A polynomial expression's value
is the sum of its terms, so every term counts and the coefficients add;
replacing one would discard a term the document lists, which nothing
permits. ``--match-implementation polynomial-terms:yamcs`` keeps only the
last, as Yamcs does.

Other implementations, as their code reads (checked 2026-12-19), all
take a term's power from its ``exponent``, none from its place, and
differ on terms of one exponent:

* Accumulate, every term counting: space_packet_parser 6.2.0, whose
  ``PolynomialCalibrator.calibrate`` (``calibrators.py``) sums each
  term's coefficient times x to the power of its exponent over every
  term; and tcs-xtce before ``polynomial-terms`` was added.
* Override, a later term replacing an earlier one: Yamcs 5.14.2, whose
  ``XtceStaxReader.readPolynomialCalibrator`` keeps the coefficients in
  a map keyed by exponent; and COSMOS (OpenC3) 7.6.0, whose XTCE parser
  (``packets/parsers/xtce_parser.rb``) stores each coefficient at its
  exponent's index of the conversion's coefficients, any powers between
  them left 0.

Locations:

* XTCE 1.3 specification: 6.2.2, "Polynomial", p. 16, calls it simply a
  polynomial expression, with an example; 6.3, "The Schema", p. 16,
  makes the schema normative.
* XTCE 1.3 schema: ``PolynomialCalibratorType`` (line 2883), its
  annotation (line 2885), which gives the powers by place, as described
  above; its ``Term`` element (line 2892): "A single term in the
  polynomial function."; ``TermType`` (line 5611), "A term in a
  polynomial expression." (line 5613), whose ``exponent`` (line 5620) is
  a required non-negative integer.
* XTCE 1.2 specification: not addressed beyond the schema.
* XTCE 1.2 schema: the same, ``PolynomialCalibratorType`` (line 2740),
  its annotation (line 2742), its ``Term`` element (line 2749), and
  ``TermType`` (line 5256), its annotation (line 5258) and its
  ``exponent`` (line 5265).
* XTCE 1.1 specification: 7.2.2, "Polynomial", p. 16, the same as 1.3's
  6.2.2; A.2, "Schema Text", p. 50, reprints the 1.1 schema's annotation
  below.
* XTCE 1.1 schema: the same: the ``PolynomialCalibrator`` element (line
  1593), its annotation (line 1595), gives the powers by place, as
  described above; ``PolynomialType`` (line 2871) is annotated only as a
  polynomial expression, with an example, and its ``Term`` (line 2876)
  has a required ``exponent`` (line 2882), a ``double`` there.
* 660.1-G-2: 4.3.2.2.6.3.1, "General" (of ``PolynomialCalibrator``),
  pp. 4-42 and 4-43: the polynomial is a series of terms, each with a
  coefficient and an exponent; 4.3.2.2.6.3.3.1, p. 4-44: each ``Term`` is
  a single term of the equation; 4.3.2.2.6.3.3.3, "exponent Attribute", p.
  4-44: an exponent is a non-negative integer, with an example of five
  terms of exponents 0 to 4, given in order.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

Text to correct, for a committee proposal: the XTCE 1.2 schema's
annotation of ``PolynomialCalibratorType`` (line 2742), carried from
XTCE 1.1 (line 1595) and into XTCE 1.3 (line 2885), should give each
term's power by its ``exponent``, and say whether two terms may have
one exponent and, if so, what they mean.

tcs-xtce's reading: `contradictory 86 in the manual
<tcs-xtce.html#reading-contradictory-86>`__.

Why no option: each ``Term`` is a term of a polynomial expression, whose
value is the sum of its terms, so tcs-xtce adds the coefficients of terms of
one exponent; Yamcs's reading is ``--match-implementation
polynomial-terms:yamcs``.

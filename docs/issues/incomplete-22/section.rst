.. _incomplete 22:

Incomplete 22: A change alarm's percentage of an earlier sample of 0 or below
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A ``ChangeAlarmRanges`` with ``changeBasis="percentageChange"`` judges
the change between samples as a percentage, which tcs-xtce takes of the
earlier sample Q: a change from Q to the later R is 100 (R - Q) / Q.
XTCE says only that "the percentage change between samples is
calculated". It doesn't say what the percentage is when Q is 0, where
the division has no result: whether the sample can't be judged and the
monitor fails, whether the alarm raises nothing for it, or whether the
change is taken as infinite. Nor does it say what it is when Q is
negative: whether the change is divided by Q itself, so that a rise
from -10 to -5 is a change of -50%, or by Q's size, so that the same
rise is +50%. The readings differ for every such alarm whose value can
be 0 or negative.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``ChangeAlarmRangesType`` (line 5918), its
  annotation (line 5920), which says the change may be "relative (as a
  percentage change)"; ``ChangeBasisType`` (line 5931), which lists
  ``percentageChange``.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, ``ChangeAlarmRangesType`` (line 5524) and
  ``ChangeBasisType`` (line 5537).
* XTCE 1.1 specification: A.2, "Schema Text", p. 76, the same.
* XTCE 1.1 schema: ``ChangeAlarmRanges`` (line 3113), its annotation
  (line 3115) and its ``changeBasis`` attribute (line 3128).
* 660.1-G-2: 4.3.2.3.7.3.3, "changeBasis Attribute", p. 4-61, which
  says only that the percentage change between samples is calculated.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: `incomplete 22 in the manual
<tcs-xtce.html#reading-incomplete-22>`__.

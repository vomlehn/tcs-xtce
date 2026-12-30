.. _undefined 191:

Undefined 191: The outputs of an algorithm that can't answer
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An algorithm in an ``AlgorithmSet`` runs when a trigger fires and sets its
output parameters. Its function, which the program supplies, may be unable to
answer. Nothing says what the outputs hold then: their last values, which would
look current, or no value, so that whatever reads them knows the algorithm
failed.

Locations:

* XTCE 1.3 specification: 6.1.2.6.4 and 6.1.2.6.5, which describe outputs and
  triggers, not an algorithm that gives no result.
* XTCE 1.3 schema: ``OutputParameterRefType`` (line 2719), whose annotation (line 2721)
  says only that the parameter "will be updated by this algorithm".
* XTCE 1.2 schema: the same type (line 2576).
* 660.1-G-2: 4.3.7.1 and 4.3.7.2, pp. 4-156 and 4-157, and 3.4.3.5, which say
  nothing of an algorithm that gives no result.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: none yet. Planned, and not yet implemented, is
``--resolve-open algorithm-no-answer``. See `Not implemented in the manual
<tcs-xtce.html#planned-undefined-191>`__.

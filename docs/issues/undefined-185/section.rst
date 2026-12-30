.. _undefined 185:

Undefined 185: A packet's alarms and validity, and outputs derived from it
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An algorithm whose trigger is the update of a packet's parameter
computes an output parameter from that packet. An alarm of another of
the packet's parameters (its ``AlarmConditions`` or a ``ContextMatch``),
or that parameter's ``ValidityCondition``, may read the output. XTCE
doesn't say in which order a packet's values are judged and its
algorithms run: whether the alarm or condition reads the output
computed from this packet, the algorithms having run first, or the one
computed from an earlier packet, still the parameter's last recorded
value, the algorithms running after. The two give different levels and
validities whenever the output changes.

Locations:

* XTCE 1.3 specification: 6.1.2.6.5, "InputOutputTriggerAlgorithm",
  p. 11: triggers "fire" the algorithm, on a period or on a new
  parameter or container instance; nothing on when, against the judging
  of the packet, it runs.
* XTCE 1.3 schema: ``ParameterPropertiesType``'s ``ValidityCondition``
  (line 1054); ``AlarmType`` (line 5799); ``ContextMatch`` (line 2180);
  ``InputOutputTriggerAlgorithmType`` (line 2615) and ``TriggerSetType``
  (line 2757), annotation (line 2759), which say what starts an
  algorithm, not when, against the judging of the packet, it runs.
* XTCE 1.2 specification: the same, 6.1.2.6.5, p. 11.
* XTCE 1.2 schema: the same, ``ValidityCondition`` (line 1017),
  ``AlarmType`` (line 5419), ``InputOutputTriggerAlgorithmType`` (line
  2480), ``TriggerSetType`` (line 2614).
* XTCE 1.1 specification: the same, 7.1.2.6.5, p. 13.
* XTCE 1.1 schema: ``ValidityCondition`` (line 604), ``AlarmType`` (line
  3010), ``InputOutputTriggerAlgorithmType`` (line 1552),
  ``TriggerSetType`` (line 1632).
* 660.1-G-2: not addressed; its examples give a ``TriggerSet`` but no
  order of processing.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

Other implementations: Yamcs 5.14.2's
``ParameterProcessorManager.process`` checks the alarms of a packet's
values before it gives them to the parameter processors, the algorithms
among them, and adds everything to its last-value cache at the end: the
judging comes before the derivation.

tcs-xtce's reading: `undefined 185 in the manual
<tcs-xtce.html#reading-undefined-185>`__, ``--resolve-open
derivation-order``, with the resolutions ``reject``, the default,
``after-derivation`` and ``before-derivation``.

.. _ambiguous 17:

Ambiguous 17: Whether the name or an ``ExternalAlgorithmSet`` says which code an algorithm is
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

An algorithm may have an ``ExternalAlgorithmSet``, each of whose
``ExternalAlgorithm`` elements has an ``implementationName`` and an
``algorithmLocation``: a "Set of references to external algorithms",
which "are usually unique to a ground system type", several "because
XTCE documents may be used across multiple ground systems". The
Element Description's example gives ``implementationName="Java"`` and
an ``algorithmLocation`` that is a URL of the code. The schema's note
on algorithms says the algorithm's name may be the reference to the
code, too. Where both are given and disagree -- one name with different
external algorithms, or one external algorithm under two names -- nothing
says which tells what code the algorithm is.

Locations:

* XTCE 1.3 specification: 6.1.2.6.2, "SimpleAlgorithm", p. 11: "Set of
  names to external algorithms (which be really be Java class files,
  DLLs, scripts, etc.)", "so one XTCE file can be used across multiple
  platforms".
* XTCE 1.3 schema: ``ExternalAlgorithmType`` (line 2574), its
  ``implementationName`` (line 2578) and ``algorithmLocation``;
  ``SimpleAlgorithmType``'s annotation (line 2736) and its
  ``ExternalAlgorithmSet`` (line 2742); the annotation on algorithms
  (line 2471).
* XTCE 1.2 specification: 6.1.2.6.2, "SimpleAlgorithm", p. 11: the same.
* XTCE 1.2 schema: ``ExternalAlgorithmType`` (line 2439),
  ``implementationName`` (line 2443); ``SimpleAlgorithmType``'s
  annotation (line 2593) and ``ExternalAlgorithmSet`` (line 2599); the
  annotation on algorithms (line 2361).
* XTCE 1.1 specification: 7.1.2.6.2, "SimpleAlgorithm", p. 12: "Set of
  names to external algorithms (Java class files, DLLs, scripts, etc.)";
  the schema's annotations, which it reproduces, pp. 47-48.
* XTCE 1.1 schema: ``SimpleAlgorithmType``'s annotation (line 1448), its
  ``ExternalAlgorithmSet`` (line 1465) and ``implementationName`` (line
  1473); the annotation on algorithms (line 1444).
* 660.1-G-2: 3.4.3.5, "CustomAlgorithm Element", p. 3-16: the example,
  an ``ExternalAlgorithm`` with ``implementationName="Java"`` and an
  ``algorithmLocation`` URL.
* 660.0-B-2: 6.1.2.6.2, "SimpleAlgorithm", p. 21: XTCE 1.2's text.

tcs-xtce's reading: `ambiguous 17 in the manual
<tcs-xtce.html#reading-ambiguous-17>`__.

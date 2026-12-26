.. _contradictory 68:

Contradictory 68: What a verifier's ``ContainerRef`` means
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

The schema says a verifier with a ``ContainerRef`` is verified by the
container's arrival: "Verification is a new instance of the referenced
container ... would be verified upon receipt of the packet". The Element
Description's Complete verifier example says "The verifier is 'kicked
off' by the receipt of the telemetry packet HealthSafety1" and "starts
its check for 10 minutes": receiving the packet starts a check rather
than passing it.

Locations:

* XTCE 1.3 specification: 6.1.3.2.8, "Verifiers", p. 15, says only that
  a verifier "provides positive indication on the processing state of a
  telecommand".
* XTCE 1.3 schema: ``CommandVerifierType`` (line 1890), its
  ``ContainerRef`` (line 1903) and annotation (line 1905).
* XTCE 1.2 specification: as XTCE 1.3, 6.1.3.2.8, p. 15.
* XTCE 1.2 schema: the same, lines 1831, 1844 and 1846.
* XTCE 1.1 specification: 7.1.3.2.7, "Verifiers", p. 16, the same.
* XTCE 1.1 schema: ``CommandVerifierType`` (line 1308), its
  ``ContainerRef`` (line 1326) and annotation (line 1328).
* 660.1-G-2: 9.3.2.7, "Verifier--Command Complete Test", pp. 9-7 and
  9-8, as quoted.
* 660.0-B-2: as XTCE 1.2, p. 25.

tcs-xtce's reading: `contradictory 68 in the manual
<tcs-xtce.html#reading-contradictory-68>`__.

Why no option: tcs-xtce reports a verifier's ``ContainerRef`` as written and
never acts on it, so none of its output depends on the reading; a program that
acts on it meets the point itself.

Differences between XTCE versions that bear on it: `1112-552
<xtce-version-differences.html#v1112-552>`__.

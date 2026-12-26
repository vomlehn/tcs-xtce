.. _undefined 123:

Undefined 123: A later stage's verifier true before an earlier stage has passed
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

A command's verifiers each belong to a stage of its processing, and the schema
names the stages in the order a command passes through them, but its
``VerifierSet`` is described as a collection of unordered verifiers. Nothing
says whether a verifier's condition, such as a ``CompleteVerifier``'s, counts
when it comes true before the verifier of an earlier stage, such as
``AcceptedVerifier``, has passed. It could count in its own window, whatever the
earlier stages did, or only once the earlier stage has passed.

Locations:

* XTCE 1.3 specification: 6.1.3.2.8, p. 15, names the eight verifiers and the
  states of command processing they belong to, and doesn't say whether the order
  of the states binds.
* XTCE 1.3 schema: ``VerifierSetType`` (line 2420), whose annotation calls the
  verifiers unordered.
* XTCE 1.2 specification: the same, 6.1.3.2.8.
* XTCE 1.2 schema: the same, ``VerifierSetType`` (line 2342).
* XTCE 1.1 specification: the same, 7.1.3.2.7.
* XTCE 1.1 schema: the same, the ``VerifierSet`` element (line 1087).
* 660.1-G-2: 4.4.5.3.6, "VerifierSet Element" and the sections under it, which
  describe each verifier and not the order between them.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: none yet. Planned, and not yet implemented, is
``--resolve-open stage-order``. See `Not implemented in the manual
<tcs-xtce.html#planned-undefined-123>`__.

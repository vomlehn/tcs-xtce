.. _contradictory 44:

Contradictory 44: An ``IncludeCondition`` the 5.5 example doesn't have
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

In the Element Description's dynamic container matching example, a note
says the ``MySecondaryHeader`` container "is only included if
SecondaryHeaderFlag is '1'", and the next note speaks of "the
IncludeCondition", as does its Figure 5-4 ("{SecHdrFlg == 1}"); but the
example's ``ContainerRefEntry`` to ``MySecondaryHeader`` has no
``IncludeCondition``. Only the derived containers' criteria test
``SecondaryHeaderFlag``, and under 5.5's own rule "the abstract
container is always included" (`contradictory 22`_). Nor has
``MyPacket1`` a ``BaseContainer``: it doesn't derive from the abstract
``Header``, which holds ``SecondaryHeaderFlag`` and ``ID``, and nothing
else in the example does, so the two values that ``TimeStamp1``'s and
``TimeStamp2``'s criteria test are never in ``MyPacket1``.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: not addressed; an entry's optional
  ``IncludeCondition`` is ``SequenceEntryType``'s (line 687).
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: not addressed; ``IncludeCondition`` (line 650).
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: not addressed; ``IncludeCondition`` (line 390).
* 660.1-G-2: 5.5, Dynamic Container Matching, p. 5-18: ``MyPacket1``'s
  ``<xtce:ContainerRefEntry containerRef="MySecondaryHeader"/>``, with no
  ``IncludeCondition`` and no ``BaseContainer``, and ``<xtce:SequenceContainer
  name="Header" abstract="true">`` with ``<xtce:ParameterRefEntry
  parameterRef="SecondaryHeaderFlag"/>`` and ``<xtce:ParameterRefEntry
  parameterRef="ID"/>``; p. 5-19, the criteria of ``TimeStamp1`` and
  ``TimeStamp2``, ``<xtce:Comparison parameterRef="SecondaryHeaderFlag"
  value="1"/>``, and Notes 1 and 2: "the MySecondaryHeader container is only
  included if SecondaryHeaderFlag is '1'." and "If the IncludeCondition is
  true (SecondaryHeaderFlag == '1'), then dynamic container matching can be
  processed."; p. 5-20, Figure 5-4, Dynamic Container Match Example:
  "{SecHdrFlg == 1}"; p. 5-16: "the abstract container is always included".
* 660.0-B-2: not addressed.

tcs-xtce's reading: `contradictory 44 in the manual
<tcs-xtce.html#reading-contradictory-44>`__.

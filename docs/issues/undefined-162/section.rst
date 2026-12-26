.. _undefined 162:

Undefined 162: The unit and origin of a ``CheckWindowAlgorithms`` window
~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~~

Instead of a ``CheckWindow``, a verifier may give ``CheckWindowAlgorithms``: a
``StartCheck`` and a ``StopTime`` algorithm, which say when checking starts and
stops. Nothing says what values they give, in what unit they are counted, or
from what origin, as ``timeWindowIsRelativeTo`` gives a ``CheckWindow`` its
origin. No reading names a unit and an origin that every document could rely on,
so refusing the element is the only choice.

Locations:

* XTCE 1.3 specification: not addressed.
* XTCE 1.3 schema: ``CheckWindowAlgorithmsType`` (line 2154), its ``StartCheck``
  and ``StopTime`` (lines 2159 and 2160), used in a verifier at line 1935.
* XTCE 1.2 specification: not addressed.
* XTCE 1.2 schema: the same, lines 2090 and 1876.
* XTCE 1.1 specification: not addressed.
* XTCE 1.1 schema: the same, the ``CheckWindowAlgorithms`` element (line 1365).
* 660.1-G-2: 4.4.5.3.6.10, "CheckWindowAlgorithm Element", p. 4-177, which
  describes the element only as a way to time a verifier by algorithms, with no
  unit or origin.
* 660.0-B-2: through Annex A, the XTCE 1.2 schema.

tcs-xtce's reading: none yet. Planned, and not yet implemented, is
``--resolve-open check-window-algorithms``. See `Not implemented in the manual
<tcs-xtce.html#planned-undefined-162>`__.

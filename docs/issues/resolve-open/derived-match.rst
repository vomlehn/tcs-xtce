* - ``derived-match``
  - ``reject``
  - A container or meta-command derived from one, whose criteria may
    hold together with those of one derived from the same one before
    it, is rejected (`undefined 24`_, `undefined 36`_); criteria that
    leave some one value nothing it can be in both, such as ``== 1``
    and ``== 2`` or ``> 10`` and ``<= 10``, can't.
* -
  - ``first``
  - The first in document order whose criteria hold. Source:
    tcs-xtce's own, as XTCE leaves the order to the implementer. It
    was the default before 1.0; ``tcsxtce-0`` takes it.
* -
  - ``runtime-error``
  - Decoding fails with ``Ambiguous`` where the criteria of more than
    one hold, and otherwise reads as ``first``. Source: tcs-xtce's
    own.
* -
  - ``most-derived``
  - The one reached through the most derivations whose criteria, and
    those on the way to it, hold, each tried with its own entries
    decoded; decoding fails with ``Ambiguous`` where two are equally
    deep. Source: tcs-xtce's own, the most specific subtype the
    criteria identify (XTCE 1.3, 6.1.2.3.1, p. 9).

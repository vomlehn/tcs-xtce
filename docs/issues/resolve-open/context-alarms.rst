* - ``context-alarms``
  - ``reject``
  - An alarm with a ``ContextAlarm`` and a ``DefaultAlarm``, or with
    two ``ContextAlarm`` elements whose ``ContextMatch`` may hold at
    once, is rejected, as the readings may give it different levels
    (`contradictory 82`_).
* -
  - ``first-active``
  - The first context whose ``ContextMatch`` holds gives the level,
    else the default. Source: the Green Book, 4.3.2.3.2 (p. 4-46),
    and the schema's "in list order". It was the default before 1.0;
    ``tcsxtce-0`` takes it.
* -
  - ``most-severe``
  - The most severe level of all contexts whose ``ContextMatch``
    holds, else the default's. Source: the Green Book, 4.3.2.3.4 (p.
    4-53).
* -
  - ``fall-through``
  - The first context whose ``ContextMatch`` holds and that raises a
    level gives it; when none does, the default. Source: the Green
    Book, 4.3.2.3.4 (p. 4-53).

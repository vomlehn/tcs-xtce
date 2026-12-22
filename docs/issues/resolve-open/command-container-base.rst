* - ``command-container-base``
  - ``reject``
  - A ``CommandContainer`` without a ``BaseContainer`` in a meta- command
    with a ``BaseMetaCommand`` is rejected.
* -
  - ``no-extend``
  - A ``CommandContainer`` without a ``BaseContainer`` doesn't extend its
    ``BaseMetaCommand``'s container, as the Element Description says
    (`contradictory 25`_; see `Supported XTCE`_). It was the default before
    1.0; ``tcsxtce-0`` takes it.
* -
  - ``extend``
  - It does, as Yamcs reads it.

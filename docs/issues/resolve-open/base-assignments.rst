* - ``base-assignments``
  - ``reject``
  - A ``BaseMetaCommand`` with no ``ArgumentAssignmentList`` is refused
    as unsupported (`contradictory 24`_).
* -
  - ``optional``
  - It is taken: the derived meta-command assigns none of its bases'
    arguments. It was the default before 1.0; ``tcsxtce-0`` takes it.
    Source: the schema's ``BaseMetaCommandType``, whose
    ``ArgumentAssignmentList`` has ``minOccurs="0"``.

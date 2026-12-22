* - ``command-base-other``
  - ``reject``
  - A ``CommandContainer`` of a meta-command with a
    ``BaseMetaCommand`` that extends a container other than its
    ``BaseMetaCommand``'s is refused as unsupported, as XTCE's
    documents disagree on whether it is allowed, and don't say
    whether the ``BaseMetaCommand``'s container is then included too
    (`contradictory 80`_).
* -
  - ``named``
  - The container it names is its only base; the
    ``BaseMetaCommand``'s container isn't included (see
    `reading-contradictory-80`_). Source: the schema's type of
    ``BaseContainer``, which takes any container, and tcs-xtce's own
    for what it includes.

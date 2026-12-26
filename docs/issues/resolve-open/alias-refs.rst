* - ``alias-refs``
  - ``reject``
  - No reference names an item through an alias, as the Element
    Description says; a name with ``:`` names nothing, an issue
    (`contradictory 70`_).
* -
  - ``namespace``
  - A reference's last name with ``:``, which XTCE 1.3 reserves for
    alias namespaces, is ``namespace:alias``, split at the last ``:``,
    and names the item in that SpaceSystem that has that alias in that
    namespace, as an ``AliasSet`` gives it: ``ops:v2:T1`` is alias
    ``T1`` of namespace ``ops:v2``. A path before it, and the upward
    search for a name alone, work as for names. An alias with ``/``
    or ``:`` can't be named this way. Two items of the kind referred
    to with the same alias are refused as ambiguous. Arguments, named
    within their meta-command, aren't named through aliases.

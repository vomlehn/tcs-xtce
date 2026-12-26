* - ``json-initial``
  - ``reject``
  - A form of an array's or an aggregate's JSON ``initialValue`` that
    Yamcs reads and a strict reading of JSON refuses is rejected
    (`undefined 53`_): a boolean written as one of its type's strings,
    a number that spells one of an enumeration's labels, or an array
    of another size than its fixed one. ``--match-implementation
    json-initial:yamcs`` reads it as Yamcs does.
* -
  - ``strict``
  - It is refused as an issue in the document: each element and
    member is the JSON value of its kind, and an array gives one value
    for each element. Source: tcs-xtce's own, from the schema's "JSON
    syntax".

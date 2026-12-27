* - ``assignment-parts-inherited``
  - ``reject``
  - A meta-command that assigns an argument, or a part of it, where a
    base meta-command assigns parts of it, or parts where a base assigns
    the argument, is refused as unsupported, as XTCE doesn't say what a
    derived assignment to a part does to the base's assignments to other
    parts (`undefined 174`_).
* -
  - ``merge-parts``
  - Each part comes from the nearest meta-command that assigns it.
    Source: tcs-xtce's own.
* -
  - ``derived-replaces-argument``
  - The derived meta-command's assignments to the argument alone hold.
    Source: tcs-xtce's own, reading Table 4-20's override of an
    assignment to an argument of the same name as covering its parts.

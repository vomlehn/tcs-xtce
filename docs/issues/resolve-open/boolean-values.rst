* - ``boolean-values``
  - ``reject``
  - A boolean value written in a document that is an ``xs:boolean``
    and not one of the type's strings, or the other way round, or that
    the two give different values, is refused as unsupported
    (`ambiguous 8`_).
* -
  - ``either``
  - Either form is taken, the type's own strings first. It was the
    default before 1.0; ``tcsxtce-0`` takes it. Source: tcs-xtce's
    own, which takes both the schema's ``xs:boolean`` and its
    ``initialValue``'s strings.

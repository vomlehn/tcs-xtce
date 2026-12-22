* - ``path-short-name``
  - ``reject``
  - A ``parameterRef`` or ``outputParameterRef`` with an index or a member
    after a name of one character, such as ``a[1]`` or ``S/a.b``, is
    refused as the document is read (`contradictory 89`_).
* -
  - ``any-name``
  - The name before an index or a member may be any name, one character
    included. It was the default before 1.0; ``tcsxtce-0`` takes it.
    Source: the annotation of the schema's
    ``ExpandedNameReferenceWithPathType``, and 660.1-G-2, 3.3.3.2.

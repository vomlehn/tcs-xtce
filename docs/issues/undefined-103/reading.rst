103. .. _reading-undefined-103:

     **Two inputs of one InputSet with one name** (`undefined 103`_).
     tcs-xtce names an input by its ``inputName``, else by the last part
     of what it reads, and a ``Constant`` by its ``constantName``, and
     refuses as invalid an ``InputSet`` two of whose inputs have one name
     (see `Issues in the documents`_), naming both. There is no
     ``--resolve-open`` choice: an application is given an algorithm's
     inputs by name, so a name must tell them apart, and no reading of
     two inputs of one name is reasonable. Give one of them an
     ``inputName`` of its own, or a ``Constant`` another
     ``constantName``.
